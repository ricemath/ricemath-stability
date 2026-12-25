# Copyright 2026 Kevin J. Rice
"""C ABI declarations and repository-local shared-library loading."""

import ctypes as c
import importlib.util
import os
import sys
from pathlib import Path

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


TABLE = [
    row.split(":")
    for row in """euler_load:e i l_eff:1
euler_stress:e slenderness:1;euler_slenderness:e stress:1
secant_max_stress:sigma e slenderness ecc:1;secant_yield_stress:yield_stress e slenderness ecc:1
johnson_transition:yield_stress e:1;johnson_stress:yield_stress e slenderness:1
rankine_stress:yield_stress e slenderness:1;k_braced:ga gb:1;k_sway:ga gb:1
torsional_load:e g j cw l_z r0:1;flexural_torsional_symmetric:py pz h:1
flexural_torsional_load:px py pz x0 y0 r0:1;ltb_moment:e g iy j cw l k kw:1
ltb_length:e g iy j cw m:1;plate_k_compression:alpha:2;plate_k_biaxial:alpha phi:2
plate_critical_stress:k e nu t b:1;amplification_uniform_load:p:1;amplification_point_load:p:1
amplification_end_moments:p beta:1;stepped_column_factor:e i1 l1 n1 i2 l2 n2:1
euler_load_foundation:e i l k_f:2;secant_max_stress_unequal:sigma e slenderness ecc_a ecc_b:1
secant_yield_stress_unequal:yield_stress e slenderness ecc_a ecc_b:1;g_for_k_braced:k gb:1
g_for_k_sway:k gb:1;stability_functions:p:2;amplification_fixed_uniform_end:p:1
amplification_fixed_uniform_mid:p:1;amplification_fixed_point_load:p:1
deflection_amplification_uniform_load:p:1;deflection_amplification_point_load:p:1
deflection_amplification_fixed_uniform_load:p:1;deflection_amplification_fixed_point_load:p:1
tangent_modulus:e sigma_02 n sigma:1;tangent_modulus_stress:e sigma_02 n slenderness:1
ltb_moment_monosymmetric:e g iy j cw beta_x l:1;plate_k_compression_clamped:alpha:2
plate_k_compression_free_edge:alpha nu:1""".replace("\n", ";").split(";")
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


def module_file() -> Path | None:
    """Return the file of the pyo3 module without an import, or None when it is not installed."""
    spec = importlib.util.find_spec(f"{__package__}._native_pyo3")
    return Path(spec.origin) if spec is not None and spec.origin else None


def load() -> c.CDLL:
    """Load the explicit, the wheel's, the repository release or the pyo3 module's C library."""
    stem = "ricemath_stability_capi"
    filename = stem + ".dll" if sys.platform == "win32" else "lib" + stem + ".so"
    if sys.platform == "darwin":
        filename = "lib" + stem + ".dylib"
    here = Path(__file__).resolve().parent
    bundled = here / "_lib" / filename
    fallback = here.parents[1] / "target" / "release" / filename
    native = module_file()
    explicit = os.environ.get("RICEMATH_STABILITY_LIB")
    if explicit is not None:
        chosen = Path(explicit)
    elif bundled.is_file():
        chosen = bundled
    elif fallback.is_file() or native is None:
        chosen = fallback
    else:
        chosen = native
    if not chosen.is_file():
        message = (
            f"Library not found: RICEMATH_STABILITY_LIB={explicit!r}; "
            f"wheel={bundled}; default={fallback}; module={native}"
        )
        raise LibraryNotFoundError(message)
    library = c.CDLL(str(chosen.resolve()))
    for name, args, result in PROTOTYPES:
        function = getattr(library, name)
        function.argtypes, function.restype = args, result
    return library


LIB = load()
