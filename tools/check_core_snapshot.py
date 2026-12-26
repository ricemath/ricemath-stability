"""Check the vendored ricemath-core copy against its SNAPSHOT file.

Usage: check_core_snapshot.py [folder]   (default: vendor/generated/num-core)
       check_core_snapshot.py --self-test (works on copies below target/)

Each `file <sha256> <path>` line of SNAPSHOT is checked. A missing, extra, changed or
linked file is an error that names the file.
"""

import hashlib
import shutil
import sys
from pathlib import Path
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from collections.abc import Callable

ROOT = Path(__file__).resolve().parent.parent
DEFAULT = ROOT / "vendor" / "generated" / "num-core"


def read_expected(snap: Path) -> dict[str, str]:
    """Return the path -> digest map of the SNAPSHOT file."""
    expected = {}
    for line in snap.read_text(encoding="utf-8").splitlines():
        parts = line.split(" ")
        if len(parts) >= 3 and parts[0] == "file":
            expected[" ".join(parts[2:])] = parts[1]
    return expected


def scan(folder: Path) -> tuple[set[str], list[str]]:
    """Return (found files, linked-file errors) for the folder."""
    found: set[str] = set()
    errors: list[str] = []
    for full in sorted(folder.rglob("*")):
        rel = full.relative_to(folder).as_posix()
        if full.is_symlink():
            errors.append(f"{rel}: linked file")
        elif full.is_file() and rel != "SNAPSHOT":
            found.add(rel)
    return found, errors


def digest_of(path: Path) -> str:
    """Return the sha256 hex digest of a file."""
    return hashlib.sha256(path.read_bytes()).hexdigest()


def check(folder: Path) -> list[str]:
    """Return a list of error strings for the folder."""
    snap = folder / "SNAPSHOT"
    if not snap.is_file() or snap.is_symlink():
        return [f"{snap}: missing SNAPSHOT"]
    expected = read_expected(snap)
    found, errors = scan(folder)
    for rel, digest in sorted(expected.items()):
        if rel not in found:
            errors.append(f"{rel}: missing file")
        elif digest_of(folder / rel) != digest:
            errors.append(f"{rel}: changed file")
    errors.extend(f"{rel}: extra file" for rel in sorted(found - set(expected)))
    return errors


def append_byte(folder: Path) -> None:
    """Change src/lib.rs."""
    with (folder / "src" / "lib.rs").open("ab") as handle:
        handle.write(b"x")


def remove_lib(folder: Path) -> None:
    """Remove src/lib.rs."""
    (folder / "src" / "lib.rs").unlink()


def add_extra(folder: Path) -> None:
    """Add src/extra.rs."""
    (folder / "src" / "extra.rs").write_bytes(b"")


def add_link(folder: Path) -> None:
    """Add a link src/link.rs."""
    (folder / "src" / "link.rs").symlink_to("lib.rs")


def self_test() -> list[str]:
    """Make copies below target/ and check that each fault is found and named."""
    work = ROOT / "target" / "core-snapshot-selftest"
    shutil.rmtree(work, ignore_errors=True)
    work.mkdir(parents=True)
    try:
        if check(DEFAULT):
            return ["the real folder does not pass"]
        failures = []
        faults: dict[str, tuple[Callable[[Path], None], str]] = {
            "changed": (append_byte, "lib.rs"),
            "missing": (remove_lib, "lib.rs"),
            "extra": (add_extra, "extra.rs"),
            "linked": (add_link, "link.rs"),
        }
        for kind, (fault, wanted) in faults.items():
            copy = work / kind
            shutil.copytree(DEFAULT, copy)
            fault(copy)
            if not any(wanted in e for e in check(copy)):
                failures.append(f"{kind}: not found")
        return failures
    finally:
        shutil.rmtree(work, ignore_errors=True)


def main(argv: list[str]) -> int:
    """Run the check or the self-test."""
    if argv[1:] == ["--self-test"]:
        errors = self_test()
    else:
        errors = check(Path(argv[1]) if len(argv) > 1 else DEFAULT)
    for error in errors:
        sys.stderr.write(f"check_core_snapshot: {error}\n")
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
