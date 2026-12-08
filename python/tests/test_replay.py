#!/usr/bin/env python3
# Copyright 2026 Kevin J. Rice
"""Replay every native fixture call through Python with identical bits and errors."""

import dataclasses
import os
import re
import struct
from collections.abc import Callable
from importlib import import_module
from pathlib import Path
from types import ModuleType
from unittest import TestCase
from unittest.mock import patch

import pyrmathstability as rm
import pytest

verify = TestCase().assertTrue
COLUMN_COUNT = 8
BAD_CALL = 100
MAX_DIFFERENCES = 10

Table = dict[str, tuple[Callable[..., object], Callable[..., object], tuple[int, ...]]]

# In native FUNCTION_NAMES order: f64 callable, f32 twin, integer argument positions.
# All current native signatures take floats, including modes n1 and n2.
FUNCTIONS: Table = {
    "euler_load": (rm.euler_load, rm.euler_load_f32, ()),
    "stepped_column_factor": (rm.stepped_column_factor, rm.stepped_column_factor_f32, ()),
    "euler_load_foundation": (rm.euler_load_foundation, rm.euler_load_foundation_f32, ()),
    "euler_stress": (rm.euler_stress, rm.euler_stress_f32, ()),
    "euler_slenderness": (rm.euler_slenderness, rm.euler_slenderness_f32, ()),
    "secant_max_stress": (rm.secant_max_stress, rm.secant_max_stress_f32, ()),
    "secant_yield_stress": (rm.secant_yield_stress, rm.secant_yield_stress_f32, ()),
    "secant_max_stress_unequal": (
        rm.secant_max_stress_unequal,
        rm.secant_max_stress_unequal_f32,
        (),
    ),
    "secant_yield_stress_unequal": (
        rm.secant_yield_stress_unequal,
        rm.secant_yield_stress_unequal_f32,
        (),
    ),
    "k_braced": (rm.k_braced, rm.k_braced_f32, ()),
    "k_sway": (rm.k_sway, rm.k_sway_f32, ()),
    "g_for_k_braced": (rm.g_for_k_braced, rm.g_for_k_braced_f32, ()),
    "g_for_k_sway": (rm.g_for_k_sway, rm.g_for_k_sway_f32, ()),
    "stability_functions": (rm.stability_functions, rm.stability_functions_f32, ()),
    "amplification_uniform_load": (
        rm.amplification_uniform_load,
        rm.amplification_uniform_load_f32,
        (),
    ),
    "amplification_point_load": (rm.amplification_point_load, rm.amplification_point_load_f32, ()),
    "amplification_end_moments": (
        rm.amplification_end_moments,
        rm.amplification_end_moments_f32,
        (),
    ),
    "amplification_fixed_uniform_end": (
        rm.amplification_fixed_uniform_end,
        rm.amplification_fixed_uniform_end_f32,
        (),
    ),
    "amplification_fixed_uniform_mid": (
        rm.amplification_fixed_uniform_mid,
        rm.amplification_fixed_uniform_mid_f32,
        (),
    ),
    "amplification_fixed_point_load": (
        rm.amplification_fixed_point_load,
        rm.amplification_fixed_point_load_f32,
        (),
    ),
    "deflection_amplification_uniform_load": (
        rm.deflection_amplification_uniform_load,
        rm.deflection_amplification_uniform_load_f32,
        (),
    ),
    "deflection_amplification_point_load": (
        rm.deflection_amplification_point_load,
        rm.deflection_amplification_point_load_f32,
        (),
    ),
    "deflection_amplification_fixed_uniform_load": (
        rm.deflection_amplification_fixed_uniform_load,
        rm.deflection_amplification_fixed_uniform_load_f32,
        (),
    ),
    "deflection_amplification_fixed_point_load": (
        rm.deflection_amplification_fixed_point_load,
        rm.deflection_amplification_fixed_point_load_f32,
        (),
    ),
    "johnson_transition": (rm.johnson_transition, rm.johnson_transition_f32, ()),
    "johnson_stress": (rm.johnson_stress, rm.johnson_stress_f32, ()),
    "rankine_stress": (rm.rankine_stress, rm.rankine_stress_f32, ()),
    "tangent_modulus": (rm.tangent_modulus, rm.tangent_modulus_f32, ()),
    "tangent_modulus_stress": (rm.tangent_modulus_stress, rm.tangent_modulus_stress_f32, ()),
    "ltb_moment": (rm.ltb_moment, rm.ltb_moment_f32, ()),
    "ltb_length": (rm.ltb_length, rm.ltb_length_f32, ()),
    "ltb_moment_monosymmetric": (rm.ltb_moment_monosymmetric, rm.ltb_moment_monosymmetric_f32, ()),
    "plate_k_compression": (rm.plate_k_compression, rm.plate_k_compression_f32, ()),
    "plate_k_biaxial": (rm.plate_k_biaxial, rm.plate_k_biaxial_f32, ()),
    "plate_critical_stress": (rm.plate_critical_stress, rm.plate_critical_stress_f32, ()),
    "plate_k_compression_clamped": (
        rm.plate_k_compression_clamped,
        rm.plate_k_compression_clamped_f32,
        (),
    ),
    "plate_k_compression_free_edge": (
        rm.plate_k_compression_free_edge,
        rm.plate_k_compression_free_edge_f32,
        (),
    ),
    "torsional_load": (rm.torsional_load, rm.torsional_load_f32, ()),
    "flexural_torsional_symmetric": (
        rm.flexural_torsional_symmetric,
        rm.flexural_torsional_symmetric_f32,
        (),
    ),
    "flexural_torsional_load": (rm.flexural_torsional_load, rm.flexural_torsional_load_f32, ()),
}


@dataclasses.dataclass(frozen=True)
class Case:
    """One decoded native call, including its expected transport and error field."""

    precision: str
    name: str
    label: str
    args: tuple[float, ...]
    results: str
    status: int
    field: str


def decode_values(text: str) -> tuple[float, ...]:
    """Decode f64 transport bits without rounding f32 arguments prematurely."""
    if text == "-":
        return ()
    words = text.split(",")
    verify(all(re.fullmatch(r"[0-9a-f]{16}", word) for word in words), text)
    return tuple(struct.unpack(">d", bytes.fromhex(word))[0] for word in words)


def encode_values(values: tuple[float, ...]) -> str:
    """Encode results as f64 bits, also preserving the sign of zero."""
    return ",".join(struct.pack(">d", value).hex() for value in values) or "-"


def decode_line(line: str) -> Case:
    """Decode an R line using the native function ID order and validate its shape."""
    columns = line.split("\t")
    verify(len(columns) == COLUMN_COUNT, f"expected eight R columns: {line}")
    tag, precision, identifier, label, arguments, results, status, field = columns
    verify(tag == "R", f"expected R tag: {line}")
    verify(precision in {"f32", "f64"}, f"unknown precision: {precision}")
    verify(re.fullmatch(r"[0-9]+", identifier), f"invalid function ID: {identifier}")
    names = tuple(FUNCTIONS)
    index = int(identifier)
    verify(index < len(names), f"no table entry for native function ID {index}")
    verify(re.fullmatch(r"[0-9]+", status), f"invalid status: {status}")
    verify(int(status) != BAD_CALL, f"unexpected native bad call: {line}")
    decode_values(results)
    return Case(
        precision,
        names[index],
        label,
        decode_values(arguments),
        results,
        int(status),
        field,
    )


def load_rows() -> tuple[list[Case], int]:
    """Read the configured native reference file, requiring exactly one final END."""
    filename = os.environ.get("RICEMATH_STABILITY_RESULTS")
    verify(filename, "RICEMATH_STABILITY_RESULTS must name the native fixture_results.tsv")
    rows = []
    end = None
    for line in Path(filename).read_text(encoding="utf-8").splitlines():
        verify(end is None, "data after END")
        if line.startswith("END "):
            verify(re.fullmatch(r"END [0-9]+", line), f"invalid END: {line}")
            end = int(line[4:])
        else:
            rows.append(decode_line(line))
    verify(end is not None, "missing END count")
    return rows, end


def compare_case(case: Case, table: Table = FUNCTIONS) -> str | None:
    """Call one decoded row; return a diagnostic only if bits or error detail differ."""
    wide, narrow, integer_positions = table[case.name]
    function = narrow if case.precision == "f32" else wide
    args = tuple(
        int(value) if position in integer_positions else value
        for position, value in enumerate(case.args)
    )
    actual_results, actual_status, actual_field = "-", 0, "-"
    try:
        result = function(*args)
        values = (result,) if isinstance(result, float) else dataclasses.astuple(result)
        # f32 C outputs become exact Python f64 values, matching the native emitter.
        actual_results = encode_values(values)
    except rm.StabilityError as error:
        actual_status = error.status
        actual_field = error.name or "-"
    expected = (case.results, case.status, case.field)
    actual = (actual_results, actual_status, actual_field)
    if actual == expected:
        return None
    return f"{case.precision} {case.name} {case.label}: expected {expected}, got {actual}"


def replay(table: Table) -> None:
    """Replay every native row through the table with equal bits, status and detail field."""
    rows, _ = load_rows()
    count = 0
    first_ten = []
    for case in rows:
        difference = compare_case(case, table)
        if difference is not None:
            count += 1
            if len(first_ten) < MAX_DIFFERENCES:
                first_ten.append(difference)
    verify(count == 0, f"{count} fixture differences:\n" + "\n".join(first_ten))


def pyo3_module() -> ModuleType:
    """Return the pyo3 module: the one in use, else the build that RICEMATH_STABILITY_PYO3 names."""
    if rm.BACKEND == "pyo3":
        return import_module("pyrmathstability._native_pyo3")
    if not os.environ.get("RICEMATH_STABILITY_PYO3"):
        pytest.skip("no pyo3 module: not installed and RICEMATH_STABILITY_PYO3 is not set")
    return import_module("test_bdd_pyo3_errors").load_pyo3()


def test_fixture_rows_replay() -> None:
    """Given native rows, replay every call through the package with equal bits and errors."""
    replay(FUNCTIONS)


def test_fixture_rows_replay_through_pyo3() -> None:
    """Given native rows, replay every f64 and f32 call through the pyo3 module with equal bits."""
    module = pyo3_module()
    table: Table = {
        name: (getattr(module, name), getattr(module, name + "_f32"), positions)
        for name, (_, _, positions) in FUNCTIONS.items()
    }
    verify(all(callable(wide) and callable(narrow) for wide, narrow, _ in table.values()))
    replay(table)


def test_every_function_covered() -> None:
    """Given the file, every function has both precisions and R count equals END."""
    rows, end = load_rows()
    verify(len(rows) == end, f"R count {len(rows)} differs from END {end}")
    expected = {(precision, name) for precision in ("f64", "f32") for name in FUNCTIONS}
    seen = {(case.precision, case.name) for case in rows}
    verify(
        seen == expected,
        f"function coverage: missing {expected - seen}, extra {seen - expected}",
    )


def test_missing_results_environment() -> None:
    """Given no results variable, loading fails with a message naming that variable."""
    with patch.dict(os.environ):
        os.environ.pop("RICEMATH_STABILITY_RESULTS", None)
        try:
            load_rows()
        except AssertionError as error:
            verify("RICEMATH_STABILITY_RESULTS" in str(error))
        else:
            TestCase().fail("loading without RICEMATH_STABILITY_RESULTS succeeded")
