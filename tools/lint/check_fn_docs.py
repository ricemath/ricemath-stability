"""Check that every public function in src/**/*.rs has its rustdoc sections.

Required: `# Usage`, `# Examples`, `# See also`, and `# Errors` when the function returns
`Result`. Prints `file:line: name: missing ...` for each gap and exits 1 when any is missing.
Standard library only. Run: python3 -I tools/lint/check_fn_docs.py [src-dir]
"""

import re
import sys
from pathlib import Path

PUB_FN = re.compile(r"^\s*pub\s+(?:const\s+)?fn\s+(\w+)")
HEADING = re.compile(r"^\s*///\s*#+\s*(.+?)\s*$")


def doc_block(lines: list[str], idx: int) -> list[str]:
    """Return the headings of the `///` block directly above line idx (skipping attributes)."""
    headings = []
    j = idx - 1
    while j >= 0:
        text = lines[j].strip()
        if text.startswith("#["):
            j -= 1
            continue
        if text.startswith("///"):
            m = HEADING.match(lines[j])
            if m:
                headings.append(m.group(1).lower())
            j -= 1
            continue
        break
    return headings


def returns_result(lines: list[str], idx: int) -> bool:
    """Return True when the signature that starts at idx has a `Result` return type."""
    sig = []
    for line in lines[idx:]:
        sig.append(line)
        if "{" in line or line.rstrip().endswith(";"):
            break
    head = " ".join(sig).split("{", 1)[0]
    return "->" in head and "Result" in head.split("->", 1)[1]


def check_file(path: Path) -> list[str]:
    """Return one message per public function of the file that lacks a required section."""
    problems = []
    lines = path.read_text(encoding="utf-8").splitlines()
    in_tests = False
    for idx, line in enumerate(lines):
        if re.match(r"^\s*mod\s+tests\b", line):
            in_tests = True
        m = PUB_FN.match(line)
        if not m or in_tests:
            continue
        heads = doc_block(lines, idx)
        need = ["usage", "examples", "see also"]
        if returns_result(lines, idx):
            need.append("errors")
        missing = [n for n in need if n not in heads]
        if missing:
            problems.append(
                f"{path}:{idx + 1}: {m.group(1)}: missing "
                + ", ".join("# " + n.capitalize() for n in missing)
            )
    return problems


def main(argv: list[str]) -> int:
    """Check every .rs file under the given directory (default src); return the exit code."""
    root = Path(argv[1]) if len(argv) > 1 else Path("src")
    problems = []
    for path in sorted(root.rglob("*.rs")):
        # Generated forms inherit the documentation of the plain function.
        if "generated" not in path.relative_to(root).parts:
            problems.extend(check_file(path))
    for p in problems:
        print(p)
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
