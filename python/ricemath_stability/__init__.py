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
globals().update(_EXPORTS)
globals().update(FUNCTIONS)
__all__ = list(_EXPORTS) + list(FUNCTIONS)
