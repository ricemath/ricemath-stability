#!/usr/bin/env python3
# Copyright 2026 Kevin J. Rice
"""Given real argument types, select the listed number form without silent integer loss."""

import ast
import csv
import dataclasses
import importlib
import operator
import os
import shutil
import struct
import subprocess
import sys
from fractions import Fraction
from pathlib import Path
from types import SimpleNamespace
from typing import TYPE_CHECKING, cast
from unittest import TestCase
from unittest.mock import patch

import pyrmathstability as rm
import pytest
from pyrmathstability import _forms, _number_forms
from pyrmathstability._functions import FUNCTIONS
from pyrmathstability._table import TABLE

if TYPE_CHECKING:
    from collections.abc import Callable


@pytest.mark.parametrize("value", [2**53 + 1, Fraction(2**53 + 1)])
def test_rounded_integer_loss(value: int | Fraction) -> None:
    """Given an unrepresentable integer, when rounded, then report an error."""
    with pytest.raises((ValueError, OverflowError)):
        rm.euler_stress(value, 100)


@pytest.mark.parametrize("value", [True, False])
def test_bool_refused(value: int) -> None:
    """Given a bool, when bound to a real input, then refuse the call."""
    with pytest.raises(TypeError):
        rm.euler_stress(200_000.0, value)


# Test inputs come from the shared examples, never from hand-written fixture values.

verify = TestCase().assertTrue

ROOT = Path(__file__).resolve().parents[2]
with (ROOT / "docs/number-forms.tsv").open(encoding="utf-8") as source:
    ROWS = list(csv.DictReader(source, delimiter="\t"))
BOUND = {name for name, _, _ in TABLE}
SCALARS = [row for row in ROWS if row["function"] in BOUND]
OPS = {
    ast.Add: operator.add,
    ast.Sub: operator.sub,
    ast.Mult: operator.mul,
    ast.Div: operator.truediv,
}


def example(text: str) -> list[Fraction]:
    """Parse only the numeric arithmetic in the shared Rust argument examples."""
    clean = text.replace("_f64", "").replace("_f32", "")

    def value(node: ast.expr) -> Fraction:
        if isinstance(node, ast.Constant):
            segment = ast.get_source_segment(clean, node)
            if segment is None:
                message = f"missing numeric source: {text}"
                raise ValueError(message)
            return Fraction(segment.replace("_", ""))
        if isinstance(node, ast.UnaryOp) and isinstance(node.op, ast.USub):
            return -value(node.operand)
        if isinstance(node, ast.BinOp) and type(node.op) in OPS:
            return OPS[type(node.op)](value(node.left), value(node.right))
        message = f"not a numeric example: {text}"
        raise ValueError(message)

    tree = ast.parse("(" + clean + ",)", mode="eval")
    # The segment offsets above must refer to the same text parsed by ast.
    clean = "(" + clean + ",)"
    if not isinstance(tree.body, ast.Tuple):
        message = f"not an argument tuple: {text}"
        raise TypeError(message)
    return [value(node) for node in tree.body.elts]


def bits(result: object) -> tuple[bytes, ...]:
    """Compare scalar and named-field results including signed zero."""
    values = (
        dataclasses.astuple(result)
        if dataclasses.is_dataclass(result) and not isinstance(result, type)
        else (result,)
    )
    return tuple(struct.pack(">d", value) for value in values)


def test_coverage() -> None:
    """Given every shared row, expose its forms or document why the binding omits it."""
    verify(set(_number_forms.FORMS) == BOUND)
    page = (ROOT / "python/README.md").read_text(encoding="utf-8")
    for row in ROWS:
        name = row["function"]
        if name not in BOUND:
            verify(f"`{name}`" in page)
            continue
        verify(callable(getattr(rm, name)))
        verify(_number_forms.FORMS[name] == (row["f32"] != "-", row["ratio"] != "-"))
        verify(callable(getattr(rm, name + "_f32")) == (row["f32"] != "-"))


@pytest.mark.parametrize("row", SCALARS, ids=operator.itemgetter("function"))
def test_every_form_example(row: dict[str, str]) -> None:
    """Given each listed example, all supported types agree with their plain native form."""
    name = row["function"]
    function = getattr(rm, name)
    fractions = example(row["example"])
    plain = [float(value) for value in fractions]
    expected = bits(FUNCTIONS[name](*plain))
    verify(bits(function(*plain)) == expected)
    verify(bits(function(*fractions)) == expected)
    # Clearing denominators supplies whole-number inputs while preserving the example's domain.
    integers = [int(value) for value in fractions]
    if all(value.denominator == 1 for value in fractions):
        verify(bits(function(*integers)) == expected)
    else:
        position = next((i for i, value in enumerate(fractions) if value.denominator == 1), None)
        if position is not None:
            mixed: list[Fraction | int] = [*fractions]
            mixed[position] = int(mixed[position])
            verify(bits(function(*mixed)) == expected)
    numpy = importlib.import_module("numpy")
    narrow = [numpy.float32(value) for value in plain]
    verify(bits(function(*narrow)) == bits(FUNCTIONS[name + "_f32"](*narrow)))
    verify(bits(getattr(rm, name + "_f32")(*plain)) == bits(FUNCTIONS[name + "_f32"](*plain)))


@pytest.mark.parametrize("name", sorted(BOUND))
def test_every_rounded_form_rejects_loss(name: str) -> None:
    """Given each rounded binding, an integer above exact binary64 precision is refused."""
    row = next(row for row in SCALARS if row["function"] == name)
    values: list[Fraction | int] = [*example(row["example"])]
    values[0] = 2**53 + 1
    for args in (values, [values[0], *(float(value) for value in values[1:])]):
        with pytest.raises((ValueError, OverflowError)):
            getattr(rm, name)(*args)


def test_mixed_float_and_fraction() -> None:
    """Given a float beside exact inputs, call the plain form with checked conversions."""
    verify(rm.euler_stress(200_000.0, Fraction(100)) == rm.euler_stress(200_000.0, 100.0))
    with patch.object(_forms, "ratio_call", wraps=_forms.ratio_call) as ratio:
        rm.euler_stress(200_000, Fraction(100))
        ratio.assert_called_once()
    with patch.object(_forms, "ratio_call", side_effect=AssertionError("wrong route")):
        rm.euler_stress(200_000.0, Fraction(100))


def test_denominator_zero() -> None:
    """Given a zero denominator, Fraction refuses it before a native call can occur."""
    with pytest.raises(ZeroDivisionError):
        rm.euler_stress(200_000, Fraction(1, 0))


def test_f32_overflow() -> None:
    """Given an input above binary32 range, the explicit f32 form reports an error."""
    with pytest.raises(rm.StabilityError):
        rm.euler_stress_f32(1e40, 100.0)


def test_no_numpy_import() -> None:
    """Given no loaded numpy, importing dispatch and calling floats does not import it."""
    with patch.dict(sys.modules):
        sys.modules.pop("numpy", None)
        importlib.reload(_number_forms)
        verify(rm.euler_stress(200_000.0, 100.0) > 0)
        verify("numpy" not in sys.modules)


def test_ratio_abi_bounds() -> None:
    """Given a Fraction outside the C transport range, fail before integer truncation."""
    for value in (Fraction(1, 2**64), Fraction(2**64)):
        with pytest.raises((ValueError, OverflowError)):
            rm.euler_stress(value, 100)


def test_keyword_binding() -> None:
    """Given reordered keyword arguments, the original signature and order still apply."""
    verify(rm.euler_stress(slenderness=Fraction(100), e=200_000) == rm.euler_stress(200_000, 100))
    with pytest.raises(TypeError):
        cast("Callable[..., object]", rm.euler_stress)(200_000, e=200_000, slenderness=100)


def test_pyo3_forms() -> None:
    """Given the optional extension, generated forms agree with each native precision."""
    if not os.environ.get("RICEMATH_STABILITY_PYO3"):
        pytest.skip("the pyo3 build is not configured")
    module = importlib.import_module("test_bdd_pyo3_errors").load_pyo3()
    exports = {name: getattr(module, name) for name in module.__all__}
    wrapped = _number_forms.wrap_all(exports)
    numpy = importlib.import_module("numpy")
    for row in SCALARS:
        name = row["function"]
        ratios = example(row["example"])
        plain = [float(value) for value in ratios]
        narrow = [numpy.float32(value) for value in plain]
        verify(bits(wrapped[name](*ratios)) == bits(exports[name](*plain)))
        verify(bits(wrapped[name](*plain)) == bits(exports[name](*plain)))
        verify(bits(wrapped[name](*narrow)) == bits(exports[name + "_f32"](*narrow)))


def test_standalone_pyo3_ratio(tmp_path: Path) -> None:
    """Given only the extension, a ratio call uses its embedded C exports."""
    extension = os.environ.get("RICEMATH_STABILITY_PYO3")
    if not extension:
        pytest.skip("the pyo3 build is not configured")
    package = tmp_path / "pyrmathstability"
    shutil.copytree(ROOT / "python/pyrmathstability", package)
    shutil.copyfile(extension, package / "_native_pyo3.abi3.so")
    env = os.environ | {"PYTHONPATH": str(tmp_path)}
    env.pop("RICEMATH_STABILITY_LIB", None)
    result = subprocess.run(
        [
            sys.executable,
            "-c",
            (
                "from fractions import Fraction; import pyrmathstability as p; "
                "print(p.BACKEND, p.amplification_uniform_load(Fraction(0)))"
            ),
        ],
        cwd=tmp_path,
        env=env,
        capture_output=True,
        text=True,
        check=True,
        timeout=10,
    )
    verify(result.stdout.strip() == "pyo3 1.0")


def test_bool_with_measured_input() -> None:
    """Given a bool beside a measured argument, reject it before uncertainty dispatch."""
    measured = SimpleNamespace(nominal=200_000.0, std_dev=1.0)
    with pytest.raises(TypeError):
        rm.euler_stress(cast("rm.Measured", measured), slenderness=True)
