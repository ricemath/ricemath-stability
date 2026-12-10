"""Check that no before-script-linux value of a workflow changes the directory outside a subshell.

The step that runs the value continues in the directory the value leaves, so a bare ``cd``
moves the whole build. A ``cd`` inside ``( ... )`` is allowed. Standard library only.

Usage: python3 -I tools/check_workflow_cd.py --self-test
       python3 -I tools/check_workflow_cd.py .github/workflows
"""

from __future__ import annotations

import re
import sys
from pathlib import Path

KEY = re.compile(r"^(\s*)(?:-\s*)?before-script-linux:\s*(.*)$")
CD = re.compile(r"(?<![\w.])cd(?=\s|$)")
BLOCK_MARKERS = ("", ">", ">-", "|", "|-")


def value_text(lines: list[str], index: int) -> str:
    """Return the joined text of the value that starts on lines[index]."""
    match = KEY.match(lines[index])
    if match is None:
        return ""
    key_indent = len(match.group(1))
    inline = match.group(2).strip()
    parts = [] if inline in BLOCK_MARKERS else [inline]
    for line in lines[index + 1 :]:
        if line.strip() == "":
            continue
        if len(line) - len(line.lstrip()) <= key_indent:
            break
        parts.append(line.strip())
    return " ".join(parts)


def unsafe_cd(text: str) -> bool:
    """Return True when a cd command sits at parenthesis depth 0 (outside a subshell)."""
    depth = 0
    for position, char in enumerate(text):
        if char == "(":
            depth += 1
        elif char == ")":
            depth = max(0, depth - 1)
        elif depth == 0 and CD.match(text, position):
            return True
    return False


def scan(text: str) -> list[tuple[int, str]]:
    """Return (line number, value) pairs whose value changes the directory outside a subshell."""
    lines = text.split("\n")
    found = []
    for index, line in enumerate(lines):
        if KEY.match(line) and unsafe_cd(value_text(lines, index)):
            found.append((index + 1, value_text(lines, index)))
    return found


CASES = [
    ("( cd .. && make )", False),
    ("cd .. && make", True),
    ("make && cd sub", True),
    ("(cd a) && cd b", True),
    ("( cd .. && cargo build && cp x y )", False),
    ("echo abcd", False),
    ("make; cd x", True),
    ("abc cd", True),
    ("cdx && make", False),
]


BAD_YAML = "steps:\n  - with:\n      before-script-linux: >-\n        cd .. &&\n        make\n"
GOOD_YAML = (
    "steps:\n  - with:\n      before-script-linux: >-\n"
    "        (\n        cd .. &&\n        make\n        )\n"
)


def self_test() -> int:
    """Run the built-in cases and the workflow scan; return 0 when all pass."""
    for text, expected in CASES:
        if unsafe_cd(text) != expected:
            print("check_workflow_cd: self-test failed for: " + text, file=sys.stderr)
            return 1
    if len(scan(BAD_YAML)) != 1 or scan(GOOD_YAML):
        print("check_workflow_cd: self-test failed for the workflow scan", file=sys.stderr)
        return 1
    print("check_workflow_cd: self-test ok")
    return 0


def collect(args: list[str]) -> list[str]:
    """Expand folders to their .yml files and keep plain file names."""
    files: list[str] = []
    for arg in args:
        path = Path(arg)
        if path.is_dir():
            files += [str(child) for child in sorted(path.iterdir()) if child.suffix == ".yml"]
        else:
            files.append(arg)
    return files


def main(args: list[str]) -> int:
    """Run the self-test or scan the given files; return the exit status."""
    if args == ["--self-test"]:
        return self_test()
    status = 0
    for path in collect(args):
        with Path(path).open(encoding="utf-8") as handle:
            for line_number, value in scan(handle.read()):
                print(
                    f"check_workflow_cd: ERROR: {path}:{line_number}: "
                    f"cd outside a subshell in before-script-linux: {value}",
                    file=sys.stderr,
                )
                status = 1
    if status == 0:
        print("check_workflow_cd: ok")
    return status


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
