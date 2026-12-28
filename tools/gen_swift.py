"""Write the Swift wrapper files and the function table of the Swift page.

The input is the C headers (capi/include) and the Java page (java/README.md, for the words of the
table). Use the option --check to compare the files on disk with the generated text; a difference
is an error. Standard library only.
"""

from __future__ import annotations

import re
import sys
from dataclasses import dataclass
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
HEADERS = ("capi/include/ricemath_stability.h", "capi/include/ricemath_stability_uncertain.h")
SRC = "swift/Sources/RiceMathStability/"
TESTS = "swift/tests/RiceMathStabilityTests/"
TSV = "swift/not-in-this-package.tsv"
PAGE = "swift/README.md"
JAVA_PAGE = "java/README.md"
BEGIN = "<!-- functions:begin (written by tools/gen_swift.py) -->"
END = "<!-- functions:end -->"
BANNER = "// DO NOT EDIT: this file is written by tools/gen_swift.py from the C headers.\n"
PROTO = re.compile(r"^(?:int32_t|const char \*) ?rm_stability_(\w+)\(([^)]*)\)", re.MULTILINE)
SECTION = re.compile(r"^### `(\w+)`\n(.*?)(?=^### |^## )", re.DOTALL | re.MULTILINE)
UTILITY = {
    "error_kind": ("errorKind", "code", "The error kind of the status (a whole number)."),
    "error_kind_name": ("errorKindName", "code", "The C name of the kind, a text."),
    "version": ("version", "none", "The version of the C library, a text."),
    "note_text": ("noteText", "note", "The text of a note, a text."),
}
UTILITY_SWIFT = (
    "public func errorKind(_ code: Int32) -> Int32 {\n"
    "    rm_stability_error_kind(code)\n}\n\n"
    "public func errorKindName(_ code: Int32) -> String {\n"
    "    String(cString: rm_stability_error_kind_name(code))\n}\n\n"
    "public func version() -> String {\n"
    "    String(cString: rm_stability_version())\n}\n\n"
    "public func noteText(_ note: Int32) -> String {\n"
    "    String(cString: rm_stability_note_text(note))\n}\n"
)
SUFFIXES = ("_f32_u", "_propagate_f32", "_propagate", "_f32", "_u")


@dataclass
class Func:
    """One plain function of the C headers."""

    name: str
    inputs: list[str]
    outputs: list[str]
    has_f32: bool
    has_propagate: bool

    @property
    def camel(self) -> str:
        """Return the Swift name."""
        return camel(self.name)

    @property
    def labels(self) -> list[str]:
        """Return the Swift argument names."""
        return [camel(n) for n in self.inputs]


def camel(snake: str) -> str:
    """Return the camel case name of a snake case name."""
    head, *rest = snake.split("_")
    return head + "".join(p[:1].upper() + p[1:] for p in rest)


def header_text(root: Path) -> str:
    """Return the text of both headers."""
    return "\n".join((root / rel).read_text(encoding="utf-8") for rel in HEADERS)


def c_names(root: Path) -> list[str]:
    """Return the sorted C function names (without the prefix) of the headers."""
    return sorted({m.group(1) for m in PROTO.finditer(header_text(root))})


def is_plain(name: str) -> bool:
    """Return true when a C name has no form suffix and is not a utility."""
    return name not in UTILITY and not name.endswith(SUFFIXES)


def parse_funcs(root: Path) -> list[Func]:
    """Return the plain functions of the headers, in header order."""
    protos = {m.group(1): m.group(2) for m in PROTO.finditer(header_text(root))}
    funcs = []
    for name, args in protos.items():
        if not is_plain(name):
            continue
        params = [a.strip() for a in args.split(",")]
        inputs = [p.split()[-1] for p in params if p.startswith("double ") and "*" not in p]
        outputs = [p.split("*")[-1] for p in params if p.startswith("double *")]
        funcs.append(
            Func(name, inputs, outputs, name + "_f32" in protos, name + "_propagate" in protos)
        )
    return funcs


def result_type(func: Func, scalar: str) -> str:
    """Return the Swift result type of a plain call."""
    if func.outputs == ["out"]:
        return scalar
    if func.outputs == ["out_k", "out_m"]:
        return f"KMResult<{scalar}>"
    message = f"{func.name}: the outputs {func.outputs} are not known"
    raise ValueError(message)


def render_plain(func: Func, scalar: str) -> str:
    """Return the Swift text of the Double or Float call."""
    suffix = "" if scalar == "Double" else "_f32"
    args = ", ".join(f"{n}: {scalar}" for n in func.labels)
    ret = result_type(func, scalar)
    outs = ["out"] if func.outputs == ["out"] else ["outK", "outM"]
    decls = "".join(f"    var {o} = {scalar}()\n" for o in outs)
    call = ", ".join([*func.labels, *(f"&{o}" for o in outs), "&detail"])
    value = outs[0] if len(outs) == 1 else "KMResult(k: outK, m: outM)"
    return (
        f"/// Call `rm_stability_{func.name}{suffix}`.\n"
        f"public func {func.camel}({args}) throws -> {ret} {{\n"
        f"{decls}"
        "    var detail = rm_stability_error_detail()\n"
        f"    let code = rm_stability_{func.name}{suffix}({call})\n"
        "    try checkStatus(code, detail)\n"
        f"    return {value}\n}}\n"
    )


def render_measured(func: Func) -> str:
    """Return the Swift text of the call with Measured inputs."""
    args = ", ".join([*(f"{n}: Measured" for n in func.labels), "correlation: [Double]? = nil"])
    many = len(func.outputs) > 1
    ret = "[UncertainResult]" if many else "UncertainResult"
    inputs = ", ".join(func.labels)
    last = "rows" if many else "rows[0]"
    return (
        f"/// Call `rm_stability_{func.name}_propagate` with an uncertainty for each input.\n"
        f"public func {func.camel}({args}) throws -> {ret} {{\n"
        f"    let rows = try runPropagate([{inputs}], correlation, {len(func.outputs)}) "
        "{ v, s, c, ov, os, on, og, d in\n"
        f"        rm_stability_{func.name}_propagate(v, s, c, ov, os, on, og, d)\n"
        "    }\n"
        f"    return {last}\n}}\n"
    )


def render_functions(funcs: list[Func]) -> str:
    """Return the text of Functions.swift."""
    parts = [BANNER + "import CRiceMathStability\n"]
    for func in funcs:
        parts.append(render_plain(func, "Double"))
        if func.has_f32:
            parts.append(render_plain(func, "Float"))
        if func.has_propagate:
            parts.append(render_measured(func))
    return "\n".join(parts)


def render_utility() -> str:
    """Return the text of Utility.swift."""
    return BANNER + "import CRiceMathStability\n\n" + UTILITY_SWIFT


def calls_of(funcs: list[Func]) -> dict[str, str]:
    """Map each C name that a wrapper calls to the Swift name and form."""
    calls = {n: f"{v[0]}:utility" for n, v in UTILITY.items()}
    for f in funcs:
        calls[f.name] = f"{f.camel}:Double"
        if f.has_f32:
            calls[f.name + "_f32"] = f"{f.camel}:Float"
        if f.has_propagate:
            calls[f.name + "_propagate"] = f"{f.camel}:Measured"
    return calls


def render_coverage(calls: dict[str, str]) -> str:
    """Return the text of Coverage.swift."""
    rows = "".join(f'    "{c}": "{v}",\n' for c, v in sorted(calls.items()))
    return (
        BANNER
        + "/// The C functions that the wrappers call, with the Swift name and the form.\n"
        + f"public let coveredCalls: [String: String] = [\n{rows}]\n"
    )


def reason_of(name: str) -> str:
    """Return the reason that the Swift package has no call for a C name."""
    if name.endswith(("_u", "_f32_u")):
        return "The Swift package calls the propagate form; this form has no Swift call."
    if name.endswith("_propagate_f32"):
        return "The Swift package has no Float call with an uncertainty; it uses the Double form."
    return "The Swift package has no call for this function."


def render_tsv(names: list[str], calls: dict[str, str]) -> str:
    """Return the text of not-in-this-package.tsv."""
    rows = [f"rm_stability_{n}\t{reason_of(n)}\n" for n in names if n not in calls]
    return "function\treason\n" + "".join(rows)


def replay_entry(func: Func) -> str:
    """Return one line of a replay table."""
    args = ", ".join(f"{label}: v[{i}]" for i, label in enumerate(func.labels))
    if func.outputs == ["out"]:
        body = f"[try {func.camel}({args})]"
    else:
        body = f"let r = try {func.camel}({args}); return [r.k, r.m]"
    return f'        table["{func.name}"] = {{ v in {body} }}\n'


def measured_entry(func: Func) -> str:
    """Return one line of the Measured replay table."""
    args = ", ".join(f"{label}: v[{i}]" for i, label in enumerate(func.labels))
    body = f"try {func.camel}({args})"
    if len(func.outputs) == 1:
        body = f"[{body}]"
    return f'        table["{func.name}"] = {{ v in {body} }}\n'


def render_replay(funcs: list[Func]) -> str:
    """Return the text of ReplayTable.swift in the test folder."""
    head = BANNER + "import RiceMathStability\n\nenum ReplayTable {\n"
    plain = "    static func plain() -> [String: @Sendable ([Double]) throws -> [Double]] {\n"
    plain += "        var table: [String: @Sendable ([Double]) throws -> [Double]] = [:]\n"
    plain += "".join(replay_entry(f) for f in funcs)
    plain += "        return table\n    }\n\n"
    flt = "    static func float() -> [String: @Sendable ([Float]) throws -> [Float]] {\n"
    flt += "        var table: [String: @Sendable ([Float]) throws -> [Float]] = [:]\n"
    flt += "".join(replay_entry(f) for f in funcs if f.has_f32)
    flt += "        return table\n    }\n\n"
    kind = "[String: @Sendable ([Measured]) throws -> [UncertainResult]]"
    meas = f"    static func measured() -> {kind} {{\n"
    meas += f"        var table: {kind} = [:]\n"
    meas += "".join(measured_entry(f) for f in funcs if f.has_propagate)
    meas += "        return table\n    }\n}\n"
    return head + plain + flt + meas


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


def result_text(body: str) -> str:
    """Return the result text of a section, with the Java names changed to Swift names."""
    text = paragraph(body, "**Result:**")
    return text.replace("`PlateResult`", "a `KMResult`").replace("record", "result")


def table_row(func: Func, body: str) -> str:
    """Return one line of the function table."""
    call = f"`{func.camel}({', '.join(func.labels)})`"
    forms = ["Double"]
    if func.has_f32:
        forms.append("Float")
    if func.has_propagate:
        forms.append("Measured")
    return f"| {call} | {', '.join(forms)} | {inputs_text(body)} | {result_text(body)} |"


def utility_row(name: str) -> str:
    """Return the table line of a utility function."""
    swift, arg, text = UTILITY[name]
    shown = "" if arg == "none" else arg
    inputs = "none" if arg == "none" else f"{arg} (the C value, a whole number)"
    return f"| `{swift}({shown})` | - | {inputs} | {text} |"


def lib_names(root: Path) -> list[str]:
    """Return the function names that the crate root exports."""
    text = (root / "src/lib.rs").read_text(encoding="utf-8")
    blocks = re.findall(r"^pub use\s+\w+::(\{[^}]*\}|\w+);", text, re.MULTILINE)
    names = [n.strip() for b in blocks for n in b.strip("{}").split(",")]
    return sorted(n for n in names if re.fullmatch(r"[a-z][a-z0-9_]*", n))


def render_sections(funcs: list[Func], sections: dict[str, str]) -> list[str]:
    """Return one section of plain words for each function that the Java page describes."""
    parts = []
    for func in funcs:
        plain = paragraph(sections.get(func.camel, ""), "**In plain words:**")
        if plain:
            call = f"{func.camel}({', '.join(func.labels)})"
            head = f"### `{func.camel}`\n\n**In plain words:** {plain}\n\n"
            parts.append(head + f"**Call:** `{call}`.\n")
    return parts


def render_block(root: Path, funcs: list[Func]) -> str:
    """Return the generated part of the page: the table and one section for each function."""
    sections = java_sections((root / JAVA_PAGE).read_text(encoding="utf-8"))
    head = "| Call | Argument forms | Inputs with units | Result with unit |\n|---|---|---|---|\n"
    rows = [table_row(f, sections.get(f.camel, "")) for f in funcs]
    rows += [utility_row(n) for n in UTILITY]
    names = c_names(root)
    bulk = [n for n in names if n not in calls_of(funcs) and re.search("bulk|batch", n)]
    text = "A C call for a whole column: not in this package."
    rows += [f"| `{n}` | - | none | {text} |" for n in bulk]
    parts = [head + "\n".join(rows) + "\n", *render_sections(funcs, sections)]
    if bulk:
        listed = ", ".join(f"`{n}`" for n in bulk)
        parts.append(f"No Swift call (C bulk and batch calls): {listed}\n")
    keys = {f.name.replace("_", "").lower() for f in funcs}
    missing = [n for n in lib_names(root) if n.replace("_", "").lower() not in keys]
    if missing:
        parts.append("Not in this language: " + ", ".join(missing) + "\n")
    return "\n".join(parts)


def render_page(root: Path, funcs: list[Func]) -> str:
    """Return the page with the generated block between the markers."""
    text = (root / PAGE).read_text(encoding="utf-8")
    start, stop = text.find(BEGIN), text.find(END)
    if start < 0 or stop < start:
        message = f"{PAGE}: the markers of the function table are missing"
        raise ValueError(message)
    block = render_block(root, funcs)
    return text[: start + len(BEGIN)] + "\n\n" + block + "\n" + text[stop:]


def outputs(root: Path) -> dict[str, str]:
    """Return the text of every generated file, by path."""
    funcs = parse_funcs(root)
    names = c_names(root)
    calls = calls_of(funcs)
    return {
        SRC + "Functions.swift": render_functions(funcs),
        SRC + "Utility.swift": render_utility(),
        SRC + "Coverage.swift": render_coverage(calls),
        TESTS + "ReplayTable.swift": render_replay(funcs),
        TSV: render_tsv(names, calls),
        PAGE: render_page(root, funcs),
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
        print("gen_swift: differs from the generator: " + ", ".join(bad))
        return 1
    print("gen_swift: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main())
