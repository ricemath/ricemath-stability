"""Write the Kotlin wrapper files and the function table of the Kotlin page.

The input is the Java package (java/src/main/java/com/ricemath/stability/Stability.java), the C
headers (capi/include) and the Java page (java/README.md). Use the option --check to compare the
files on disk with the generated text; a difference is an error. Standard library only.
"""

from __future__ import annotations

import re
import sys
from dataclasses import dataclass, field
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
JAVA = "java/src/main/java/com/ricemath/stability/Stability.java"
HEADERS = ("capi/include/ricemath_stability.h", "capi/include/ricemath_stability_uncertain.h")
OUT = "kotlin/src/main/kotlin/com/ricemath/stability/kotlin/"
TSV = "kotlin/not-in-this-package.tsv"
PAGE = "kotlin/README.md"
JAVA_PAGE = "java/README.md"
BEGIN = "<!-- functions:begin (written by tools/gen_kotlin.py) -->"
END = "<!-- functions:end -->"
PACKAGE = "com.ricemath.stability.kotlin"
BANNER = "// DO NOT EDIT: this file is written by tools/gen_kotlin.py from the Java package.\n"

TYPES = {
    "double": "Double",
    "float": "Float",
    "int": "Int",
    "String": "String",
    "Measured": "Measured",
    "UncertainResult[]": "Array<UncertainResult>",
    "UncertainResult": "UncertainResult",
    "StabilityException.Kind": "com.ricemath.stability.StabilityException.Kind",
}

UTILITY_TEXT = {
    "errorKind": ("code (the C status, a whole number)", "The error kind of the status."),
    "errorKindName": ("code (the C status, a whole number)", "The C name of the kind, a text."),
    "version": ("none", "The version of the C library, a text."),
}

METHOD = re.compile(
    r"/\*\*((?:(?!\*/).)*)\*/\s*public static ([\w.\[\]]+) (\w+)\(([^)]*)\)", re.DOTALL
)
RECORD = re.compile(r"public record (\w+)")
CNAME = re.compile(r"rm_stability_(\w+)\(")
SECTION = re.compile(r"^### `(\w+)`\n(.*?)(?=^### |^## )", re.DOTALL | re.MULTILINE)


@dataclass
class Method:
    """One public static method of the Java class."""

    name: str
    ret: str
    params: list[tuple[str, str]]
    doc: list[str] = field(default_factory=list)

    @property
    def kind(self) -> str:
        """Return the form of the method: double, float, measured or none."""
        first = self.params[0][0] if self.params else "none"
        return first.lower() if first in ("double", "float", "Measured") else "none"


def camel_to_snake(name: str) -> str:
    """Return the C style name of a camel case name."""
    return re.sub(r"([A-Z])", lambda m: "_" + m.group(1).lower(), name)


def doc_lines(raw: str) -> list[str]:
    """Return the text lines of a Java doc comment."""
    lines = [re.sub(r"^\s*\*?\s?", "", line).rstrip() for line in raw.split("\n")]
    return [line for line in lines if line]


def parse_java(text: str) -> tuple[list[Method], list[str]]:
    """Return the public static methods and the record names of the Java class."""
    methods = []
    for m in METHOD.finditer(text):
        params: list[tuple[str, str]] = []
        for p in m.group(4).split(","):
            if p.strip():
                kind, name = p.split()[-2:]
                params.append((kind, name))
        methods.append(Method(m.group(3), m.group(2), params, doc_lines(m.group(1))))
    return methods, RECORD.findall(text)


def kotlin_type(java: str, records: list[str]) -> str:
    """Return the Kotlin type of a Java type."""
    if java in records:
        return java
    if java in TYPES:
        return TYPES[java]
    message = f"no Kotlin type for the Java type {java}"
    raise ValueError(message)


def kdoc(method: Method) -> str:
    """Return the KDoc comment of a method."""
    lines = [f" * {line}" for line in method.doc]
    return "/**\n" + "\n".join(lines) + "\n */"


def render_function(method: Method, records: list[str]) -> str:
    """Return the Kotlin text of one wrapper function."""
    ret = kotlin_type(method.ret, records)
    args = ", ".join(f"{n}: {kotlin_type(t, records)}" for t, n in method.params)
    if method.kind == "measured":
        call = ", ".join(f"{n}.toJava()" for _, n in method.params)
    else:
        call = ", ".join(n for _, n in method.params)
    return f"{kdoc(method)}\nfun {method.name}({args}): {ret} =\n    J.{method.name}({call})\n"


def render_stability(methods: list[Method], records: list[str]) -> str:
    """Return the text of Stability.kt."""
    head = (
        BANNER
        + f"package {PACKAGE}\n\n"
        + "import com.ricemath.stability.Stability as J\n"
        + "/** The error of a rejected call. */\n"
        + "typealias StabilityException = com.ricemath.stability.StabilityException\n\n"
        + "/** One output of an uncertain call. */\n"
        + "typealias UncertainResult = com.ricemath.stability.UncertainResult\n\n"
    )
    aliases = "".join(
        f"/** A paired result with named fields. */\ntypealias {r} = J.{r}\n\n" for r in records
    )
    body = "\n".join(render_function(m, records) for m in methods)
    return head + aliases + body


def render_measured() -> str:
    """Return the text of Measured.kt."""
    return (
        BANNER
        + f"package {PACKAGE}\n\n"
        + "import com.ricemath.stability.Measured as JavaMeasured\n\n"
        + "/**\n * A number with a standard uncertainty.\n *\n"
        + " * @property value the value\n"
        + " * @property stdDev the standard uncertainty: finite and not negative; 0 by default\n"
        + " */\n"
        + "data class Measured(val value: Double, val stdDev: Double = 0.0) {\n"
        + "    /** Return the Java number with the same value and standard uncertainty. */\n"
        + "    fun toJava(): JavaMeasured = JavaMeasured(value, stdDev)\n"
        + "}\n"
    )


def c_names(root: Path) -> list[str]:
    """Return the sorted C function names (without the prefix) of the headers."""
    names: set[str] = set()
    for rel in HEADERS:
        names.update(CNAME.findall((root / rel).read_text(encoding="utf-8")))
    return sorted(names)


def calls_of(methods: list[Method], names: list[str]) -> dict[str, str]:
    """Map each C name that a wrapper calls to the Kotlin function and form."""
    calls: dict[str, str] = {}
    for m in methods:
        base = camel_to_snake(m.name)
        suffix = {"double": "", "float": "_f32", "measured": "_propagate", "none": ""}[m.kind]
        if base + suffix in names:
            calls[base + suffix] = f"{m.name}:{m.kind}"
    return calls


def render_coverage(calls: dict[str, str]) -> str:
    """Return the text of Coverage.kt."""
    rows = "".join(f'    "{c}" to "{v}",\n' for c, v in sorted(calls.items()))
    return (
        BANNER
        + f"package {PACKAGE}\n\n"
        + "/** The C functions that the wrappers call, with the Kotlin name and the form. */\n"
        + f"val coveredCalls: Map<String, String> = mapOf(\n{rows})\n"
    )


def reason_of(name: str) -> str:
    """Return the reason that the Java package has no call for a C name."""
    if name.endswith(("_u", "_f32_u")):
        return "The Java package calls the propagate form; this form has no Java call."
    if name.endswith("_propagate_f32"):
        return "The Java package has no float call with an uncertainty; it uses the double form."
    return "The Java package has no method for this function."


def render_tsv(names: list[str], calls: dict[str, str]) -> str:
    """Return the text of not-in-this-package.tsv."""
    rows = [f"rm_stability_{n}\t{reason_of(n)}\n" for n in names if n not in calls]
    return "function\treason\n" + "".join(rows)


def java_sections(java_page: str) -> dict[str, str]:
    """Map a function name to its section text of the Java page."""
    return {m.group(1): m.group(2) for m in SECTION.finditer(java_page + "\n## end\n")}


def paragraph(body: str, label: str) -> str:
    """Return the text of the paragraph that starts with a label."""
    m = re.search(re.escape(label) + r"\s*(.*?)(?:\n\s*\n|\Z)", body, re.DOTALL)
    return " ".join(m.group(1).split()) if m else ""


def inputs_text(body: str) -> str:
    """Return the inputs of a section as 'name (unit)' pieces."""
    pieces = []
    for line in body.split("\n"):
        cells = [c.strip().replace("`", "") for c in line.strip().strip("|").split("|")]
        if line.startswith("| `") and len(cells) >= 4:
            unit = cells[3] if cells[2] == "none" else cells[2]
            pieces.append(f"{cells[0]} ({unit})")
    return ", ".join(pieces) or "none"


def table_row(method: Method, body: str) -> str:
    """Return one line of the function table."""
    names = ", ".join(n for _, n in method.params)
    call = f"`{method.name}({names})`"
    if method.name in UTILITY_TEXT:
        inputs, result = UTILITY_TEXT[method.name]
    else:
        inputs = inputs_text(body)
        result = paragraph(body, "**Result:**")
    forms = "Double, Float, Measured" if method.kind != "none" else "-"
    return f"| {call} | {forms} | {inputs} | {result} |"


def lib_names(root: Path) -> list[str]:
    """Return the function names that the crate root exports."""
    text = (root / "src/lib.rs").read_text(encoding="utf-8")
    blocks = re.findall(r"^pub use\s+\w+::(\{[^}]*\}|\w+);", text, re.MULTILINE)
    names = [n.strip() for b in blocks for n in b.strip("{}").split(",")]
    # Generated forms follow their plain function in each language package.
    generated = {
        name
        for path in (root / "src/generated").glob("*.rs")
        for name in re.findall(r"^pub fn (\w+)", path.read_text(encoding="utf-8"), re.MULTILINE)
    }
    return sorted(n for n in names if re.fullmatch(r"[a-z][a-z0-9_]*", n) and n not in generated)


def render_block(root: Path, methods: list[Method]) -> str:
    """Return the generated part of the page: the table and one section for each function."""
    sections = java_sections((root / JAVA_PAGE).read_text(encoding="utf-8"))
    unique: dict[str, Method] = {}
    for m in methods:
        if m.kind in ("double", "none") and m.name not in unique:
            unique[m.name] = m
    head = "| Call | Argument forms | Inputs with units | Result with unit |\n|---|---|---|---|\n"
    rows = [table_row(m, sections.get(n, "")) for n, m in unique.items()]
    parts = [head + "\n".join(rows) + "\n"]
    for name, method in unique.items():
        plain = paragraph(sections.get(name, ""), "**In plain words:**")
        if not plain:
            continue
        names = ", ".join(n for _, n in method.params)
        parts.append(
            f"### `{name}`\n\n**In plain words:** {plain}\n\n**Call:** `{name}({names})`.\n"
        )
    names = c_names(root)
    calls = calls_of(methods, names)
    bulk = [n for n in names if n not in calls and re.search("bulk|batch", n)]
    if bulk:
        parts.append(
            "No Kotlin call (C bulk and batch calls): " + ", ".join(f"`{n}`" for n in bulk) + "\n"
        )
    keys = {n.replace("_", "").lower() for n in unique}
    missing = [n for n in lib_names(root) if n.replace("_", "").lower() not in keys]
    if missing:
        parts.append("Not in this language: " + ", ".join(missing) + "\n")
    return "\n".join(parts)


def render_page(root: Path, methods: list[Method]) -> str:
    """Return the page with the generated block between the markers."""
    text = (root / PAGE).read_text(encoding="utf-8")
    start, stop = text.find(BEGIN), text.find(END)
    if start < 0 or stop < start:
        message = f"{PAGE}: the markers of the function table are missing"
        raise ValueError(message)
    block = render_block(root, methods)
    return text[: start + len(BEGIN)] + "\n\n" + block + "\n" + text[stop:]


def outputs(root: Path) -> dict[str, str]:
    """Return the text of every generated file, by path."""
    methods, records = parse_java((root / JAVA).read_text(encoding="utf-8"))
    names = c_names(root)
    calls = calls_of(methods, names)
    return {
        OUT + "Stability.kt": render_stability(methods, records),
        OUT + "Measured.kt": render_measured(),
        OUT + "Coverage.kt": render_coverage(calls),
        TSV: render_tsv(names, calls),
        PAGE: render_page(root, methods),
    }


def main() -> int:
    """Write the files, or with --check compare them; return the exit code."""
    check = "--check" in sys.argv[1:]
    bad = []
    for rel, text in outputs(ROOT).items():
        path = ROOT / rel
        if check:
            if not path.exists() or path.read_text(encoding="utf-8") != text:
                bad.append(rel)
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding="utf-8")
    if bad:
        print("gen_kotlin: differs from the generator: " + ", ".join(bad))
        return 1
    print("gen_kotlin: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main())
