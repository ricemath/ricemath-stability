"""Check that decimal literals in the Rust files of tools/exact_scope.txt are exact.

Rule: an exact number is an integer, a fraction of two integers (`1.0 / 3.0`), a number of a
standard or a mathematical constant; it is never rounded decimal text. A decimal literal passes
when its value is an integer or has a power of two as denominator, or when a mark covers it:
`// cited: SOURCE` (measured or fitted number), `// cited-begin: SOURCE` ... `// cited-end`,
`// exact-ok: REASON` (tolerance or limit of an algorithm), `// exact-ok-begin: REASON` ...
`// exact-ok-end` (table of constants with its formula). A mark needs text after the colon.
Only the code before a line `#[cfg(test)]` is read; comments, strings and char literals are not.
Standard library only. Run with `python3 -I tools/check_exact_numbers.py [--self-test]`.
"""

import re
import sys
from fractions import Fraction
from pathlib import Path

SCOPE = "tools/exact_scope.txt"
TEST_LINE = "#[cfg(test)]"
MESSAGE = "literal {} is not exact; use a fraction or mark"
IDENT = re.compile(r"[A-Za-z0-9_]")
NUMBER = re.compile(
    r"""(?P<digits>[0-9][0-9_]*)
    (?P<frac>\.(?![.A-Za-z_])[0-9_]*)?
    (?P<exp>[eE][+-]?_*[0-9][0-9_]*)?
    (?P<suffix>[A-Za-z][A-Za-z0-9_]*)?""",
    re.VERBOSE,
)
RAW_START = re.compile(r"b?r(#*)\"")
MARKS = ("cited-begin", "cited-end", "cited", "exact-ok-begin", "exact-ok-end", "exact-ok")


def _raw_string_end(text: str, i: int, hashes: str) -> int:
    """Return the index after the raw string whose body starts at i."""
    end = text.find('"' + hashes, i)
    return len(text) if end < 0 else end + 1 + len(hashes)


def _string_end(text: str, i: int) -> int:
    """Return the index after the string whose body starts at i."""
    while i < len(text):
        if text[i] == "\\":
            i += 2
        elif text[i] == '"':
            return i + 1
        else:
            i += 1
    return len(text)


def _char_end(text: str, i: int) -> int:
    """Return the end of a char literal at i (the quote), or -1 for a lifetime."""
    if text[i + 1 : i + 2] == "\\":
        end = text.find("'", i + 3)
        return -1 if end < 0 else end + 1
    if text[i + 2 : i + 3] == "'":
        return i + 3
    return -1


def _block_end(text: str, i: int) -> int:
    """Return the index after the nested block comment that starts at i."""
    depth = 0
    while i < len(text):
        pair = text[i : i + 2]
        if pair == "/*":
            depth += 1
            i += 2
        elif pair == "*/":
            depth -= 1
            i += 2
            if depth == 0:
                return i
        else:
            i += 1
    return len(text)


def _skip(text: str, i: int) -> int:
    """Return the end of the string, comment or char literal at i, or i when none starts."""
    raw = RAW_START.match(text, i) if text[i] in "rb" and not _after_ident(text, i) else None
    if raw:
        return _raw_string_end(text, raw.end(), raw.group(1))
    if text[i] == '"':
        return _string_end(text, i + 1)
    if text[i] == "'":
        end = _char_end(text, i)
        return i + 1 if end < 0 else end
    if text.startswith("/*", i):
        return _block_end(text, i)
    return i


def _after_ident(text: str, i: int) -> bool:
    """Tell whether the character before i belongs to an identifier."""
    return i > 0 and IDENT.match(text[i - 1]) is not None


def split_code(text: str) -> tuple[str, dict[int, str]]:
    """Blank strings and comments; return the code and the `//` comment of each line."""
    out: list[str] = []
    comments: dict[int, str] = {}
    i = 0
    line = 1
    while i < len(text):
        if text.startswith("//", i):
            end = text.find("\n", i)
            end = len(text) if end < 0 else end
            comments[line] = text[i + 2 : end]
            i = end
            continue
        end = _skip(text, i)
        if end == i:
            out.append(text[i])
            line += text[i] == "\n"
            i += 1
            continue
        chunk = text[i:end]
        out.append("".join(c if c == "\n" else " " for c in chunk))
        line += chunk.count("\n")
        i = end
    return "".join(out), comments


def _is_tuple_index(code: str, start: int) -> bool:
    """Tell whether the number at start follows `value.` as a tuple index."""
    if start < 2 or code[start - 1] != ".":
        return False
    before = code[start - 2]
    return before != "." and (IDENT.match(before) is not None or before in ")]")


def _decimal_value(match: re.Match[str]) -> Fraction | None:
    """Return the value of a decimal literal, or None when the token is not one."""
    suffix = match.group("suffix") or ""
    if suffix and not (suffix[0] == "f" and suffix[1:] in ("32", "64")):
        if match.group("frac") is None and match.group("exp") is None:
            return None
        if suffix[0] != "f":
            return None
    if match.group("frac") is None and match.group("exp") is None and not suffix:
        return None
    digits = match.group("digits") + (match.group("frac") or "")
    digits = digits.replace("_", "")
    if digits.endswith("."):
        digits += "0"
    exp = (match.group("exp") or "").replace("_", "")
    return Fraction(digits + exp)


def _is_exact(value: Fraction) -> bool:
    """Tell whether the denominator of value is a power of two."""
    den = value.denominator
    return den & (den - 1) == 0


def _other_literal(code: str, i: int) -> int:
    """Return the end of a hexadecimal, octal or binary literal at i, or i."""
    if code[i] == "0" and code[i + 1 : i + 2] in ("x", "o", "b"):
        j = i + 2
        while j < len(code) and IDENT.match(code[j]):
            j += 1
        return j
    return i


def find_literals(code: str) -> list[tuple[int, str, Fraction]]:
    """Return (line, text, value) of each decimal literal of the code."""
    found: list[tuple[int, str, Fraction]] = []
    i = 0
    while i < len(code):
        if not code[i].isdigit() or _after_ident(code, i):
            i += 1
            continue
        skip = _other_literal(code, i)
        if skip != i:
            i = skip
            continue
        match = NUMBER.match(code, i)
        if match is None:
            i += 1
            continue
        i = match.end()
        value = None if _is_tuple_index(code, match.start()) else _decimal_value(match)
        if value is not None:
            found.append((code.count("\n", 0, match.start()) + 1, match.group(0), value))
    return found


def parse_mark(comment: str) -> tuple[str, str] | None:
    """Return (name, text) when the comment starts with a mark."""
    body = comment.strip()
    for name in MARKS:
        if body.startswith(name + ":") or (body == name and name.endswith("-end")):
            return name, body[len(name) + 1 :].strip()
    return None


def marked_lines(comments: dict[int, str], total: int, name: str) -> tuple[set[int], list[int]]:
    """Return the lines covered by the marks of one family and the lines of empty marks."""
    covered: set[int] = set()
    empty: list[int] = []
    open_region = False
    for line in range(1, total + 1):
        mark = parse_mark(comments.get(line, ""))
        kind, text = mark or ("", "")
        if kind in (name, name + "-begin") and not text:
            empty.append(line)
        if kind == name + "-begin" and text:
            open_region = True
        elif kind == name + "-end":
            open_region = False
        if open_region or (kind == name and text):
            covered.add(line)
    return covered, empty


def check_text(label: str, text: str) -> list[str]:
    """Return the error messages for the Rust text."""
    lines = text.split("\n")
    for number, line in enumerate(lines):
        if line.strip() == TEST_LINE:
            text = "\n".join(lines[:number])
            break
    code, comments = split_code(text)
    total = text.count("\n") + 1
    errors: list[str] = []
    covered: set[int] = set()
    for name in ("cited", "exact-ok"):
        lines_ok, empty = marked_lines(comments, total, name)
        covered |= lines_ok
        errors += [f"{label}:{n}: mark {name} has no text" for n in empty]
    for line, literal, value in find_literals(code):
        if not _is_exact(value) and line not in covered:
            errors.append(f"{label}:{line}: " + MESSAGE.format(literal))
    return errors


def read_scope() -> list[str]:
    """Return the paths of the scope file; stop when one is not a file."""
    paths = [p.strip() for p in Path(SCOPE).read_text(encoding="utf-8").splitlines() if p.strip()]
    for path in paths:
        if not Path(path).is_file():
            sys.exit(f"{SCOPE}: {path} is not a file")
    return paths


def run_check() -> int:
    """Check every file of the scope."""
    errors: list[str] = []
    for path in read_scope():
        errors += check_text(path, Path(path).read_text(encoding="utf-8"))
    for error in errors:
        print(error)
    if errors:
        return 1
    print("check_exact_numbers: ok")
    return 0


PASSING = [
    "let a = 1.0 / 3.0;",
    "0.5 + 1.5 + 0.125 + 1e3 + 1e0 + 2.0e1",
    "let a = 0.1; // cited: Smith 1990",
    "// cited-begin: Smith 1990\n0.1\n0.2\n// cited-end",
    "let a = 1e-18; // exact-ok: stop limit",
    "// exact-ok-begin: formula 4/405\n0.3\n// exact-ok-end",
    "7 0xFF 0b1 0o7 1_000",
    "pair.0 + pair.1.0",
    "1..2",
    "1.max(2)",
    "3u8",
    'let s = "0.1";',
    "// 0.1 in a comment",
    "/* a /* 0.1 */ 0.2 */ let a = 1;",
    'let s = r#"0.3"#;',
    "3f64 + 2_f32 + 1_000.5",
    "let a = 1;\n#[cfg(test)]\nlet b = 0.3;",
    "fn f<'a>(x: &'a f64) {}",
    "let c = '0'; let d = '\\'';",
]
FAILING = [
    "0.3333333333333333",
    "0.1_f64",
    "0.1f32",
    "1e-7",
    "2.5e-3",
    "3.1_41",
    "1_000.1",
    "1.1e0",
    "0.1; // cited:",
    "0.1; // exact-ok:",
    "// cited-begin:\n1",
    "// cited-begin: x\n// cited-end\n0.1",
    "0.1; // note: cited: x",
]


def self_test() -> int:
    """Run the cases on text in memory."""
    bad = [f"must pass: {t!r}" for t in PASSING if check_text("t.rs", t)]
    bad += [f"must fail: {t!r}" for t in FAILING if not check_text("t.rs", t)]
    message = check_text("t.rs", "x\n0.3333333333333333")
    if message != ["t.rs:2: literal 0.3333333333333333 is not exact; use a fraction or mark"]:
        bad.append(f"bad message: {message}")
    for item in bad:
        print(item)
    if bad:
        return 1
    print("check_exact_numbers self-test: ok")
    return 0


def main() -> int:
    """Run the self-test or the check."""
    return self_test() if sys.argv[1:] == ["--self-test"] else run_check()


if __name__ == "__main__":
    sys.exit(main())
