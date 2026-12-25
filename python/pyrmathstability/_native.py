# Copyright 2026 Kevin J. Rice
"""C ABI declarations and repository-local shared-library loading."""

import ctypes as c
import os
import sys
from pathlib import Path

from ._table import TABLE
from ._types import LibraryNotFoundError


class Detail(c.Structure):
    """Caller-owned C error detail, with the exact header layout."""

    _fields_ = [
        ("code", c.c_int32),
        ("set", c.c_uint32),
        *((name, c.c_uint64) for name in ("expected", "found", "index")),
        ("expected_value", c.c_double),
        ("found_value", c.c_double),
        ("field", c.c_char * 32),
        ("reason", c.c_char * 128),
    ]


PROTOTYPES = []
for _name, _params, _count in TABLE:
    for _suffix, _scalar in (("", c.c_double), ("_f32", c.c_float)):
        _args = [_scalar] * len(_params.split()) + [c.POINTER(_scalar)] * int(_count)
        _symbol = "rm_stability_" + _name + _suffix
        PROTOTYPES.append((_symbol, [*_args, c.POINTER(Detail)], c.c_int32))
# These three fixed functions occur between the original and extended exports.
PROTOTYPES[42:42] = [
    ("rm_stability_error_kind", [c.c_int32], c.c_int32),
    ("rm_stability_error_kind_name", [c.c_int32], c.c_char_p),
    ("rm_stability_version", [], c.c_char_p),
]


def load() -> c.CDLL:
    """Load the explicit, the installed wheel's, or the repository release library."""
    stem = "ricemath_stability_capi"
    filename = stem + ".dll" if sys.platform == "win32" else "lib" + stem + ".so"
    if sys.platform == "darwin":
        filename = "lib" + stem + ".dylib"
    here = Path(__file__).resolve().parent
    bundled = here / "_lib" / filename
    fallback = here.parents[1] / "target" / "release" / filename
    explicit = os.environ.get("RICEMATH_STABILITY_LIB")
    installed = bundled if bundled.is_file() else fallback
    chosen = Path(explicit) if explicit is not None else installed
    if not chosen.is_file():
        message = (
            f"Library not found: RICEMATH_STABILITY_LIB={explicit!r}; "
            f"wheel={bundled}; default={fallback}"
        )
        raise LibraryNotFoundError(message)
    library = c.CDLL(str(chosen.resolve()))
    for name, args, result in PROTOTYPES:
        function = getattr(library, name)
        function.argtypes, function.restype = args, result
    return library


LIB = load()
