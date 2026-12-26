"""Check the vendored ricemath-core copy against its SNAPSHOT file (standard library only).

Usage: check_core_snapshot.py [folder]   (default: vendor/generated/num-core)
       check_core_snapshot.py --self-test (works on copies below target/)

Each `file <sha256> <path>` line of SNAPSHOT is checked. A missing, extra, changed or linked
file is an error that names the file.
"""

import hashlib
import os
import shutil
import sys
from pathlib import Path

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
DEFAULT = os.path.join(ROOT, "vendor", "generated", "num-core")


def read_expected(snap):
    """Return the path -> digest map of the SNAPSHOT file."""
    expected = {}
    with open(snap, encoding="utf-8") as handle:
        for line in handle:
            parts = line.rstrip("\n").split(" ")
            if len(parts) >= 3 and parts[0] == "file":
                expected[" ".join(parts[2:])] = parts[1]
    return expected


def scan(folder):
    """Return (found files, linked-file errors) for the folder."""
    found, errors = set(), []
    for base, dirs, files in os.walk(folder, followlinks=False):
        for name in dirs + files:
            full = os.path.join(base, name)
            rel = os.path.relpath(full, folder).replace(os.sep, "/")
            if os.path.islink(full):
                errors.append(f"{rel}: linked file")
            elif name in files and rel != "SNAPSHOT":
                found.add(rel)
    return found, errors


def digest_of(path):
    """Return the sha256 hex digest of a file."""
    with open(path, "rb") as handle:
        return hashlib.sha256(handle.read()).hexdigest()


def check(folder):
    """Return a list of error strings for the folder."""
    snap = os.path.join(folder, "SNAPSHOT")
    if not os.path.isfile(snap) or os.path.islink(snap):
        return [f"{snap}: missing SNAPSHOT"]
    expected = read_expected(snap)
    found, errors = scan(folder)
    for rel, digest in sorted(expected.items()):
        if rel not in found:
            errors.append(f"{rel}: missing file")
        elif digest_of(os.path.join(folder, rel)) != digest:
            errors.append(f"{rel}: changed file")
    errors.extend(f"{rel}: extra file" for rel in sorted(found - set(expected)))
    return errors


def write(folder, name, data, mode):
    """Write bytes into a file of the src folder."""
    with open(os.path.join(folder, "src", name), mode) as handle:
        handle.write(data)


def self_test():
    """Make copies below target/ and check that each fault is found and named."""
    work = os.path.join(ROOT, "target", "core-snapshot-selftest")
    shutil.rmtree(work, ignore_errors=True)
    Path(work).mkdir(parents=True)
    try:
        if check(DEFAULT):
            return ["the real folder does not pass"]
        failures = []
        faults = {
            "changed": lambda d: write(d, "lib.rs", b"x", "ab"),
            "missing": lambda d: Path(d, "src", "lib.rs").unlink(),
            "extra": lambda d: write(d, "extra.rs", b"", "wb"),
            "linked": lambda d: os.symlink("lib.rs", os.path.join(d, "src", "link.rs")),
        }
        for kind, fault in faults.items():
            copy = os.path.join(work, kind)
            shutil.copytree(DEFAULT, copy)
            fault(copy)
            errors = check(copy)
            wanted = {
                "changed": "lib.rs",
                "missing": "lib.rs",
                "extra": "extra.rs",
                "linked": "link.rs",
            }
            if not any(wanted[kind] in e for e in errors):
                failures.append(f"{kind}: not found")
        return failures
    finally:
        shutil.rmtree(work, ignore_errors=True)


def main(argv):
    """Run the check or the self-test."""
    errors = (
        self_test()
        if argv[1:] == ["--self-test"]
        else check(argv[1] if len(argv) > 1 else DEFAULT)
    )
    for error in errors:
        sys.stderr.write(f"check_core_snapshot: {error}\n")
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
