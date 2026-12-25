#!/usr/bin/env python3
# Copyright 2026 Kevin J. Rice
"""Four threads replay the fixture rows with the same bits as one thread; the GIL state stays."""

import multiprocessing
from concurrent.futures import ThreadPoolExecutor
from unittest import TestCase

from test_replay import load_rows
from test_threads import outcome

verify = TestCase().assertTrue
THREADS = 4


def test_four_threads_equal_one_thread_bits() -> None:
    """Given the replay rows, when four threads run them, then each result equals the serial one."""
    rows, end = load_rows()
    verify(len(rows) == end and end > 0, "missing native reference calls")
    serial = [outcome(case) for case in rows]
    with ThreadPoolExecutor(max_workers=THREADS) as pool:
        concurrent = list(pool.map(outcome, rows))
    for case, expected, actual in zip(rows, serial, concurrent, strict=True):
        verify(actual == expected, f"{case.precision} {case.name} {case.label}: {actual!r}")


def test_import_keeps_the_gil_state() -> None:
    """Given a GIL that is off before the import, when the package loads, then it is still off."""
    code = (
        "import sys\n"
        "check = getattr(sys, '_is_gil_enabled', None)\n"
        "before = None if check is None else check()\n"
        "import pyrmathstability\n"
        "after = None if check is None else check()\n"
        "assert before is None or before or not after, 'the import turned the GIL on'\n"
    )
    # A new interpreter that has not imported the package yet: spawn, then run the code in it.
    child = multiprocessing.get_context("spawn").Process(target=exec, args=(code, {}))
    child.start()
    child.join(timeout=60)
    verify(child.exitcode == 0, f"the import turned the GIL on: exit code {child.exitcode}")
