"""Tests of tools/bibliography.py on a small sample (standard library only).

Run: python3 -I tests/bibliography/check_failures.py. Each case changes one thing in a good sample
tree and expects `--check` to fail with the name and the fix; the good sample passes.
"""

from __future__ import annotations

import contextlib
import importlib.util
import io
import pathlib
import sys
import tempfile

PATH = pathlib.Path(__file__).resolve().parent.parent.parent / "tools" / "bibliography.py"
_SPEC = importlib.util.spec_from_file_location("bibliography", PATH)
assert _SPEC is not None
assert _SPEC.loader is not None
TOOL = importlib.util.module_from_spec(_SPEC)
_SPEC.loader.exec_module(TOOL)
SRC = (
    "/// Adds.\n/// # Arithmetic\npub fn plain(x: f64) -> f64 { x }\n\n"
    "/// Same.\npub fn plain_u(x: f64) -> f64 { x }\n"
)
WORKS = (
    '[book1999]\nkind = "book"\nauthors = ["Smith, A."]\ntitle = "T"\n'
    'year = "1999"\nchecked = "no"\n'
)
FUNCS = (
    '["plain"]\nkind = "textbook"\nmethod = "docs/methods/m.md#plain"\n'
    'refs = [{ work = "book1999", locator = "p. 3", read = "direct", role = "formula" }]\n\n'
    '["plain_u"]\nkind = "same-as"\nof = "plain"\n'
)
METHODS = "# M\n\n## plain\n\n**What it calculates.** x.\n"


def run(root: pathlib.Path, flag: str) -> tuple[int, str]:
    """Run the tool and return the exit code and the output."""
    out = io.StringIO()
    with contextlib.redirect_stdout(out):
        code = TOOL.main([flag, "--root", str(root), "--modules", "src/m.rs"])
    return code, out.getvalue()


def sample(root: pathlib.Path, **change: str) -> None:
    """Write the good sample tree and the generated files."""
    files = {
        "src/m.rs": SRC,
        "docs/bibliography/works.toml": WORKS,
        "docs/bibliography/functions.toml": FUNCS,
        "docs/bibliography/first-gaps.txt": "",
        "docs/missing-citations.txt": "",
        "docs/methods/m.md": METHODS,
        "spec/m.yaml": 'citations:\n  - source: "S"\n    work: book1999\n    read: direct\n',
    }
    files.update({k.replace("__", "/").replace("_toml", ".toml"): v for k, v in change.items()})
    for rel, text in files.items():
        (root / rel).parent.mkdir(parents=True, exist_ok=True)
        (root / rel).write_text(text, encoding="utf-8")
    run(root, "--write")


def expect_fail(name: str, needle: str, **change: str) -> list[str]:
    """Return a fault text when the changed sample is not rejected."""
    with tempfile.TemporaryDirectory() as tmp:
        root = pathlib.Path(tmp)
        sample(root, **change)
        for rel, text in CHANGES.get(name, {}).items():
            (root / rel).write_text(text, encoding="utf-8")
        code, out = run(root, "--check")
    return (
        []
        if code == 1 and needle in out
        else [f"{name}: expected a failure with '{needle}', got {code}: {out}"]
    )


CHANGES: dict[str, dict[str, str]] = {
    "no entry": {"src/m.rs": SRC + "pub fn fresh(x: f64) -> f64 { x }\n"},
    "gap not in first-gaps": {"docs/missing-citations.txt": "plain\treason\n"},
    "complete in gap list": {
        "docs/missing-citations.txt": "plain\treason\n",
        "docs/bibliography/first-gaps.txt": "plain\n",
    },
    "name not in src": {
        "docs/bibliography/functions.toml": FUNCS + '\n["ghost"]\nkind = "same-as"\nof = "plain"\n'
    },
    "ref names no work": {
        "docs/bibliography/functions.toml": FUNCS.replace('work = "book1999"', 'work = "nobody"')
    },
    "via missing": {
        "docs/bibliography/functions.toml": FUNCS.replace('read = "direct"', 'read = "via"')
    },
    "heading missing": {"docs/methods/m.md": "# M\n"},
    "no locator": {
        "docs/bibliography/functions.toml": FUNCS.replace(
            'locator = "p. 3"', 'locator = "missing"'
        ),
        "docs/missing-citations.txt": "plain\tr\n",
        "docs/bibliography/first-gaps.txt": "plain\nplain_u\n",
    },
    "spec says more than the register": {
        "docs/bibliography/functions.toml": FUNCS.replace('"direct"', '"none"').replace(
            'locator = "p. 3"', 'locator = "missing"'
        ),
        "docs/missing-citations.txt": "plain\tr\n",
        "docs/bibliography/first-gaps.txt": "plain\nplain_u\n",
    },
}
NEEDLES = {
    "no entry": "fresh: no entry",
    "gap not in first-gaps": "first-gaps.txt",
    "complete in gap list": "plain: complete but in",
    "name not in src": "ghost: no such public function",
    "ref names no work": "ref names no work: nobody",
    "via missing": "via must name a work",
    "heading missing": "method heading missing",
    "no locator": "a direct or via ref needs a locator",
    "spec says more than the register": "says read: direct; the register says none",
}


def main() -> int:
    """Run all cases."""
    bad: list[str] = []
    with tempfile.TemporaryDirectory() as tmp:
        root = pathlib.Path(tmp)
        sample(root)
        code, out = run(root, "--check")
        if code != 0:
            bad.append(f"good sample failed: {out}")
        made = root / "docs/bibliography/works.bib"
        made.write_text("old\n", encoding="utf-8")
        code, out = run(root, "--check")
        if code != 0 or made.read_text(encoding="utf-8") == "old\n":
            bad.append(f"--check must write works.bib and not compare it: {out}")
    for name, needle in NEEDLES.items():
        bad += expect_fail(name, needle)
    for line in bad:
        print("FAIL", line)
    print("bibliography tests: FAIL" if bad else f"bibliography tests: {len(NEEDLES) + 2} cases ok")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
