# Copyright 2026 Kevin J. Rice
"""One test per scenario of tests/features/stability_python.feature (plain pytest).

Run with PYTHONPATH=python and RICEMATH_STABILITY_LIB set to the C library. The measured type is
a small local linear type; the reference rows come from tests/data/uncertain_reference.tsv.
"""

import ast
import inspect
import math
import sys
import time
import warnings
from importlib import import_module
from itertools import starmap
from pathlib import Path
from typing import Any, Protocol, cast
from unittest import TestCase
from unittest.mock import patch

import pytest

verify = TestCase().assertTrue
ROOT = Path(__file__).resolve().parents[1]
rm: Any = import_module("pyrmathstability")
_measured: Any = import_module("pyrmathstability._measured")
Detail: Any = import_module("pyrmathstability._native").Detail
MEASURED = _measured
TOLERANCE = 1e-9


class Lin:
    """A measured number: nominal plus a linear map from independent unit-deviation sources."""

    def __init__(self, nominal: float, std_dev: float, source: object = None) -> None:
        """Make an independent source, or a number that shares source with another."""
        self.nominal, self.std_dev = nominal, std_dev
        self.terms = {source if source is not None else id(self): std_dev}

    @staticmethod
    def make(nominal: float, terms: dict) -> "Lin":
        """Return a number with the given nominal and source coefficients."""
        out = Lin(nominal, math.sqrt(sum(c * c for c in terms.values())))
        out.terms = terms
        return out

    def __sub__(self, other: object) -> "Lin":
        """Subtract a number or another Lin."""
        o = other if isinstance(other, Lin) else Lin.make(float(cast("Any", other)), {})
        keys = self.terms.keys() | o.terms.keys()
        terms = {k: self.terms.get(k, 0.0) - o.terms.get(k, 0.0) for k in keys}
        return Lin.make(self.nominal - o.nominal, terms)

    def __add__(self, other: object) -> "Lin":
        """Add a number or another Lin."""
        o = other if isinstance(other, Lin) else Lin.make(float(cast("Any", other)), {})
        keys = self.terms.keys() | o.terms.keys()
        terms = {k: self.terms.get(k, 0.0) + o.terms.get(k, 0.0) for k in keys}
        return Lin.make(self.nominal + o.nominal, terms)

    __radd__ = __add__

    def __rmul__(self, scale: float) -> "Lin":
        """Multiply by a plain number."""
        return Lin.make(
            scale * self.nominal, {k: scale * c for k, c in self.terms.items()}
        )

    def covariance(self, other: "Lin") -> float:
        """Return the covariance with another Lin."""
        return sum(c * other.terms.get(k, 0.0) for k, c in self.terms.items())


def reference_rows() -> list[
    tuple[str, list[float], list[float], str, list[float], float]
]:
    """Read the independent reference rows of tests/data/uncertain_reference.tsv."""
    rows = []
    for line in (ROOT / "tests/data/uncertain_reference.tsv").read_text().splitlines():
        if line.startswith(("#", "function")):
            continue
        name, values, devs, link, grad, sigma = line.split("\t")
        rows.append(
            (
                name,
                [float(v) for v in values.split(",")],
                [float(v) for v in devs.split(",")],
                link,
                [float(v) for v in grad.split(",")],
                float(sigma),
            )
        )
    return rows


class Out(Protocol):
    """The attributes the tests read from an output."""

    nominal: float
    std_dev: float


def first(result: object) -> Out:
    """Return the first output of a result."""
    found = (
        getattr(result, "__dataclass_fields__", None)
        and next(iter(vars(result).values()))
    ) or result
    return cast("Out", found)


def test_plain_python_compatibility() -> None:
    """Plain calls keep signature, return type, bits and error text; no uncertainty import."""
    for name in (
        "euler_load",
        "euler_load_f32",
        "plate_k_compression",
        "stability_functions",
    ):
        wrapper = getattr(rm, name)
        verify(
            inspect.signature(wrapper) == inspect.signature(wrapper.__wrapped__), name
        )
    verify(type(rm.euler_load(200000.0, 8.0, 4.0)) is float)
    verify(type(rm.plate_k_compression(1.8)) is rm.PlateResult)
    verify(
        rm.euler_load(200000.0, 8.0, 4.0)
        == rm.euler_load.__wrapped__(200000.0, 8.0, 4.0)
    )
    verify("pyrmathuncertain" not in sys.modules)
    with pytest.raises(TypeError) as plain:
        rm.euler_load.__wrapped__("x", 1.0, 1.0)
    with pytest.raises(TypeError) as wrapped:
        rm.euler_load("x", 1.0, 1.0)
    verify(str(plain.value) == str(wrapped.value))
    with pytest.raises(rm.InvalidInputError):
        rm.euler_load(-1.0, 1.0, 1.0)


def test_python_measured_arguments() -> None:
    """Measured inputs in each position match the plain bits and the reference deviation."""
    rows = [r for r in reference_rows() if r[3] == "identity"]
    verify(len(rows) >= 30)
    for name, values, devs, _, _, sigma in rows:
        plain = getattr(rm, name)(*values)
        for position in range(len(values)):
            # One measured input in this position, the rest plain.
            args: list[Any] = values.copy()
            args[position] = Lin(values[position], devs[position])
            out = first(getattr(rm, name)(*args))
            nominal = first(plain)
            verify(
                out.nominal == nominal, f"{name} {position}: {out.nominal} != {nominal}"
            )
        every = list(starmap(Lin, zip(values, devs, strict=True)))
        out = first(getattr(rm, name)(*every))
        verify(out.nominal == first(plain), name)
        verify(abs(out.std_dev - sigma) <= TOLERANCE * max(abs(sigma), 1e-300), name)
    # An exact input (std_dev 0) and a temperature difference, both with the plain bits.
    exact = rm.euler_load(Lin(200000.0, 0.0), 8.0, 4.0)
    verify(exact.std_dev == 0.0 and exact.nominal == rm.euler_load(200000.0, 8.0, 4.0))
    t1, t2 = Lin(20.0, 0.5), Lin(25.0, 0.5)
    delta = t2 - t1
    verify(abs(delta.std_dev - math.sqrt(0.5)) < TOLERANCE)
    out = rm.euler_load(
        200000.0, 8.0, 4.0 + 0 * delta.nominal + delta.nominal * 0 + delta
    )
    verify(out.nominal == rm.euler_load(200000.0, 8.0, 4.0 + 5.0))
    f32 = rm.euler_load_f32(Lin(200000.0, 20.0), 8.0, 4.0)
    verify(f32.nominal == rm.euler_load_f32(200000.0, 8.0, 4.0))
    keyword = rm.euler_load(e=200000.0, i=Lin(8.0, 0.0008), l_eff=4.0)
    verify(keyword.nominal == rm.euler_load(200000.0, 8.0, 4.0))


def test_python_correlation_survives_calls() -> None:
    """Linked rows give a unit correlation; a shared input cancels in a difference."""
    for name, values, devs, link, _, sigma in reference_rows():
        if link != "linked":
            continue
        shared = object()
        args = [Lin(v, d, shared) for v, d in zip(values, devs, strict=True)]
        out = first(getattr(rm, name)(*args))
        verify(abs(out.std_dev - sigma) <= TOLERANCE * max(abs(sigma), 1e-6), name)
        matrix = MEASURED.correlation(args, args, devs)
        verify(all(abs(m - 1.0) < TOLERANCE for m in matrix), name)
    x = Lin(200000.0, 20.0)
    a, b = rm.euler_load(x, 8.0, 4.0), rm.euler_load(x, 8.0, 4.0)
    same = a - b
    verify(same.nominal == same.std_dev == 0.0)
    c = rm.euler_load(x, 9.0, 4.0)
    combined = a - c
    expected = abs(math.pi**2 * (8.0 - 9.0) / 16.0) * 20.0
    verify(abs(combined.std_dev - expected) <= TOLERANCE * expected)


def test_python_input_and_propagation_errors() -> None:
    """Bad deviations and nominals raise the binding error; a list of measured raises TypeError."""
    with pytest.raises(rm.StabilityError) as bad:
        rm.euler_load(Lin(200000.0, -1.0), 8.0, 4.0)
    verify("std_dev" in str(bad.value) or bad.value.name in {"std_dev", "e"})
    with pytest.raises(rm.StabilityError):
        rm.euler_load(Lin(float("nan"), 1.0), 8.0, 4.0)
    with pytest.raises(rm.StabilityError):
        rm.euler_load(Lin(-5.0, 1.0), 8.0, 4.0)
    with pytest.raises(rm.StabilityError):
        rm.euler_load(Lin(200000.0, float("inf")), 8.0, 4.0)

    class Text:
        nominal, std_dev = "1", "2"

    with pytest.raises(TypeError, match="nominal and std_dev must be real"):
        rm.euler_load(Text(), 8.0, 4.0)
    with pytest.raises(TypeError):
        rm.euler_load([Lin(1.0, 0.1), Lin(2.0, 0.1)], 8.0, 4.0)
    with pytest.raises(TypeError):
        rm.euler_load(200000.0, 8.0)
    with pytest.raises(TypeError):
        rm.euler_load(1.0, 8.0, 4.0, Lin(1.0, 0.1))


def test_python_near_limit_warning() -> None:
    """A slenderness at the Johnson transition warns with NearLimitWarning naming the input."""
    verify(issubclass(rm.NearLimitWarning, UserWarning))
    transition = math.pi * math.sqrt(2 * 200000.0 / 250.0)
    with pytest.warns(rm.NearLimitWarning, match="slenderness"):
        out = rm.johnson_stress(
            250.0, 200000.0, Lin(transition * 1.0001, 0.01 * transition)
        )
    plain = rm.johnson_stress(250.0, 200000.0, transition * 1.0001)
    verify(out.nominal == plain)
    with warnings.catch_warnings():
        warnings.simplefilter("error")
        rm.johnson_stress(250.0, 200000.0, Lin(50.0, 0.5))


def test_python_unavailable_outputs() -> None:
    """A mode jump leaves the load uncertain and the mode None with a reason."""
    corner = 4 * math.pi**4 * 200.0 * 3.0 / 16.0
    out = rm.euler_load_foundation(200.0, 3.0, 2.0, Lin(corner, 1.0))
    verify(out.mode is None and "mode" in out.unavailable and out.unavailable["mode"])
    verify(isinstance(out.load, Lin) and "unavailable" in repr(out))
    plate = rm.plate_k_compression(Lin(math.sqrt(2.0) + 0.01, 0.02))
    verify(plate.m is None and isinstance(plate.k, Lin) and "m" in plate.unavailable)
    # No remaining output: the C library reports status 7, and an all-None result does the same.
    notes = [2]
    fake = patch.object(
        _measured, "propagate", return_value=([math.nan], [math.nan], notes)
    )
    with fake, pytest.raises(rm.StabilityError):
        rm.euler_load(Lin(200000.0, 20.0), 8.0, 4.0)
    verify(Detail().code == 0)


def test_python_signatures_and_examples() -> None:
    """The stub lists the plain signature first; both pages show both calls side by side."""
    stub = (ROOT / "python/pyrmathstability/__init__.pyi").read_text()
    declarations = ast.parse(stub).body
    for name in ("euler_load", "plate_k_compression", "euler_load_f32"):
        # Parse complete overloads so line wrapping cannot hide parameter annotations.
        found = [
            ast.unparse(node)
            for node in declarations
            if isinstance(node, ast.FunctionDef) and node.name == name
        ]
        verify(len(found) == 2, name)
        verify("Measured" not in found[0], name)
        verify("Measured" in found[1], name)
    for page in ("python/README.md", "docs/python.md"):
        text = (ROOT / page).read_text()
        index = text.index("## Measured inputs")
        verify(index > text.index("## Install"), page)
        verify("Plain calls do not change" in text[index:], page)
        verify(
            "euler_load(Lin(" in text[index:] or "euler_load(Measured(" in text[index:],
            page,
        )


def test_python_regression_gate() -> None:
    """The measured path stays within one second for a full reference replay."""
    start = time.perf_counter()
    test_python_measured_arguments()
    verify(time.perf_counter() - start < 1.0)
