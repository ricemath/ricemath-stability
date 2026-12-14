"""Check the user pages of ricemath-stability: python3 -I tools/check_pages.py [--self-test]."""

import re
import sys
import tempfile
from pathlib import Path

B = "https://github.com/ricemath/ricemath-stability/blob/main/"
U = B + "docs/pages/under-construction.md#"
LANGUAGES = (
    f"**Languages:** [Rust]({B}README.md) | [Go]({B}go/README.md) | [Python]({B}python/README.md)"
    f" | [JavaScript and TypeScript]({B}wasm/js/README.md) | [C]({B}docs/c-api.md)"
    f" | [R (under construction)]({U}r) | [Perl]({B}docs/perl.md)"
    f" | [Java (under construction)]({U}java) | [Ada (under construction)]({U}ada)"
    f" | [Kotlin (under construction)]({U}kotlin) | [Fortran (under construction)]({U}fortran)"
    f" | [MATLAB and Octave]({B}docs/matlab.md) | [C# and .NET (under construction)]({U}csharp)"
    f" | [Excel]({B}docs/excel-xll.md) | [PHP (under construction)]({U}php)"
    f" | [Swift (under construction)]({U}swift) | [Visual Basic (under construction)]({U}vb)"
)
FOOTER = (
    "---\n**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, "
    "who makes this library.\n\n"
    f"Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence]({B}LICENSE-MIT) or the "
    f"[Apache Licence 2.0]({B}LICENSE-APACHE), at your option.\n\n<!-- user-page -->"
)
MARK = "<!-- user-page -->"
BANNED = ["factory-progress", "dev-0", "PLAN.md", "mutants", "lint standard", "fixture"]
BANNED += ["route O", "route X", "not yet published", "names no overlap"]
PAGES = ["README.md", "python/README.md", "wasm/js/README.md", "go/README.md"]
PAGES += ["docs/*.md", "docs/pages/*.md"]
OWN = ("docs/pages/functions.md", "docs/pages/under-construction.md")
HEAD = re.compile(r"^(#{1,6})\s+(.*)$")
PLAIN = re.compile(r"\*\*In plain words:\*\*\s*(.*?)(?:\n\s*\n|\Z)", re.DOTALL)
IDENT = r"[A-Za-z_][A-Za-z0-9_]*"
TECH = re.compile(r"^## Technical notes\s*$", re.MULTILINE)


def key(name: str) -> str:
    """Return a name without case and without underscores."""
    return name.replace("_", "").lower()


def ws(text: str) -> str:
    """Return text with one space between words."""
    return " ".join(text.split())


def root_functions(root: Path) -> list[str]:
    """Return the public function names that the crate root exports."""
    pattern = r"^pub use\s+\w+::(\{[^}]*\}|\w+);"
    names: list[str] = []
    for block in re.findall(
        pattern, (root / "src/lib.rs").read_text(encoding="utf-8"), re.MULTILINE
    ):
        names.extend(n.strip() for n in block.strip("{}").split(","))
    return sorted(n for n in names if re.fullmatch(r"[a-z][a-z0-9_]*", n))


def sections(text: str) -> list[tuple[str, str]]:
    """Return (header, body) pairs; a body ends at a header of the same or higher level."""
    lines = text.split("\n")
    heads = []
    for i, line in enumerate(lines):
        m = HEAD.match(line)
        if m:
            heads.append((i, len(m.group(1)), m.group(2)))
    out = []
    for n, (i, level, title) in enumerate(heads):
        end = next((j for j, lv, _ in heads[n + 1 :] if lv <= level), len(lines))
        out.append((title, "\n".join(lines[i + 1 : end])))
    return out


def strip_new(k: str, fkeys: set[str]) -> str:
    """Remove a New prefix (Go) when the rest is a function."""
    return k[3:] if k.startswith("new") and k[3:] in fkeys else k


def documented(text: str, fkeys: set[str]) -> dict[str, str]:
    """Map a function key to the section text that a header names."""
    found: dict[str, str] = {}
    for title, body in sections(text):
        for word in re.findall(IDENT, title):
            k = strip_new(key(word), fkeys)
            if k in fkeys and k not in found:
                found[k] = body
    return found


def plain_words(root: Path, names: list[str]) -> dict[str, str]:
    """Map a function key to its plain words paragraph in functions.md."""
    found = documented((root / OWN[0]).read_text(encoding="utf-8"), {key(n) for n in names})
    hits = {k: PLAIN.search(body) for k, body in found.items()}
    return {k: ws(m.group(1)) for k, m in hits.items() if m and m.group(1).strip()}


def check_functions(root: Path, names: list[str]) -> list[str]:
    """Check that functions.md has a header and plain words for each function."""
    if not (root / OWN[0]).exists():
        return [f"{OWN[0]}: the file is missing"]
    heads = {ws(t.strip("` ")) for t, _ in sections((root / OWN[0]).read_text(encoding="utf-8"))}
    plain = plain_words(root, names)
    faults = []
    for n in names:
        if n not in heads:
            faults.append(f"{OWN[0]}: no '### {n}' header")
        elif key(n) not in plain:
            faults.append(f"{OWN[0]}: no 'In plain words' paragraph for {n}")
    return faults


def check_frame(rel: str, text: str) -> list[str]:
    """Check the Languages line, footer, release notes and banned text of a page."""
    faults = []
    if LANGUAGES not in text:
        faults.append(f"{rel}: the Languages line is missing or changed")
    if FOOTER not in text:
        faults.append(f"{rel}: the footer text is missing or changed")
    if rel not in OWN and not re.search(r"^## Release notes\s*$", text, re.MULTILINE):
        faults.append(f"{rel}: the '## Release notes' section is missing")
    split = TECH.search(text)
    if split and re.search(r"^## ", text[split.end() :], re.MULTILINE):
        faults.append(f"{rel}: '## Technical notes' is not the last section")
    main = text[: split.start()] if split else text
    faults.extend(f"{rel}: banned text '{w}'" for w in BANNED if w in main)
    return faults


def check_page(root: Path, rel: str, names: list[str], plain: dict[str, str]) -> list[str]:
    """Check one page that has the user-page line."""
    text = (root / rel).read_text(encoding="utf-8")
    if MARK not in text:
        return []
    faults = check_frame(rel, text)
    if rel in OWN:
        return faults
    split = TECH.search(text)
    main = text[: split.start()] if split else text
    fkeys = {key(n) for n in names}
    found = documented(main, fkeys)
    faults.extend(
        f"{rel}: the 'In plain words' paragraph of {k} differs from functions.md"
        for k, body in found.items()
        if k in plain and plain[k] not in ws(body)
    )
    words = " ".join(re.findall(r"^Not in this language:\s*(.*)$", main, re.MULTILINE))
    left = {strip_new(key(w), fkeys) for w in re.findall(IDENT, words)}
    faults.extend(
        f"{rel}: function {n} has no section and no 'Not in this language' line"
        for n in names
        if key(n) not in found and key(n) not in left
    )
    return faults


def check(root: Path) -> list[str]:
    """Return the faults of all pages below the root."""
    names = root_functions(root)
    faults = check_functions(root, names)
    plain = {} if faults else plain_words(root, names)
    files = sorted({f for p in PAGES for f in root.glob(p)})
    for f in files:
        faults.extend(check_page(root, str(f.relative_to(root)), names, plain))
    return faults


def self_test() -> int:
    """Run the self-test; return the exit code."""
    base = "# T\n\n" + LANGUAGES + "\n\n"
    one = base + "### euler_load\n\n**In plain words:** It gives a force.\n\n"
    two = "### k_braced\n\n**In plain words:** K.\n\n"
    fn = one + two + FOOTER + "\n"
    page = one + "Not in this language: k_braced\n\n## Release notes\n\nNew.\n\n" + FOOTER
    rep = page.replace
    cases = [
        ("good pages pass", fn, page, False),
        ("missing function section", one + FOOTER, page, True),
        ("no plain words paragraph", fn.replace("It gives a force.", ""), page, True),
        ("changed plain words", fn, rep("a force.", "a push."), True),
        ("missing footer", fn, rep(FOOTER, MARK), True),
        ("banned text", fn, rep("New.", "See PLAN.md."), True),
        ("missing languages line", fn, rep(LANGUAGES, ""), True),
        ("missing release notes", fn, rep("## Release notes", "## News"), True),
        ("function left out", fn, rep("Not in this language: k_braced", ""), True),
    ]
    code = 0
    for name, fn_text, page_text, fails in cases:
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            lib = "pub use euler::{euler_load, k_braced};\n"
            files = {"src/lib.rs": lib, OWN[0]: fn_text, "python/README.md": page_text}
            for rel, text in files.items():
                (root / rel).parent.mkdir(parents=True, exist_ok=True)
                (root / rel).write_text(text, encoding="utf-8")
            ok = bool(check(root)) == fails
        print(f"self-test {'ok' if ok else 'FAIL'}: {name}")
        code |= not ok
    return code


def main() -> int:
    """Run the check on this repository, or the self-test."""
    if "--self-test" in sys.argv[1:]:
        return self_test()
    faults = check(Path(__file__).resolve().parent.parent)
    print("\n".join("check_pages: " + f for f in faults) or "check_pages: ok")
    return 1 if faults else 0


if __name__ == "__main__":
    sys.exit(main())
