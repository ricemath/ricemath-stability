# Copyright 2026 Kevin J. Rice
"""Scalar and paired core functions generated from the C argument table."""

import ctypes as ct
from collections.abc import Callable
from dataclasses import make_dataclass as record
from inspect import Parameter as Param
from inspect import Signature

from ._errors import ERRORS, StabilityError, check
from ._native import LIB, TABLE, Detail, LibraryNotFoundError

FoundationResult = record("FoundationResult", [("load", float), ("mode", float)], frozen=True)
PlateResult = record("PlateResult", [("k", float), ("m", float)], frozen=True)
StabilityFunctions = record("StabilityFunctions", [("s", float), ("c", float)], frozen=True)


def factory(name: str, parameters: str, count: int) -> Callable[..., object]:
    """Create an annotated wrapper with Python argument binding and C outputs."""
    result_type = FoundationResult if "foundation" in name else StabilityFunctions
    if name.startswith("plate_"):
        result_type = PlateResult
    result = result_type if count > 1 else float
    params = [Param(p, Param.POSITIONAL_OR_KEYWORD, annotation=float) for p in parameters.split()]
    signature = Signature(params, return_annotation=result)
    scalar = ct.c_float if name.endswith("_f32") else ct.c_double
    native = getattr(LIB, "rm_stability_" + name)

    def invoke(*args: float, **kwargs: float) -> object:
        bound = signature.bind(*args, **kwargs)
        outputs, detail = [scalar() for _ in range(count)], Detail()
        pointers = [ct.byref(out) for out in outputs]
        code = native(*bound.arguments.values(), *pointers, ct.byref(detail))
        check(code, detail)
        values = [out.value for out in outputs]
        return result_type(*values) if count > 1 else values[0]

    for attribute, value in {
        "__name__": name,
        "__doc__": f"Call {name}; raise StabilityError on failure.",
        "__annotations__": dict.fromkeys(parameters.split(), float) | {"return": result},
        "__signature__": signature,
    }.items():
        setattr(invoke, attribute, value)
    return invoke


FUNCTIONS = {
    name + suffix: factory(name + suffix, params, int(count))
    for name, params, count in TABLE
    for suffix in ("", "_f32")
}
EXPORTS = {
    cls.__name__: cls
    for cls in (
        *ERRORS,
        StabilityError,
        LibraryNotFoundError,
        FoundationResult,
        StabilityFunctions,
        PlateResult,
    )
} | FUNCTIONS
