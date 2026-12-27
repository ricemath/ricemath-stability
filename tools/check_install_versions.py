"""Check that no pip or npm install line names a version number.

Standard library only. A line that has `pip install` or `npm install` must not contain a
version of the form N.N.N (for example 0.1.1). A registry's newest version is installed by
the command, so a number on the line is wrong after the next release.

Usage: check_install_versions.py FILE_OR_FOLDER...
       check_install_versions.py --self-test
Folders are searched for *.md files. Exit 1 when a line is refused.
"""

import pathlib
import re
import sys

INSTALL = re.compile(r"\b(?:pip|npm)\s+install\b")
VERSION = re.compile(r"(?<![\w.])\d+\.\d+\.\d+(?![\w.])")


def bad_lines(text: str) -> list[tuple[int, str]]:
    """Return (line number, line) for each install line that names a version."""
    found = []
    for number, line in enumerate(text.splitlines(), start=1):
        if INSTALL.search(line) and VERSION.search(line):
            found.append((number, line))
    return found


def collect(paths: list[str]) -> list[pathlib.Path]:
    """Expand the folders in the arguments to their *.md files."""
    files = []
    for raw in paths:
        path = pathlib.Path(raw)
        if path.is_dir():
            files.extend(sorted(path.rglob("*.md")))
        else:
            files.append(path)
    return files


def self_test() -> None:
    """Check the rule on lines that must pass and lines that must fail."""
    assert bad_lines("pip install pyrmathstability\n") == []
    assert bad_lines("npm install @ricemath/stability\n") == []
    assert bad_lines("pip install maturin\nnpm install -g npm@11\n") == []
    assert bad_lines("Node 22 or later\n") == []
    assert [n for n, _ in bad_lines("ok\npip install pyx (PyPI, release 0.1.1)\n")] == [2]
    assert [n for n, _ in bad_lines("npm install @ricemath/stability@0.1.1\n")] == [1]
    assert bad_lines("pip install pkg\nversion 0.1.1 in Cargo.toml\n") == []
    assert bad_lines("pip install pyx 1.2.3.4\n") == []
    print("check_install_versions: self-test OK")


def main(argv: list[str]) -> int:
    """Run the check on the given files and folders."""
    if argv == ["--self-test"]:
        self_test()
        return 0
    if not argv:
        print(__doc__, file=sys.stderr)
        return 2
    failures = 0
    for path in collect(argv):
        text = path.read_text(encoding="utf-8")
        for number, line in bad_lines(text):
            failures += 1
            print(f"{path}:{number}: install line names a version: {line.strip()}")
    if failures:
        print(f"check_install_versions: {failures} install line(s) name a version", file=sys.stderr)
        return 1
    print("check_install_versions: no install line names a version")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
