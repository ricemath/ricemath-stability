# Copyright 2026 Kevin J. Rice
"""Scalar and paired core functions generated from the C argument table."""

import ctypes as ct
from collections.abc import Callable
from dataclasses import dataclass
from inspect import Parameter, Signature

from ._errors import check
from ._native import LIB, TABLE, Detail


@dataclass(frozen=True)
class FoundationResult:
    """Foundation critical load and half-wave count."""

    load: float
    mode: float


@dataclass(frozen=True)
class StabilityFunctions:
    """Alignment stability coefficients s and c."""

    s: float
    c: float


def factory(name: str, parameters: str, count: int) -> Callable[..., object]:
    """Create an annotated wrapper with Python argument binding and C outputs."""
    result_type = (
        FoundationResult if name.startswith("euler_load_foundation") else StabilityFunctions
    )
    result = result_type if count > 1 else float
    signature = Signature(
        [
            Parameter(p, Parameter.POSITIONAL_OR_KEYWORD, annotation=float)
            for p in parameters.split()
        ],
        return_annotation=result,
    )
    scalar = ct.c_float if name.endswith("_f32") else ct.c_double

    def invoke(*args: float, **kwargs: float) -> object:
        bound = signature.bind(*args, **kwargs)
        outputs, detail = [scalar() for _ in range(count)], Detail()
        code = getattr(LIB, "rm_stability_" + name)(
            *bound.arguments.values(),
            *(ct.byref(out) for out in outputs),
            ct.byref(detail),
        )
        check(code, detail)
        values = [out.value for out in outputs]
        return result_type(*values) if count > 1 else values[0]

    invoke.__name__, invoke.__doc__ = (
        name,
        f"Call {name}; inputs use consistent units. Raise StabilityError on failure.",
    )
    invoke.__annotations__ = {**dict.fromkeys(parameters.split(), float), "return": result}
    invoke.__signature__ = signature
    return invoke


FUNCTIONS = {
    name + suffix: factory(name + suffix, params, int(count))
    for name, params, count in TABLE
    if name.startswith(
        (
            "euler_",
            "stepped_",
            "secant_",
            "k_",
            "g_for_",
            "stability_",
            "amplification_",
            "deflection_",
        ),
    )
    for suffix in ("", "_f32")
}
