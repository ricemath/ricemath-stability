#!/usr/bin/env python3
"""Check the user pages of ricemath-stability (standard library only).

Usage: python3 -I tools/check_pages.py [--self-test]
"""
import glob
import os
import re
import sys
import tempfile

B = "https://github.com/ricemath/ricemath-stability/blob/main/"
U = B + "docs/pages/under-construction.md#"
LANGUAGES = (
    "**Languages:** [Rust](" + B + "README.md) | [Go](" + B + "go/README.md) | [Python](" + B + "python/README.md)"
    " | [JavaScript and TypeScript](" + B + "wasm/js/README.md) | [C](" + B + "docs/c-api.md)"
    " | [R (under construction)](" + U + "r) | [Perl](" + B + "docs/perl.md)"
    " | [Java (under construction)](" + U + "java) | [Ada (under construction)](" + U + "ada)"
    " | [Kotlin (under construction)](" + U + "kotlin) | [Fortran (under construction)](" + U + "fortran)"
    " | [MATLAB and Octave](" + B + "docs/matlab.md) | [C# and .NET (under construction)](" + U + "csharp)"
    " | [Excel](" + B + "docs/excel-xll.md) | [PHP (under construction)](" + U + "php)"
    " | [Swift (under construction)](" + U + "swift) | [Visual Basic (under construction)](" + U + "vb)"
)
FOOTER = (
    "---\n**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.\n\n"
    "Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](" + B + "LICENSE-MIT) or the "
    "[Apache Licence 2.0](" + B + "LICENSE-APACHE), at your option.\n\n<!-- user-page -->"
)
MARK = "<!-- user-page -->"
BANNED = ["factory-progress", "dev-0", "PLAN.md", "mutants", "lint standard", "fixture", "route O", "route X",
          "not yet published", "names no overlap"]
PAGES = ["README.md", "python/README.md", "wasm/js/README.md", "go/README.md", "docs/*.md", "docs/pages/*.md"]
HEAD = re.compile(r"^(#{1,6})\s+(.*)$")
PLAIN = re.compile(r"\*\*In plain words:\*\*\s*(.*?)(?:\n\s*\n|\Z)", re.S)


def key(name):
    return name.replace("_", "").lower()


def ws(text):
    return " ".join(text.split())


def root_functions(root):
    text = open(os.path.join(root, "src/lib.rs"), encoding="utf-8").read()
    names = []
    for block in re.findall(r"^pub use\s+\w+::(\{[^}]*\}|\w+);", text, re.M):
        names += [n.strip() for n in block.strip("{}").split(",")]
    return sorted(n for n in names if re.fullmatch(r"[a-z][a-z0-9_]*", n))


def sections(text):
    """Return (header text, section text) for each header; a section ends at a header of the same or higher level."""
    lines = text.split("\n")
    heads = [(i, len(m.group(1)), m.group(2)) for i, ln in enumerate(lines) if (m := HEAD.match(ln))]
    out = []
    for n, (i, level, title) in enumerate(heads):
        end = len(lines)
        for j, lv, _ in heads[n + 1:]:
            if lv <= level:
                end = j
                break
        out.append((title, "\n".join(lines[i + 1:end])))
    return out


def documented(text, fkeys):
    """Map function key to the section text that a header names."""
    found = {}
    for title, body in sections(text):
        for word in re.findall(r"[A-Za-z_][A-Za-z0-9_]*", title):
            k = key(word)
            k = k[3:] if k.startswith("new") and k[3:] in fkeys else k
            if k in fkeys and k not in found:
                found[k] = body
    return found


def plain_words(root, names):
    text = open(os.path.join(root, "docs/pages/functions.md"), encoding="utf-8").read()
    found = documented(text, {key(n) for n in names})
    hits = {k: PLAIN.search(body) for k, body in found.items()}
    return {k: ws(m.group(1)) for k, m in hits.items() if m and m.group(1).strip()}


def check_functions(root, names):
    faults = []
    path = os.path.join(root, "docs/pages/functions.md")
    if not os.path.exists(path):
        return ["docs/pages/functions.md: the file is missing"]
    text = open(path, encoding="utf-8").read()
    heads = {ws(t.strip("` ")) for t, _ in sections(text)}
    plain = plain_words(root, names)
    for n in names:
        if n not in heads:
            faults.append("docs/pages/functions.md: no '### %s' header" % n)
        elif key(n) not in plain:
            faults.append("docs/pages/functions.md: no 'In plain words' paragraph for %s" % n)
    return faults


def check_page(root, rel, names, plain):
    text = open(os.path.join(root, rel), encoding="utf-8").read()
    if MARK not in text:
        return []
    faults = []
    if LANGUAGES not in text:
        faults.append("%s: the Languages line is missing or changed" % rel)
    if FOOTER not in text:
        faults.append("%s: the footer text is missing or changed" % rel)
    own = os.path.basename(rel) in ("functions.md", "under-construction.md") and rel.startswith("docs/pages/")
    if not own and not re.search(r"^## Release notes\s*$", text, re.M):
        faults.append("%s: the '## Release notes' section is missing" % rel)
    split = re.search(r"^## Technical notes\s*$", text, re.M)
    main = text[:split.start()] if split else text
    if split and re.search(r"^## ", text[split.end():], re.M):
        faults.append("%s: '## Technical notes' is not the last section" % rel)
    for word in BANNED:
        if word in main:
            faults.append("%s: banned text '%s'" % (rel, word))
    if own:
        return faults
    fkeys = {key(n) for n in names}
    found = documented(main, fkeys)
    for k, body in found.items():
        if k in plain and plain[k] not in ws(body):
            faults.append("%s: the 'In plain words' paragraph of %s differs from functions.md" % (rel, k))
    words = " ".join(re.findall(r"^Not in this language:\s*(.*)$", main, re.M))
    left = {k[3:] if k.startswith("new") and k[3:] in fkeys else k
            for k in map(key, re.findall(r"[A-Za-z_][A-Za-z0-9_]*", words))}
    for n in names:
        if key(n) not in found and key(n) not in left:
            faults.append("%s: function %s has no section and no 'Not in this language' line" % (rel, n))
    return faults


def check(root):
    names = root_functions(root)
    faults = check_functions(root, names)
    plain = plain_words(root, names) if not faults else {}
    files = sorted({f for p in PAGES for f in glob.glob(os.path.join(root, p))})
    for f in files:
        faults += check_page(root, os.path.relpath(f, root), names, plain)
    return faults


def self_test():
    def build(tmp, fn_text=None, page_text=None):
        def put(rel, text):
            os.makedirs(os.path.dirname(os.path.join(tmp, rel)), exist_ok=True)
            open(os.path.join(tmp, rel), "w", encoding="utf-8").write(text)
        put("src/lib.rs", "pub use error::Error;\npub use euler::{euler_load, k_braced};\n")
        base = "# T\n\n" + LANGUAGES + "\n\n"
        fn = fn_text or (base + "### euler_load\n\n**In plain words:** It gives a force.\n\n### k_braced\n\n"
                         "**In plain words:** It gives K.\n\n" + FOOTER + "\n")
        put("docs/pages/functions.md", fn)
        page = page_text or (base + "### EulerLoad\n\n**In plain words:** It gives a\nforce.\n\nNot in this language: k_braced\n\n"
                             "## Release notes\n\nNew.\n\n" + FOOTER + "\n\n## Technical notes\n\nfixture\n")
        put("python/README.md", page)

    cases = []
    with tempfile.TemporaryDirectory() as tmp:
        build(tmp)
        cases.append(("good pages pass", check(tmp) == []))
    base = "# T\n\n" + LANGUAGES + "\n\n"
    page = base + "### euler_load\n\n**In plain words:** It gives a force.\n\nNot in this language: k_braced\n\n## Release notes\n\nNew.\n\n" + FOOTER + "\n"
    variants = {
        "missing function section": dict(fn_text=base + "### euler_load\n\n**In plain words:** It gives a force.\n\n" + FOOTER + "\n"),
        "no plain words paragraph": dict(fn_text=base + "### euler_load\n\nText.\n\n### k_braced\n\n**In plain words:** K.\n\n" + FOOTER + "\n"),
        "changed plain words": dict(page_text=page.replace("It gives a force.", "It gives a push.")),
        "missing footer": dict(page_text=page.replace(FOOTER, MARK)),
        "banned text": dict(page_text=page.replace("New.", "See PLAN.md.")),
        "missing languages line": dict(page_text=page.replace(LANGUAGES, "")),
        "missing release notes": dict(page_text=page.replace("## Release notes", "## News")),
        "function left out": dict(page_text=page.replace("Not in this language: k_braced", "")),
    }
    for name, kw in variants.items():
        with tempfile.TemporaryDirectory() as tmp:
            build(tmp, **kw)
            cases.append((name + " fails", bool(check(tmp))))
    with tempfile.TemporaryDirectory() as tmp:
        build(tmp, page_text=page)
        cases.append(("plain page passes", check(tmp) == []))
    for name, ok in cases:
        print("self-test %s: %s" % ("ok" if ok else "FAIL", name))
    return 0 if all(ok for _, ok in cases) else 1


def main():
    if "--self-test" in sys.argv[1:]:
        return self_test()
    root = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
    faults = check(root)
    print("\n".join("check_pages: " + f for f in faults) or "check_pages: ok")
    return 1 if faults else 0


if __name__ == "__main__":
    sys.exit(main())
