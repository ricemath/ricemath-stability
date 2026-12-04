# Copyright 2026 Kevin J. Rice
"""Elastic stability mechanics through the stateless C library, in f64 and f32."""

from ._functions import EXPORTS
from ._functions import PUBLIC_NAMES as __all__
from ._native import LIB

__version__: str = LIB.rm_stability_version().decode()
globals().update(EXPORTS)
