"""Source register of the public functions (standard library only).

python3 -I tools/bibliography.py --check   fail when the register and the code or the files differ
python3 -I tools/bibliography.py --write   write works.bib, the bibliography page, the rustdoc
                                           `# References` parts, the Sources lines of the function
                                           page and the README counts

Form: docs/bibliography/README.md. Options: --root DIR (repository root), --modules a.rs,b.rs
(files under the root that hold the public functions in scope).
"""

from __future__ import annotations

import pathlib
import re
import sys
import tomllib

HERE = pathlib.Path(__file__).resolve().parent.parent
MODULES = [
    "src/alignment.rs",
    "src/batch.rs",
    "src/beamcolumn.rs",
    "src/euler.rs",
    "src/johnson.rs",
    "src/ltb.rs",
    "src/plate.rs",
    "src/secant.rs",
    "src/torsional.rs",
    "src/uncertain.rs",
]
BIB = "docs/bibliography/"
KINDS = {"published", "textbook", "derived", "definition", "algorithm", "constants", "same-as"}
READS = ("none", "via", "direct")
ROLES = {"formula", "algorithm", "constants", "range", "see-also"}
FN = re.compile(r"^(\s*)pub fn (\w+)")
IMPL = re.compile(r"^impl(?:<[^>]*>)?\s+(\w+)(?:<[^>]*>)?\s*\{")
BEGIN, END = "<!-- bibliography:begin -->", "<!-- bibliography:end -->"


def slug(heading: str) -> str:
    """Return the anchor of a heading."""
    return re.sub(r"[^a-z0-9_ -]", "", heading.lower()).replace(" ", "-")


def scan_source(root: pathlib.Path, modules: list[str]) -> dict[str, tuple[str, int]]:
    """Return name -> (file, line index) of each public function (methods as Type::name)."""
    found: dict[str, tuple[str, int]] = {}
    for rel in modules:
        lines = (root / rel).read_text(encoding="utf-8").splitlines()
        owner = None
        for i, line in enumerate(lines):
            if line.startswith("#[cfg(test)]"):
                break
            m = IMPL.match(line)
            if m:
                owner = m.group(1)
            elif line.startswith("}"):
                owner = None
            m = FN.match(line)
            if m and not m.group(1):
                found[m.group(2)] = (rel, i)
            elif m and owner and m.group(1) == "    ":
                found[f"{owner}::{m.group(2)}"] = (rel, i)
    return found


def load(root: pathlib.Path) -> dict:
    """Read the register files."""

    def toml(name: str) -> dict:
        path = root / BIB / name
        return tomllib.loads(path.read_text(encoding="utf-8")) if path.is_file() else {}

    def table(path: pathlib.Path) -> dict[str, str]:
        if not path.is_file():
            return {}
        rows = [
            ln.split("\t", 1) for ln in path.read_text(encoding="utf-8").splitlines() if ln.strip()
        ]
        return {r[0]: (r[1] if len(r) > 1 else "") for r in rows}

    first = root / BIB / "first-gaps.txt"
    return {
        "works": toml("works.toml"),
        "funcs": toml("functions.toml"),
        "gaps": table(root / "docs/missing-citations.txt"),
        "first": set(first.read_text(encoding="utf-8").split()) if first.is_file() else set(),
    }


def entry_of(funcs: dict, name: str) -> dict | None:
    """Return the entry of a function, or of its type wildcard."""
    if name in funcs:
        return funcs[name]
    return funcs.get(name.split("::", maxsplit=1)[0] + "::*") if "::" in name else None


def section(root: pathlib.Path, method: str) -> str | None:
    """Return the text of the method section named by `docs/methods/<module>.md#<anchor>`."""
    path, _, anchor = method.partition("#")
    file = root / path
    if not file.is_file():
        return None
    out, on = [], False
    for line in file.read_text(encoding="utf-8").splitlines():
        if line.startswith("## "):
            if on:
                break
            on = slug(line[3:].strip()) == anchor
        elif on:
            out.append(line)
    return "\n".join(out) if on else None


def complete_map(root: pathlib.Path, data: dict, names: list[str]) -> dict[str, bool]:
    """Return name -> complete, by the rule of docs/bibliography/README.md."""
    funcs, done = data["funcs"], {}

    def is_complete(name: str, depth: int = 0) -> bool:
        e = entry_of(funcs, name)
        if e is None or depth > 8:
            return False
        kind = e.get("kind")
        if kind == "same-as":
            return is_complete(e.get("of", ""), depth + 1)
        if kind in ("definition", "derived"):
            text = section(root, e.get("method", "")) or ""
            word = "**Definition.**" if kind == "definition" else "**Derivation.**"
            return any(ln.startswith(word) for ln in text.splitlines())
        return any(
            r.get("read") in ("direct", "via") and r.get("locator", "missing") != "missing"
            for r in e.get("refs", [])
        )

    for n in names:
        done[n] = is_complete(n)
    return done


def status_faults(name: str, e: dict | None, gaps: dict[str, str], *, is_done: bool) -> list[str]:
    """Return the faults of a function against the gap list."""
    if e is None and name not in gaps:
        return [f'{name}: no entry; add ["{name}"] to {BIB}functions.toml or a gap line']
    if e is None:
        return [f"{name}: in the gap list but has no entry; add its entry to {BIB}functions.toml"]
    if is_done and name in gaps:
        return [f"{name}: complete but in docs/missing-citations.txt; remove that line"]
    if not is_done and name not in gaps:
        return [f"{name}: not complete and not in the gap list; write name<TAB>reason"]
    return []


def ref_faults(name: str, r: dict, works: dict) -> list[str]:
    """Return the faults of one ref of a function."""
    w, bad = r.get("work"), []
    if w not in works:
        bad.append(f"{name}: ref names no work: {w}; add [{w}] to {BIB}works.toml")
    if r.get("read") not in READS:
        bad.append(f"{name}: ref {w}: read must be direct, via or none")
    elif r["read"] == "via" and r.get("via") not in works:
        bad.append(f"{name}: ref {w}: via must name a work of works.toml")
    if r.get("read") in ("direct", "via") and r.get("locator", "missing") == "missing":
        bad.append(f"{name}: ref {w}: a direct or via ref needs a locator that was read")
    if r.get("role") not in ROLES:
        bad.append(f"{name}: ref {w}: role must be one of {sorted(ROLES)}")
    return bad


def entry_faults(root: pathlib.Path, name: str, e: dict, src: dict, works: dict) -> list[str]:
    """Return the faults of one entry of functions.toml."""
    bad: list[str] = []
    owner = name[:-1] if name.endswith("::*") else None
    if (owner is None and name not in src) or (owner and not any(s.startswith(owner) for s in src)):
        bad.append(f"{name}: no such public function in the source; remove the entry")
    if e.get("kind") not in KINDS:
        bad.append(f"{name}: kind must be one of {sorted(KINDS)}")
    if e.get("kind") == "same-as":
        if e.get("of") not in src:
            bad.append(f'{name}: of = "{e.get("of")}" is not a public function')
        return bad
    method = e.get("method", "")
    if section(root, method) is None:
        bad.append(f"{name}: method heading missing; write the section {method or 'a heading'}")
    for r in e.get("refs", []):
        bad += ref_faults(name, r, works)
    return bad


def faults(root: pathlib.Path, modules: list[str]) -> list[str]:
    """Return the faults of the register against the code."""
    src, data = scan_source(root, modules), load(root)
    funcs, works, gaps, first = data["funcs"], data["works"], data["gaps"], data["first"]
    done = complete_map(root, data, sorted(src))
    bad: list[str] = []
    for name in sorted(src):
        bad += status_faults(name, entry_of(funcs, name), gaps, is_done=done[name])
    for name in sorted(gaps):
        if name not in first:
            bad.append(f"{name}: gap name is not in first-gaps.txt; the list only gets shorter")
        if name not in src:
            bad.append(f"{name}: gap name does not exist in the source")
    for name, e in sorted(funcs.items()):
        bad += entry_faults(root, name, e, src, works)
    return bad + spec_faults(root, data)


def read_rank(data: dict) -> dict[str, int]:
    """Return work -> the highest read state of the register."""
    rank: dict[str, int] = {}
    for e in data["funcs"].values():
        for r in e.get("refs", []):
            rank[r.get("work", "")] = max(
                rank.get(r.get("work", ""), 0), READS.index(r.get("read", "none"))
            )
    return rank


def spec_faults(root: pathlib.Path, data: dict) -> list[str]:
    """Return the spec citations that say more than the register."""
    rank, bad = read_rank(data), []
    for spec in sorted((root / "spec").glob("*.yaml")) if (root / "spec").is_dir() else []:
        work = None
        for line in spec.read_text(encoding="utf-8").splitlines():
            if line.startswith("  - source:"):
                work = None
            m = re.match(r"^    work:\s*(\S+)", line)
            if m:
                work = m.group(1)
                if work not in data["works"]:
                    bad.append(f"{spec.name}: work {work} is not in works.toml")
            m = re.match(r"^    read:\s*(\w+)", line)
            if (
                m
                and work is not None
                and work in data["works"]
                and m.group(1) in READS
                and READS.index(m.group(1)) > rank.get(str(work), 0)
            ):
                bad.append(
                    f"{spec.name}: citation of {work} says read: {m.group(1)}; "
                    f"the register says {READS[rank.get(str(work), 0)]}"
                )
    return bad


def surname(a: str) -> str:
    """Return the surname of `Surname, Initials`."""
    return a.split(",", maxsplit=1)[0].strip()


def short(w: dict) -> str:
    """Return a short author and year text."""
    au = w.get("authors", [])
    who = (
        surname(au[0])
        if len(au) == 1
        else (
            f"{surname(au[0])} and {surname(au[1])}"
            if len(au) == 2
            else f"{surname(au[0])} et al."
            if au
            else "unknown"
        )
    )
    return f"{who} ({w.get('year', 'missing')})"


def plain_read(r: dict) -> str:
    """Return the read state of a ref in plain words."""
    return {
        "none": "not read",
        "direct": "read directly",
        "via": f"read through {r.get('via', '?')}",
    }[r.get("read", "none")]


def bib_text(data: dict) -> str:
    """Return works.bib."""
    kinds = {
        "paper": "article",
        "book": "book",
        "report": "techreport",
        "standard": "misc",
        "dataset": "misc",
        "web": "misc",
        "code": "misc",
    }
    out = ["% Written by tools/bibliography.py --write; do not edit by hand.\n"]
    for key, w in sorted(data["works"].items()):
        out.append(f"@{kinds.get(w.get('kind'), 'misc')}{{{key},")
        fields = [
            ("author", " and ".join(w.get("authors", []))),
            ("title", w.get("title")),
            ("year", w.get("year")),
            ("journal" if w.get("kind") == "paper" else "howpublished", w.get("container")),
            ("volume", w.get("volume")),
            ("number", w.get("issue")),
            ("pages", w.get("pages")),
            ("publisher", w.get("publisher")),
            ("edition", w.get("edition")),
            ("doi", w.get("doi")),
            ("url", w.get("url")),
            ("note", "checked: " + str(w.get("checked", "no"))),
        ]
        out += [f"  {k} = {{{v}}}," for k, v in fields if v not in (None, "")]
        out.append("}\n")
    return "\n".join(out)


def page_text(data: dict) -> str:
    """Return the text of docs/pages/bibliography.md."""
    uses: dict[str, list[str]] = {}
    for name, e in sorted(data["funcs"].items()):
        for r in e.get("refs", []):
            uses.setdefault(r.get("work", ""), []).append(
                f"`{name}` ({r.get('role')}; locator {r.get('locator', 'missing')}; "
                f"{plain_read(r)})"
            )
    out = [
        "# Sources of the functions",
        "",
        (
            "Written by `tools/bibliography.py --write`; do not edit by hand. A work that is "
            "not read is a name that the authors of this crate did not read; "
            "its function stays in the gap list."
        ),
        "",
    ]
    for key, w in sorted(data["works"].items()):
        out += [
            f"## {key}",
            "",
            (
                f"{short(w)}, {w.get('title', '')} ({w.get('kind')}). "
                f"Data checked: {w.get('checked', 'no')}."
            ),
            "",
        ]
        out += [f"- {u}" for u in uses.get(key, [])] or ["- No function uses it."]
        out.append("")
    out += (
        ["## Gaps", ""]
        + [f"- `{n}`: {data['gaps'].get(n, '')}" for n in sorted(data["gaps"])]
        + [""]
    )
    return "\n".join(out)


def ref_lines(data: dict, name: str, indent: str, done: dict) -> list[str]:
    """Return the lines of the References block of a function."""
    e = entry_of(data["funcs"], name)
    p = f"{indent}///"
    out = [f"{p} # References", p]
    if e is None:
        return [*out, f"{p} No entry in the register."]
    if e.get("kind") == "same-as":
        out.append(f"{p} Same method as `{e.get('of')}`; see its References.")
        return out
    out.append(f"{p} - Kind: {e.get('kind')}. Method: `{e.get('method')}`.")
    for r in e.get("refs", []):
        w = data["works"].get(r.get("work"), {})
        out.append(
            f"{p} - {short(w)}, {w.get('title', '')}: {r.get('role')}; "
            f"locator {r.get('locator', 'missing')}; {plain_read(r)}."
        )
    out.append(f"{p} - Status: {'complete' if done.get(name) else 'open gap, see the gap list'}.")
    return out


def rewrite_source(text: str, items: list[tuple[int, str]], data: dict, done: dict) -> str:
    """Put the References block in the rustdoc of each function (items: line index, name)."""
    lines = text.split("\n")
    for idx, name in sorted(items, reverse=True):
        indent = lines[idx][: len(lines[idx]) - len(lines[idx].lstrip())]
        docs, j = [], idx - 1
        while j >= 0 and (lines[j].strip().startswith(("///", "#["))):
            if lines[j].strip().startswith("///"):
                docs.insert(0, j)
            j -= 1
        if not docs:
            continue
        start = next((d for d in docs if lines[d].strip() == "/// # References"), None)
        if start is not None:
            stop = start + 1
            while stop in docs and not lines[stop].strip().startswith("/// #"):
                stop += 1
            del lines[start:stop]
            docs = [d for d in docs if d < start] + [d - (stop - start) for d in docs if d >= stop]
        at = next((d for d in docs if lines[d].strip() == "/// # Arithmetic"), docs[-1] + 1)
        block = ref_lines(data, name, indent, done)
        if at <= docs[-1]:
            block.append(f"{indent}///")
        lines[at:at] = block
    return "\n".join(lines)


def page_sources(text: str, data: dict, done: dict) -> str:
    """Put a Sources paragraph in each `### name` section of the function page."""
    parts = re.split(r"(?m)^(?=### )", text)
    for i, part in enumerate(parts):
        m = re.match(r"### (\w+)\n", part)
        e = entry_of(data["funcs"], m.group(1)) if m else None
        if e is None:
            continue
        paras = [p for p in part.rstrip("\n").split("\n\n") if not p.startswith("**Sources:**")]
        if e.get("kind") == "same-as":
            line = f"**Sources:** same method as `{e.get('of')}`."
        else:
            refs = "; ".join(
                f"{short(data['works'].get(str(r.get('work', '')), {}))} ({plain_read(r)})"
                for r in e.get("refs", [])
            )
            state = "complete" if done.get(m.group(1) if m else "") else "open gap"
            line = f"**Sources:** {refs or 'none'}. Method: `{e.get('method')}`. Status: {state}."
        at = next((k + 1 for k, p in enumerate(paras) if p.startswith("**Method:**")), 1)
        paras.insert(at, line)
        parts[i] = "\n\n".join(paras) + "\n\n"
    return "".join(parts)


def generate(root: pathlib.Path, modules: list[str]) -> dict[str, str]:
    """Return path -> the text that --write puts there."""
    src, data = scan_source(root, modules), load(root)
    done = complete_map(root, data, sorted(src))
    out = {
        BIB + "works.bib": bib_text(data),
        "docs/pages/bibliography.md": page_text(data),
    }
    for rel in modules:
        items = [(i, n) for n, (f, i) in src.items() if f == rel and entry_of(data["funcs"], n)]
        text = (root / rel).read_text(encoding="utf-8")
        out[rel] = rewrite_source(text, items, data, done)
    page = root / "docs/pages/functions.md"
    if page.is_file():
        out["docs/pages/functions.md"] = page_sources(page.read_text(encoding="utf-8"), data, done)
    readme = root / "README.md"
    if readme.is_file():
        n, c = len(src), sum(done.values())
        block = (
            f"{BEGIN}\nSources: {c} of {n} public functions in the first modules have a "
            "complete source entry; "
            f"{n - c} are open gaps. See [the source register](docs/pages/bibliography.md) and "
            f"[its form](docs/bibliography/README.md).\n{END}"
        )
        t = readme.read_text(encoding="utf-8")
        if BEGIN in t and END in t:
            t = t[: t.index(BEGIN)] + block + t[t.index(END) + len(END) :]
        else:
            t = t.rstrip("\n") + "\n\n" + block + "\n"
        out["README.md"] = t
    return out


def write_all(root: pathlib.Path, modules: list[str]) -> None:
    """Write the generated files that differ."""
    for rel, text in generate(root, modules).items():
        path = root / rel
        if not path.is_file() or path.read_text(encoding="utf-8") != text:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding="utf-8")


def check_all(root: pathlib.Path, modules: list[str]) -> int:
    """Print the faults of --check and return the exit code."""
    bad = faults(root, modules)
    if not bad:
        for rel, text in generate(root, modules).items():
            if not (root / rel).is_file() or (root / rel).read_text(encoding="utf-8") != text:
                bad.append(f"{rel}: differs from the generated text; run --write")
    for line in bad:
        print(f"bibliography: {line}")
    print("bibliography: FAIL" if bad else "bibliography: ok")
    return 1 if bad else 0


def main(argv: list[str]) -> int:
    """Run the command line."""
    root, modules = HERE, MODULES
    if "--root" in argv:
        root = pathlib.Path(argv[argv.index("--root") + 1])
    if "--modules" in argv:
        modules = argv[argv.index("--modules") + 1].split(",")
    if "--write" in argv:
        write_all(root, modules)
        return 0
    if "--check" in argv:
        return check_all(root, modules)
    print(__doc__)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
