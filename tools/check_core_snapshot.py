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

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
DEFAULT = os.path.join(ROOT, "vendor", "generated", "num-core")


def check(folder):
    """Return a list of error strings for the folder."""
    errors = []
    snap = os.path.join(folder, "SNAPSHOT")
    if not os.path.isfile(snap) or os.path.islink(snap):
        return [f"{snap}: missing SNAPSHOT"]
    expected = {}
    with open(snap, encoding="utf-8") as handle:
        for line in handle:
            parts = line.rstrip("\n").split(" ")
            if len(parts) >= 3 and parts[0] == "file":
                expected[" ".join(parts[2:])] = parts[1]
    found = set()
    for base, dirs, files in os.walk(folder, followlinks=False):
        for name in dirs + files:
            full = os.path.join(base, name)
            if os.path.islink(full):
                errors.append(f"{os.path.relpath(full, folder)}: linked file")
        for name in files:
            full = os.path.join(base, name)
            rel = os.path.relpath(full, folder).replace(os.sep, "/")
            if rel != "SNAPSHOT" and not os.path.islink(full):
                found.add(rel)
    for rel, digest in sorted(expected.items()):
        full = os.path.join(folder, rel)
        if rel not in found:
            errors.append(f"{rel}: missing file")
            continue
        with open(full, "rb") as handle:
            actual = hashlib.sha256(handle.read()).hexdigest()
        if actual != digest:
            errors.append(f"{rel}: changed file")
    for rel in sorted(found - set(expected)):
        errors.append(f"{rel}: extra file")
    return errors


def write(folder, name, data, mode):
    """Write bytes into a file of the src folder."""
    with open(os.path.join(folder, "src", name), mode) as handle:
        handle.write(data)


def self_test():
    """Make copies below target/ and check that each fault is found and named."""
    work = os.path.join(ROOT, "target", "core-snapshot-selftest")
    shutil.rmtree(work, ignore_errors=True)
    os.makedirs(work)
    try:
        if check(DEFAULT):
            return ["the real folder does not pass"]
        failures = []
        faults = {
            "changed": lambda d: write(d, "lib.rs", b"x", "ab"),
            "missing": lambda d: os.remove(os.path.join(d, "src", "lib.rs")),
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
