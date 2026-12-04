# Copyright 2026 Kevin J. Rice
"""C ABI declarations and repository-local shared-library loading."""

import ctypes as ct
import os
import sys
from pathlib import Path


class LibraryNotFoundError(OSError):
    """The explicit or repository-local shared library is absent."""


class Detail(ct.Structure):
    """Caller-owned C error detail, with the exact header layout."""

    _fields_ = [
        ("code", ct.c_int32),
        ("set", ct.c_uint32),
        ("expected", ct.c_uint64),
        ("found", ct.c_uint64),
        ("index", ct.c_uint64),
        ("expected_value", ct.c_double),
        ("found_value", ct.c_double),
        ("field", ct.c_char * 32),
        ("reason", ct.c_char * 128),
    ]


# Each row names inputs in C order and the number of output pointers before detail.
TABLE = [
    line.split(":")
    for line in """euler_load:e i l_eff:1
euler_stress:e slenderness:1
euler_slenderness:e stress:1
secant_max_stress:sigma e slenderness ecc:1
secant_yield_stress:yield_stress e slenderness ecc:1
johnson_transition:yield_stress e:1
johnson_stress:yield_stress e slenderness:1
rankine_stress:yield_stress e slenderness:1
k_braced:ga gb:1
k_sway:ga gb:1
torsional_load:e g j cw l_z r0:1
flexural_torsional_symmetric:py pz h:1
flexural_torsional_load:px py pz x0 y0 r0:1
ltb_moment:e g iy j cw l k kw:1
ltb_length:e g iy j cw m:1
plate_k_compression:alpha:2
plate_k_biaxial:alpha phi:2
plate_critical_stress:k e nu t b:1
amplification_uniform_load:p:1
amplification_point_load:p:1
amplification_end_moments:p beta:1
stepped_column_factor:e i1 l1 n1 i2 l2 n2:1
euler_load_foundation:e i l k_f:2
secant_max_stress_unequal:sigma e slenderness ecc_a ecc_b:1
secant_yield_stress_unequal:yield_stress e slenderness ecc_a ecc_b:1
g_for_k_braced:k gb:1
g_for_k_sway:k gb:1
stability_functions:p:2
amplification_fixed_uniform_end:p:1
amplification_fixed_uniform_mid:p:1
amplification_fixed_point_load:p:1
deflection_amplification_uniform_load:p:1
deflection_amplification_point_load:p:1
deflection_amplification_fixed_uniform_load:p:1
deflection_amplification_fixed_point_load:p:1
tangent_modulus:e sigma_02 n sigma:1
tangent_modulus_stress:e sigma_02 n slenderness:1
ltb_moment_monosymmetric:e g iy j cw beta_x l:1
plate_k_compression_clamped:alpha:2
plate_k_compression_free_edge:alpha nu:1""".splitlines()
]
PROTOTYPES = []
for _name, _params, _count in TABLE:
    for _suffix, _scalar in (("", ct.c_double), ("_f32", ct.c_float)):
        PROTOTYPES.append(
            (
                "rm_stability_" + _name + _suffix,
                [_scalar] * len(_params.split())
                + [ct.POINTER(_scalar)] * int(_count)
                + [ct.POINTER(Detail)],
                ct.c_int32,
            ),
        )
# These three fixed functions occur between the original and extended exports.
PROTOTYPES[42:42] = [
    ("rm_stability_error_kind", [ct.c_int32], ct.c_int32),
    ("rm_stability_error_kind_name", [ct.c_int32], ct.c_char_p),
    ("rm_stability_version", [], ct.c_char_p),
]


def load() -> ct.CDLL:
    """Load the explicit library, or the platform's repository release library."""
    filename = {
        "darwin": "libricemath_stability_capi.dylib",
        "win32": "ricemath_stability_capi.dll",
    }.get(sys.platform, "libricemath_stability_capi.so")
    fallback = Path(__file__).resolve().parents[2] / "target" / "release" / filename
    explicit = os.environ.get("RICEMATH_STABILITY_LIB")
    chosen = Path(explicit) if explicit is not None else fallback
    if not chosen.is_file():
        message = f"Library not found: RICEMATH_STABILITY_LIB={explicit!r}; default={fallback}"
        raise LibraryNotFoundError(message)
    library = ct.CDLL(str(chosen.resolve()))
    for name, args, result in PROTOTYPES:
        function = getattr(library, name)
        function.argtypes, function.restype = args, result
    return library


LIB = load()
