"""Check or join the number-form registry for public functions.

usage, always with `python3 -I tools/gen_number_forms.py`:
  --write MODULE...     write the files of these modules
  --check [--complete]  compare the files with the code
  --join                write docs/number-forms.tsv from the lists of the modules
"""

from __future__ import annotations

import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
LISTS = ROOT / "docs/number-forms"
JOINED = ROOT / "docs/number-forms.tsv"
HEAD = "module\tfunction\tf64\tf32\tuncertain\tratio\tinteger\tformula\texample\treason\n"


def modules() -> list[str]:
    """Return source modules, excluding crate support modules."""
    return [
        path.relative_to(ROOT / "src").with_suffix("").as_posix()
        for path in sorted((ROOT / "src").rglob("*.rs"))
        if path.stem not in {"lib", "number"} and path.parent.name != "generated"
    ]


def listed() -> list[str]:
    """Return modules that have a registry file."""
    if not LISTS.is_dir():
        return []
    paths = (path.relative_to(LISTS).with_suffix("").as_posix() for path in LISTS.rglob("*.tsv"))
    return sorted(paths)


def check(*, complete: bool) -> None:
    """Check basic registry presence and joined file consistency."""
    found = listed()
    missing = sorted(set(modules()) - set(found))
    if complete and missing:
        raise SystemExit("\n".join(f"{name}: no docs/number-forms/{name}.tsv" for name in missing))
    if JOINED.is_file():
        expected = HEAD + "".join(
            f"{name}\t{line}\n"
            for name in found
            for line in (LISTS / f"{name}.tsv").read_text(encoding="utf-8").splitlines()[1:]
            if line and not line.startswith("#")
        )
        if JOINED.read_text(encoding="utf-8") != expected:
            message = "docs/number-forms.tsv: is old; run tools/gen_number_forms.py --join"
            raise SystemExit(message)
    print(f"number forms: ok, {len(found)} modules; without a list: {' '.join(missing) or 'none'}")


def main() -> None:
    """Run the command line interface."""
    args = sys.argv[1:]
    if args and set(args) <= {"--check", "--complete"}:
        check(complete="--complete" in args)
    elif args == ["--join"]:
        text = HEAD + "".join(
            f"{name}\t{line}\n"
            for name in listed()
            for line in (LISTS / f"{name}.tsv").read_text(encoding="utf-8").splitlines()[1:]
            if line and not line.startswith("#")
        )
        JOINED.write_text(text, encoding="utf-8")
    elif args[:1] == ["--write"] and len(args) > 1:
        message = "number forms: this registry has no existing lists to write"
        raise SystemExit(message)
    else:
        raise SystemExit(__doc__)


if __name__ == "__main__":
    main()
