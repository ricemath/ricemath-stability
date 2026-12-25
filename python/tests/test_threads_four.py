#!/usr/bin/env python3
# Copyright 2026 Kevin J. Rice
"""Four threads replay the fixture rows with the same bits as one thread; the GIL state stays."""

import subprocess
import sys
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
        "print(before, after)\n"
        "raise SystemExit(0 if before is None or before or not after else 1)\n"
    )
    done = subprocess.run(  # noqa: S603 (fixed argument list, no outside input)
        [sys.executable, "-c", code],
        capture_output=True,
        text=True,
        check=False,
        timeout=60,
    )
    verify(done.returncode == 0, f"the import turned the GIL on: {done.stdout}{done.stderr}")
