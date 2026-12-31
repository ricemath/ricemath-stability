# Copyright 2026 Kevin J. Rice
"""Select scalar forms without importing optional numeric packages."""

import ctypes as ct
import functools
import sys
from collections.abc import Callable, Sequence
from fractions import Fraction
from importlib import import_module
from inspect import Parameter, Signature
from typing import Any

from ._number_forms import FORMS
from ._table import TABLE


class Ratio(ct.Structure):
    """The exact signed 64-bit numerator and denominator of the C ratio ABI."""

    _fields_ = [("num", ct.c_int64), ("den", ct.c_int64)]


def checked_float(value: object) -> object:
    """Convert exact inputs, refusing an integer that binary64 cannot represent."""
    if isinstance(value, bool):
        message = "bool is not a real argument"
        raise TypeError(message)
    if isinstance(value, (int, Fraction)):
        converted = float(value)
        if (isinstance(value, int) or value.denominator == 1) and converted != value:
            message = "integer cannot be represented exactly as float"
            raise ValueError(message)
        return converted
    return value


def ratio_call(name: str, values: Sequence[int | Fraction], count: int) -> object:
    """Use the C ratio form with checked ABI bounds and the usual result classes."""
    native = import_module("pyrmathstability._native")
    errors = import_module("pyrmathstability._errors")
    types = import_module("pyrmathstability._types")
    ratios = []
    for value in values:
        checked_float(value)
        fraction = Fraction(value)
        if not (-(2**63) <= fraction.numerator < 2**63 and fraction.denominator < 2**63):
            message = "ratio numerator and denominator must fit signed 64-bit integers"
            raise OverflowError(message)
        ratios.append(Ratio(fraction.numerator, fraction.denominator))
    function = getattr(native.LIB, "rm_stability_" + name + "_ratio")
    function.argtypes = (
        [Ratio] * len(values) + [ct.POINTER(ct.c_double)] * count + [ct.POINTER(native.Detail)]
    )
    function.restype = ct.c_int32
    outputs, detail = [ct.c_double() for _ in range(count)], native.Detail()
    code = function(*ratios, *(ct.byref(out) for out in outputs), ct.byref(detail))
    errors.check(code, detail)
    result = [out.value for out in outputs]
    if count == 1:
        return result[0]
    result_type = types.FoundationResult if "foundation" in name else types.StabilityFunctions
    if name.startswith("plate_"):
        result_type = types.PlateResult
    return result_type(*result)


def wrap(
    name: str,
    plain: Callable[..., object],
    narrow: Callable[..., object] | None,
    params: str,
    count: int,
    *,
    ratio: bool,
    explicit_f32: bool = False,
) -> Callable[..., object]:
    """Bind the original signature and select the generated forms by real argument types."""
    signature = Signature([Parameter(p, Parameter.POSITIONAL_OR_KEYWORD) for p in params.split()])

    @functools.wraps(plain)
    def call(*args: object, **kwargs: object) -> object:
        values = tuple(signature.bind(*args, **kwargs).arguments.values())
        # Validate even mixed and explicit f32 calls before native conversion can lose digits.
        converted = tuple(checked_float(value) for value in values)
        if ratio and not explicit_f32 and all(isinstance(v, (int, Fraction)) for v in values):
            return ratio_call(name, values, count)
        numpy = sys.modules.get("numpy")
        float32 = getattr(numpy, "float32", None)
        if narrow is not None and float32 is not None and all(type(v) is float32 for v in values):
            return narrow(*values)
        return plain(*converted)

    return call


def wrap_all(exports: dict[str, Any]) -> dict[str, Any]:
    """Install only the forms in the generated shared-list metadata."""
    wrapped = dict(exports)
    for name, params, count in TABLE:
        f32, ratio = FORMS[name]
        narrow = exports.get(name + "_f32") if f32 else None
        wrapped[name] = wrap(name, exports[name], narrow, params, int(count), ratio=ratio)
        if narrow is not None:
            wrapped[name + "_f32"] = wrap(
                name, narrow, None, params, int(count), ratio=False, explicit_f32=True
            )
    return wrapped
