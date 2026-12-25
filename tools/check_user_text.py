#!/usr/bin/env python3
"""Check the text that a user can read for words of the work on the library.

Fails, with file and line, on:
  - "plan row" and "plan rows";
  - a task name: "STAB-" and at least three more words in capitals joined by "-";
  - "Row " or "task " before a word in capitals that starts with "STAB-".

Standard library only. Usage:
  python3 -I tools/check_user_text.py [repo-root]
  python3 -I tools/check_user_text.py --self-test
"""
import glob
import os
import re
import sys

PLAN_ROW = re.compile(r"plan rows?")
TASK_NAME = re.compile(r"STAB-[A-Z0-9]+(?:-[A-Z0-9]+){2,}")
TASK_BEFORE = re.compile(r"\b(?:Row|task) STAB-")

RULES = [
    (PLAN_ROW, "plan row"),
    (TASK_NAME, "task name"),
    (TASK_BEFORE, "Row or task before a task name"),
]

# Work notes in docs/ that no page links to. Each entry: path, reason.
WORK_NOTES = [
    # (none yet: every work note in docs/ is outside the scanned folders)
]

EXCLUDED_PREFIXES = (
    "cobol/", "docs/planning/", "docs/expansion/", "docs/sources/",
    "PROVENANCE.md", "PLAN.md",
)

SPEC_FIELD = re.compile(r"^\s*-?\s*(source|via|read|locator|note)\s*:")


def scan_line(text, where, lineno, out):
    for rx, label in RULES:
        for m in rx.finditer(text):
            out.append("%s:%d: %s: %s" % (where, lineno, label, m.group(0)))


def scan_markdown(path, rel, out):
    fenced = False
    with open(path, encoding="utf-8", errors="replace") as fh:
        for i, line in enumerate(fh, 1):
            if line.lstrip().startswith("```"):
                fenced = not fenced
                continue
            if not fenced:
                scan_line(line, rel, i, out)


def scan_plain(path, rel, out):
    with open(path, encoding="utf-8", errors="replace") as fh:
        for i, line in enumerate(fh, 1):
            scan_line(line, rel, i, out)


def scan_spec(path, rel, out):
    with open(path, encoding="utf-8", errors="replace") as fh:
        for i, line in enumerate(fh, 1):
            if SPEC_FIELD.match(line):
                scan_line(line, rel, i, out)


def scan_src(path, rel, out):
    with open(path, encoding="utf-8", errors="replace") as fh:
        for i, line in enumerate(fh, 1):
            s = line.lstrip()
            if s.startswith("///") or s.startswith("//!"):
                scan_line(line, rel, i, out)


def collect(root):
    """Return (path, rel, scanner) for every file the check reads."""
    items = []

    def add(pattern_rel, scanner, recursive=False):
        full = os.path.join(root, pattern_rel)
        if recursive:
            paths = [p for p in glob.glob(os.path.join(full, "**", "*"), recursive=True)
                     if os.path.isfile(p)]
        else:
            paths = glob.glob(full)
        for p in sorted(paths):
            rel = os.path.relpath(p, root).replace(os.sep, "/")
            if rel.startswith(EXCLUDED_PREFIXES) or rel in {w[0] for w in WORK_NOTES}:
                continue
            items.append((p, rel, scanner))

    for name in ("README.md", "CHANGELOG.md"):
        add(name, scan_markdown)
    add("*/README.md", scan_markdown)
    add("docs/*.md", scan_markdown)
    add("docs/pages", scan_markdown, recursive=True)
    add("docs/guide", scan_markdown, recursive=True)
    add("docs/validation", scan_markdown, recursive=True)
    add("spec/*.yaml", scan_spec)
    add("src", scan_src, recursive=True)
    return items


def check(root):
    out = []
    for path, rel, scanner in collect(root):
        if os.path.isfile(path):
            scanner(path, rel, out)
    return out


def self_test():
    import tempfile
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
    failed = []
    for text, want in cases:
        found = []
        for rx, label in RULES:
            if rx.search(text):
                found.append(label)
        got = bool(found)
        if got != want:
            failed.append("%r: want fail=%s got fail=%s" % (text, want, got))
    # file-level: a temp repo with one bad line in README.md must fail with file and line
    with tempfile.TemporaryDirectory() as tmp:
        with open(os.path.join(tmp, "README.md"), "w", encoding="utf-8") as fh:
            fh.write("ok line\nthe plan row here\n")
        hits = check(tmp)
        if not any(h.startswith("README.md:2:") for h in hits):
            failed.append("README.md:2 not reported: %r" % hits)
    if failed:
        for f in failed:
            print("self-test FAIL:", f)
        return 1
    print("self-test OK: %d cases" % len(cases))
    return 0


def main(argv):
    if argv[1:2] == ["--self-test"]:
        return self_test()
    root = argv[1] if len(argv) > 1 else os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
    hits = check(root)
    for h in hits:
        print(h)
    if hits:
        print("check_user_text: %d hit(s)" % len(hits))
        return 1
    print("check_user_text: OK")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
