# Copyright 2026 Kevin J. Rice
"""Elastic stability mechanics through the stateless C library, in f64 and f32.

Plate coefficient pairs return an immutable PlateResult with k and m fields.
"""

from ._functions import EXPORTS
from ._native import LIB

__version__: str = LIB.rm_stability_version().decode()
globals().update(EXPORTS, __all__=list(EXPORTS))
