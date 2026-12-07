# Copyright 2026 Kevin J. Rice
"""Result classes and the loader error, shared by the ctypes layer and the pyo3 module.

This module loads no library, so the pyo3 module can use it when the C library is absent.
"""

from dataclasses import make_dataclass as record


class LibraryNotFoundError(OSError):
    """The explicit or repository-local shared library is absent."""


FoundationResult = record("FoundationResult", [("load", float), ("mode", float)], frozen=True)
PlateResult = record("PlateResult", [("k", float), ("m", float)], frozen=True)
StabilityFunctions = record("StabilityFunctions", [("s", float), ("c", float)], frozen=True)
for _cls in (FoundationResult, PlateResult, StabilityFunctions):
    _cls.__module__ = "pyrmstability._types"
