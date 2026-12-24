"""Write the propagate declarations of the optional C header; --check writes nothing."""

from __future__ import annotations

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
HEADER = pathlib.Path("capi/include/ricemath_stability_uncertain.h")
SOURCE = pathlib.Path("capi/src/propagate.rs")
BEGIN = "/* BEGIN GENERATED PROPAGATE DECLARATIONS (python3 -I tools/gen_capi_propagate.py) */"
END = "/* END GENERATED PROPAGATE DECLARATIONS */"
PARAMS = ("const {t} *value, const {t} *std_dev, const {t} *corr, {t} *out_value, "
          "{t} *out_std_dev, int32_t *out_note, {t} *out_grad, rm_stability_error_detail *detail")


def block() -> str:
    """Return declarations in source order, from the prop! invocations."""
    source = (ROOT / SOURCE).read_text(encoding="utf-8")
    lines = [BEGIN]
    for match in re.finditer(r'^prop! \{"[^"\n]*", (\w+), (\w+),', source, re.MULTILINE):
        for name, ctype in ((match[1], "double"), (match[2], "float")):
            lines.append(f"int32_t {name}({PARAMS.format(t=ctype)});")
    return "\n".join([*lines, END])


def main() -> None:
    """Replace the generated block, or report staleness with exit 1 without writing."""
    path = ROOT / HEADER
    text = path.read_text(encoding="utf-8")
    pattern = re.compile(re.escape(BEGIN) + r".*?" + re.escape(END), re.DOTALL)
    if pattern.search(text) is None:
        print(f"missing markers: {HEADER}")
        sys.exit(2)
    generated = pattern.sub(lambda _: block(), text)
    if sys.argv[1:] == ["--check"]:
        if generated != text:
            print(f"stale: {HEADER}")
            sys.exit(1)
    elif sys.argv[1:]:
        print("usage: python3 -I tools/gen_capi_propagate.py [--check]", file=sys.stderr)
        sys.exit(2)
    else:
        path.write_text(generated, encoding="utf-8")


if __name__ == "__main__":
    main()
