"""Check the text that a user can read for words of the work on the library.

Fails, with file and line, on:
  - "plan row" and "plan rows";
  - a task name: "STAB-" and at least three more words in capitals joined by "-";
  - "Row " or "task " before a word in capitals that starts with "STAB-".

Standard library only. Usage:
  python3 -I tools/check_user_text.py [repo-root]
  python3 -I tools/check_user_text.py --self-test
"""

import re
import sys
import tempfile
from collections.abc import Callable
from pathlib import Path

PLAN_ROW = re.compile(r"plan rows?")
TASK_NAME = re.compile(r"STAB-[A-Z0-9]+(?:-[A-Z0-9]+){2,}")
TASK_BEFORE = re.compile(r"\b(?:Row|task) STAB-")

RULES = [
    (PLAN_ROW, "plan row"),
    (TASK_NAME, "task name"),
    (TASK_BEFORE, "Row or task before a task name"),
]

# Work notes in docs/ that no page links to. Each entry: path, reason.
WORK_NOTES: list[tuple[str, str]] = [
    # (none yet: every work note in docs/ is outside the scanned folders)
]

EXCLUDED_PREFIXES = (
    "cobol/",
    "docs/planning/",
    "docs/expansion/",
    "docs/sources/",
    "PROVENANCE.md",
    "PLAN.md",
)

SPEC_FIELD = re.compile(r"^\s*-?\s*(source|via|read|locator|note)\s*:")

Scanner = Callable[[Path, str, list[str]], None]


def scan_line(text: str, where: str, lineno: int, out: list[str]) -> None:
    """Append one message per rule hit in a line."""
    out.extend(
        f"{where}:{lineno}: {label}: {m.group(0)}" for rx, label in RULES for m in rx.finditer(text)
    )


def scan_markdown(path: Path, rel: str, out: list[str]) -> None:
    """Scan a Markdown file, skipping fenced code blocks."""
    fenced = False
    with path.open(encoding="utf-8", errors="replace") as fh:
        for i, line in enumerate(fh, 1):
            if line.lstrip().startswith("```"):
                fenced = not fenced
                continue
            if not fenced:
                scan_line(line, rel, i, out)


def scan_spec(path: Path, rel: str, out: list[str]) -> None:
    """Scan only the citation fields of a spec file."""
    with path.open(encoding="utf-8", errors="replace") as fh:
        for i, line in enumerate(fh, 1):
            if SPEC_FIELD.match(line):
                scan_line(line, rel, i, out)


def scan_src(path: Path, rel: str, out: list[str]) -> None:
    """Scan the doc comments of a Rust source file."""
    with path.open(encoding="utf-8", errors="replace") as fh:
        for i, line in enumerate(fh, 1):
            s = line.lstrip()
            if s.startswith(("///", "//!")):
                scan_line(line, rel, i, out)


def collect(root: Path) -> list[tuple[Path, str, Scanner]]:
    """Return (path, rel, scanner) for every file the check reads."""
    items: list[tuple[Path, str, Scanner]] = []
    skipped = {w[0] for w in WORK_NOTES}

    def add(pattern: str, scanner: Scanner, *, recursive: bool) -> None:
        if recursive:
            paths = [p for p in (root / pattern).rglob("*") if p.is_file()]
        else:
            paths = list(root.glob(pattern))
        for p in sorted(paths):
            rel = p.relative_to(root).as_posix()
            if rel.startswith(EXCLUDED_PREFIXES) or rel in skipped:
                continue
            items.append((p, rel, scanner))

    for name in ("README.md", "CHANGELOG.md"):
        add(name, scan_markdown, recursive=False)
    add("*/README.md", scan_markdown, recursive=False)
    add("docs/*.md", scan_markdown, recursive=False)
    add("docs/pages", scan_markdown, recursive=True)
    add("docs/guide", scan_markdown, recursive=True)
    add("docs/validation", scan_markdown, recursive=True)
    add("spec/*.yaml", scan_spec, recursive=False)
    add("src", scan_src, recursive=True)
    return items


def check(root: Path) -> list[str]:
    """Return every hit under the repository root."""
    out: list[str] = []
    for path, rel, scanner in collect(root):
        if path.is_file():
            scanner(path, rel, out)
    return out


def self_test() -> int:
    """Check the rules on sample text and on a temporary repository."""
    cases = [
        ("the plan row names it", True),
        ("see plan rows 4 and 5", True),
        ("work of task STAB-USER-PAGES-HAVE-NO-INTERNAL-TEXT here", True),
        ("Row STAB-PAGES-SAY-WHAT", True),
        ("task STAB-A-B-C", True),
        ("RM-ADD-OK is a COBOL name", False),
        ("STAB-UNCERTAIN-02 is short", False),
        ("a plain sentence about a task", False),
    ]
    failed: list[str] = []
    for text, want in cases:
        got = any(rx.search(text) for rx, _ in RULES)
        if got != want:
            failed.append(f"{text!r}: want fail={want} got fail={got}")
    # file-level: a temp repo with one bad line in README.md must fail with file and line
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        (root / "README.md").write_text("ok line\nthe plan row here\n", encoding="utf-8")
        hits = check(root)
        if not any(h.startswith("README.md:2:") for h in hits):
            failed.append(f"README.md:2 not reported: {hits!r}")
    if failed:
        for f in failed:
            print("self-test FAIL:", f)
        return 1
    print(f"self-test OK: {len(cases)} cases")
    return 0


def main(argv: list[str]) -> int:
    """Run the check, or the self-test with --self-test."""
    if argv[1:2] == ["--self-test"]:
        return self_test()
    root = Path(argv[1]).resolve() if len(argv) > 1 else Path(__file__).resolve().parent.parent
    hits = check(root)
    for h in hits:
        print(h)
    if hits:
        print(f"check_user_text: {len(hits)} hit(s)")
        return 1
    print("check_user_text: OK")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
