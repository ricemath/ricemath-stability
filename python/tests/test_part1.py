#!/usr/bin/env python3
# Copyright 2026 Kevin J. Rice
"""Given the C library, verify Python results, errors, loading and declarations."""

import ast
import dataclasses
import inspect
import os
import re
import struct
import subprocess
import sys
from pathlib import Path

import pytest
import ricemath_stability as rm

NAMES = re.findall(
    r"\w+",
    """euler_load stepped_column_factor euler_load_foundation euler_stress euler_slenderness
secant_max_stress secant_yield_stress secant_max_stress_unequal secant_yield_stress_unequal
k_braced k_sway g_for_k_braced g_for_k_sway stability_functions amplification_uniform_load
amplification_point_load amplification_end_moments amplification_fixed_uniform_end
amplification_fixed_uniform_mid amplification_fixed_point_load
deflection_amplification_uniform_load deflection_amplification_point_load
deflection_amplification_fixed_uniform_load deflection_amplification_fixed_point_load""",
)
ROOT = Path(__file__).resolve().parents[2]


def cases(name: str, precision: str) -> list[list[str]]:
    """Read only this row's native Rust results, ignoring later function additions."""
    rows = Path(os.environ["RICEMATH_STABILITY_RESULTS"]).read_text().splitlines()
    return [
        parts
        for row in rows
        if (parts := row.split("\t"))[0] == "R"
        and parts[1] == precision
        and int(parts[2]) == NAMES.index(name)
    ]


def number(bits: str) -> float:
    """Decode the hexadecimal f64 transport used by the native Rust runner."""
    return struct.unpack(">d", bytes.fromhex(bits))[0]


@pytest.mark.parametrize("name", NAMES)
@pytest.mark.parametrize("precision", ["f64", "f32"])
def test_core_bits(name: str, precision: str) -> None:
    """Given valid inputs, return the exact Rust core bits for both precisions."""
    seen = set()
    for row in cases(name, precision):
        if int(row[6]):
            continue
        args = [number(value) for value in row[4].split(",")]
        result = getattr(rm, name + ("_f32" if precision == "f32" else ""))(*args)
        values = dataclasses.astuple(result) if dataclasses.is_dataclass(result) else (result,)
        # Hex bits come from one native Rust core run; f32 is packed at its own width.
        fmt = "<f" if precision == "f32" else "<d"
        verify(
            [struct.pack(fmt, value) for value in values]
            == [struct.pack(fmt, number(value)) for value in row[5].split(",")],
        )
        seen.add(row[4])
    verify(len(seen) > 1)


@pytest.mark.parametrize(
    ("name", "args", "field", "position"),
    [
        ("euler_load", (1, -1, 1), "i", 1),
        ("secant_max_stress", (1, 1, 1, -1), "ecc", 3),
        ("k_braced", (-1, 1), "ga", 0),
        ("amplification_uniform_load", (-1,), "p", 0),
    ],
)
@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_errors(name: str, args: tuple[float, ...], field: str, position: int, suffix: str) -> None:
    """Given invalid input, preserve the C status, field, reason and position."""
    with pytest.raises(rm.InvalidInputError) as caught:
        getattr(rm, name + suffix)(*args)
    error = caught.value
    verify(isinstance(error, ValueError))
    verify(
        (error.status, error.kind, error.kind_name)
        == (
            1 + 256 * (position + 1),
            1,
            "invalid_input",
        ),
    )
    verify(
        (error.name, error.reason, error.position)
        == (
            field,
            "must be finite and greater than 0"
            if field not in {"ecc", "p"}
            else "must be finite and not negative",
            position,
        ),
    )


def test_exports() -> None:
    """Given the package, expose matching stub signatures and the Cargo version."""
    tree = ast.parse((ROOT / "python/ricemath_stability/__init__.pyi").read_text())
    declarations = {
        node.name: node for node in tree.body if isinstance(node, (ast.ClassDef, ast.FunctionDef))
    }
    imports = {
        alias.asname
        for node in tree.body
        if isinstance(node, ast.ImportFrom)
        for alias in node.names
    }
    for name in rm.__all__:
        verify(name in declarations or name in imports)
        if name in declarations:
            verify(
                list(inspect.signature(getattr(rm, name)).parameters)
                == [arg.arg for arg in declarations[name].args.args]
            )
    verify(f'version = "{rm.__version__}"' in (ROOT / "Cargo.toml").read_text())


def test_missing_library(tmp_path: Path) -> None:
    """Given an explicit absent library, import reports both lookup locations."""
    missing = str(tmp_path / "missing.so")
    result = subprocess.run(
        [sys.executable, "-c", "import ricemath_stability"],
        env={**os.environ, "RICEMATH_STABILITY_LIB": missing},
        capture_output=True,
        text=True,
        check=False,
    )
    verify(result.returncode != 0)
    verify("LibraryNotFoundError" in result.stderr)
    verify(missing in result.stderr)
    verify("target/release" in result.stderr)


def verify(condition: object) -> None:
    """Fail the test when an observable condition is false."""
    if not condition:
        pytest.fail("Binding contract failed")
