# Copyright 2026 Kevin J. Rice
"""Elastic stability mechanics through the stateless core library, in f64 and f32.

The package uses the pyo3 module pyrmathstability._native_pyo3 when it is present, else the ctypes
layer over the C library. BACKEND is "pyo3" or "ctypes". Plate coefficient pairs return an
immutable PlateResult with k and m fields.
"""

from importlib import import_module

try:
    _pyo3 = import_module("pyrmathstability._native_pyo3")
except ImportError:
    _ctypes = import_module("pyrmathstability._functions")
    BACKEND: str = "ctypes"
    __version__: str = import_module("pyrmathstability._native").LIB.rm_stability_version().decode()
    _exports = dict(_ctypes.EXPORTS)
else:
    BACKEND = "pyo3"
    __version__ = _pyo3.__version__
    _exports = {name: getattr(_pyo3, name) for name in _pyo3.__all__}
_exports = import_module("pyrmathstability._number_forms").wrap_all(_exports)
_exports = import_module("pyrmathstability._measured").wrap_all(_exports)
globals().update(_exports, __all__=[*_exports])
