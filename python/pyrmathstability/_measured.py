# Copyright 2026 Kevin J. Rice
"""Measured arguments for the plain functions, tried only after ordinary dispatch fails.

A measured object has real nominal and std_dev attributes. The result of each output is
value + sum of g[i] * (x[i] - x[i].nominal), computed with the caller's arithmetic, where g is the
gradient from the C propagate function. An object that has a callable covariance(other) gives the
correlation matrix passed to C.
"""

import ctypes as ct
import functools
import warnings
from collections.abc import Callable, Sequence
from dataclasses import field, fields, make_dataclass
from importlib import import_module
from itertools import starmap
from numbers import Real
from typing import Any, cast

from ._errors import check
from ._table import TABLE
from ._types import FoundationResult, PlateResult, StabilityFunctions

NOTE_NEAR_LIMIT, NOTE_UNAVAILABLE, JUMP = 1, 2, 7


def _bind(function: object, restype: object, argtypes: Sequence[object]) -> None:
    """Set the ctypes signature of a C function."""
    for key, value in (("restype", restype), ("argtypes", argtypes)):
        setattr(function, key, value)


def note_text(note: int) -> str:
    """Return the static C text of a note."""
    lib = import_module("pyrmathstability._native").LIB
    _bind(lib.rm_stability_note_text, ct.c_char_p, [ct.c_int32])
    return lib.rm_stability_note_text(note).decode()


class NearLimitWarning(UserWarning):
    """An input is near a limit or a corner, so the propagated gradient is one-sided."""


def _uncertain(base: type) -> type:
    """Return the result class of a measured call: the plain fields and an unavailable mapping."""
    return make_dataclass(
        "Uncertain" + base.__name__,
        [("unavailable", dict, field(default_factory=dict))],
        bases=(base,),
        frozen=True,
    )


UncertainFoundationResult = _uncertain(FoundationResult)
UncertainPlateResult = _uncertain(PlateResult)
UncertainStabilityFunctions = _uncertain(StabilityFunctions)
EXPORTS = {
    cls.__name__: cls
    for cls in (
        NearLimitWarning,
        UncertainFoundationResult,
        UncertainPlateResult,
        UncertainStabilityFunctions,
    )
}
RESULTS = {
    FoundationResult: UncertainFoundationResult,
    PlateResult: UncertainPlateResult,
    StabilityFunctions: UncertainStabilityFunctions,
}


def classify(name: str, value: object) -> tuple[Any, float, float] | None:
    """Return (object, nominal, std_dev) for a measured input, None for a plain number."""
    if isinstance(value, Real):
        return None
    nominal, deviation = (
        getattr(value, "nominal", None),
        getattr(value, "std_dev", None),
    )
    if nominal is None or deviation is None:
        return None
    if not isinstance(nominal, Real) or not isinstance(deviation, Real):
        message = f"{name}: nominal and std_dev must be real numbers"
        raise TypeError(message)
    return value, float(nominal), float(deviation)


def correlation(
    inputs: list[Any],
    measured: list[Any],
    deviations: list[float],
) -> list[float] | None:
    """Build the row-major correlation matrix from covariance functions, or None (identity)."""
    count = len(inputs)
    if not any(callable(getattr(m, "covariance", None)) for m in measured if m is not None):
        return None
    matrix = [0.0] * (count * count)
    for i in range(count):
        matrix[i * count + i] = 1.0
        for j in range(i):
            cov = 0.0
            for a, b in ((i, j), (j, i)):
                method = getattr(measured[a], "covariance", None)
                if measured[a] is not None and measured[b] is not None and callable(method):
                    cov = float(cast("Any", method(inputs[b])))
                    break
            scale = deviations[i] * deviations[j]
            value = cov / scale if scale > 0.0 else 0.0
            matrix[i * count + j] = matrix[j * count + i] = value
    return matrix


def propagate(
    name: str,
    count: int,
    inputs: list[Any],
    marks: list[tuple[Any, float, float] | None],
) -> tuple[list[float], list[float], list[int]]:
    """Call the C _propagate function; return values, gradient rows and notes per output."""
    native_module = import_module(
        "pyrmathstability._native",
    )  # the C library loads here only
    lib, detail_type = native_module.LIB, native_module.Detail

    scalar = ct.c_float if name.endswith("_f32") else ct.c_double
    symbol = "rm_stability_" + name.removesuffix("_f32") + "_propagate"
    native = getattr(lib, symbol + "_f32" * name.endswith("_f32"))
    size = len(inputs)
    values = [m[1] if m else float(x) for m, x in zip(marks, inputs, strict=True)]
    deviations = [m[2] if m else 0.0 for m in marks]
    matrix = correlation(inputs, [m[0] if m else None for m in marks], deviations)
    pointer = ct.POINTER(scalar)
    _bind(
        native,
        ct.c_int32,
        [pointer] * 5 + [ct.POINTER(ct.c_int32), pointer, ct.POINTER(detail_type)],
    )
    array = scalar * size
    flat = None if matrix is None else (scalar * len(matrix))(*matrix)
    outputs = (scalar * count)(), (scalar * count)(), (ct.c_int32 * count)()
    gradient, detail = (scalar * (count * size))(), detail_type()
    code = native(
        array(*values),
        array(*deviations),
        flat,
        *outputs,
        gradient,
        ct.byref(detail),
    )
    check(code, detail)
    return list(outputs[0]), list(gradient), list(outputs[2])


def measured_call(
    spec: tuple[str, Sequence[str], int, type],
    arguments: tuple[tuple[Any, ...], dict[str, Any]],
    error: TypeError,
) -> object:
    """Evaluate a call whose plain dispatch raised error; re-raise error if nothing is measured."""
    name, names, count, result_type = spec
    args, kwargs = arguments
    bound = dict(zip(names, args, strict=False))
    if len(args) > len(names) or set(bound) & set(kwargs) or set(kwargs) - set(names):
        raise error
    bound.update(kwargs)
    if set(bound) != set(names):
        raise error
    inputs = [bound[n] for n in names]
    marks = list(starmap(classify, zip(names, inputs, strict=True)))
    if not any(marks):
        raise error
    size = len(names)
    values, gradient, notes = propagate(name, count, inputs, marks)
    for note in dict.fromkeys(n for n in notes if n & 255 == NOTE_NEAR_LIMIT):
        where = f" at input {names[(note >> 8) - 1]}" if note >> 8 else ""
        warnings.warn(
            f"{name}: near a limit or corner{where}",
            NearLimitWarning,
            stacklevel=3,
        )
    results, unavailable = [], {}
    labels = [f.name for f in fields(result_type)] if count > 1 else [name]
    for k in range(count):
        if notes[k] & 255 == NOTE_UNAVAILABLE:
            results.append(None)
            unavailable[labels[k]] = note_text(notes[k])
            continue
        terms = [
            gradient[k * size + i] * (x - m[0].nominal)
            for i, (x, m) in enumerate(zip(inputs, marks, strict=True))
            if m is not None
        ]
        total = terms[0]
        for term in terms[1:]:
            total = total + term
        results.append(values[k] + total)
    if all(r is None for r in results):
        check(JUMP, import_module("pyrmathstability._native").Detail())
    if count == 1:
        return results[0]
    return RESULTS[result_type](*results, unavailable)


def wrap(
    name: str,
    plain: Callable[..., object],
    names: Sequence[str],
    count: int,
    result_type: type,
) -> Callable[..., object]:
    """Return plain with the measured path after a TypeError; the plain path is the first try."""

    @functools.wraps(plain)
    def call(*args: object, **kwargs: object) -> object:
        try:
            return plain(*args, **kwargs)
        except TypeError as error:
            return measured_call(
                (name, names, count, result_type),
                (args, kwargs),
                error,
            )

    return call


def wrap_all(exports: dict[str, Any]) -> dict[str, Any]:
    """Wrap every function of the C table that is present in exports."""
    wrapped = exports.copy()
    for name, params, count in TABLE:
        result_type = FoundationResult if "foundation" in name else StabilityFunctions
        if name.startswith("plate_"):
            result_type = PlateResult
        for full in (name, name + "_f32"):
            if full in exports:
                wrapped[full] = wrap(
                    full,
                    exports[full],
                    params.split(),
                    int(count),
                    result_type,
                )
    return wrapped | EXPORTS
