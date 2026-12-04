#!/usr/bin/env python3
# Copyright 2026 Kevin J. Rice
"""Compare concurrent native calls with serial results and exception identities."""

import dataclasses
from concurrent.futures import ThreadPoolExecutor
from time import perf_counter
from unittest import TestCase

import ricemath_stability as rm
from test_replay import FUNCTIONS, Case, encode_values, load_rows

verify = TestCase().assertTrue
MAX_SECONDS = 20


def outcome(case: Case) -> tuple[object, ...]:
    """Capture complete result bits or the public exception class, status and name."""
    wide, narrow, integer_positions = FUNCTIONS[case.name]
    function = narrow if case.precision == "f32" else wide
    args = tuple(
        int(value) if position in integer_positions else value
        for position, value in enumerate(case.args)
    )
    try:
        result = function(*args)
    except rm.StabilityError as error:
        return type(error), error.status, error.name
    if isinstance(result, float):
        values = (result,)
    elif isinstance(result, (rm.FoundationResult, rm.PlateResult, rm.StabilityFunctions)):
        values = dataclasses.astuple(result)
    else:
        message = f"unexpected result type: {type(result).__name__}"
        raise TypeError(message)
    return (encode_values(values),)


def test_threads_equal_serial_bits() -> None:
    """Given eight threads, when every row runs four times, then serial bits agree."""
    started = perf_counter()
    rows, end = load_rows()
    verify(len(rows) == end and end > 0, "missing native reference calls")
    expected_coverage = {(precision, name) for precision in ("f64", "f32") for name in FUNCTIONS}
    verify({(case.precision, case.name) for case in rows} == expected_coverage)
    serial = [outcome(case) for case in rows]
    verify(any(case.status for case in rows), "thread coverage needs error calls")
    # The C library has no state; each call owns its detail struct, and ctypes
    # releases the Python lock during CDLL calls, so native calls can overlap.
    with ThreadPoolExecutor(max_workers=8) as pool:
        concurrent = list(pool.map(outcome, rows * 4))
    for case, expected, actual in zip(rows * 4, serial * 4, concurrent, strict=True):
        verify(actual == expected, f"{case.precision} {case.name} {case.label}: {actual!r}")
    verify(perf_counter() - started < MAX_SECONDS, "thread replay exceeded 20 seconds")
