# Copyright 2026 Kevin J. Rice
"""Elastic stability mechanics through the stateless C library, in f64 and f32."""

from ._errors import ERRORS, StabilityError
from ._functions import FUNCTIONS, FoundationResult, StabilityFunctions
from ._native import LIB, LibraryNotFoundError

__version__: str = LIB.rm_stability_version().decode()
_EXPORTS = {
    cls.__name__: cls
    for cls in (*ERRORS, StabilityError, LibraryNotFoundError, FoundationResult, StabilityFunctions)
}
globals().update(_EXPORTS | FUNCTIONS)
__all__ = [
    "StabilityError",
    "InvalidInputError",
    "NotFiniteError",
    "NotConvergedError",
    "NullPointerError",
    "PanicError",
    "UnknownError",
    "LibraryNotFoundError",
    "FoundationResult",
    "StabilityFunctions",
    "euler_load",
    "euler_load_f32",
    "euler_stress",
    "euler_stress_f32",
    "euler_slenderness",
    "euler_slenderness_f32",
    "secant_max_stress",
    "secant_max_stress_f32",
    "secant_yield_stress",
    "secant_yield_stress_f32",
    "k_braced",
    "k_braced_f32",
    "k_sway",
    "k_sway_f32",
    "amplification_uniform_load",
    "amplification_uniform_load_f32",
    "amplification_point_load",
    "amplification_point_load_f32",
    "amplification_end_moments",
    "amplification_end_moments_f32",
    "stepped_column_factor",
    "stepped_column_factor_f32",
    "euler_load_foundation",
    "euler_load_foundation_f32",
    "secant_max_stress_unequal",
    "secant_max_stress_unequal_f32",
    "secant_yield_stress_unequal",
    "secant_yield_stress_unequal_f32",
    "g_for_k_braced",
    "g_for_k_braced_f32",
    "g_for_k_sway",
    "g_for_k_sway_f32",
    "stability_functions",
    "stability_functions_f32",
    "amplification_fixed_uniform_end",
    "amplification_fixed_uniform_end_f32",
    "amplification_fixed_uniform_mid",
    "amplification_fixed_uniform_mid_f32",
    "amplification_fixed_point_load",
    "amplification_fixed_point_load_f32",
    "deflection_amplification_uniform_load",
    "deflection_amplification_uniform_load_f32",
    "deflection_amplification_point_load",
    "deflection_amplification_point_load_f32",
    "deflection_amplification_fixed_uniform_load",
    "deflection_amplification_fixed_uniform_load_f32",
    "deflection_amplification_fixed_point_load",
    "deflection_amplification_fixed_point_load_f32",
]
