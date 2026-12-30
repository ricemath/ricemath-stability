#!/usr/bin/env python3
# Copyright 2026 Kevin J. Rice
"""Check that the import of the package does not turn the GIL on (the module says gil_used = false)."""

import json
import subprocess
import sys
import sysconfig
from pathlib import Path
from unittest import TestCase

verify = TestCase().assertTrue
PROBE = Path(__file__).resolve().parent / "gil_probe.py"


def compare(states: dict[str, bool], *, free_threaded: bool) -> bool:
    """Return True when the states are right: same values, and both False for a free-threaded Python."""
    same = states["before"] == states["after"]
    return same and not (states["before"] or states["after"]) if free_threaded else same


def probe() -> dict[str, bool]:
    """Run the probe in a fresh process."""
    done = subprocess.run(
        [sys.executable, "-I", str(PROBE)], capture_output=True, text=True, check=True
    )
    return json.loads(done.stdout)


def test_import_keeps_the_gil_state() -> None:
    """The two values are the same; both are False with a free-threaded Python."""
    free = bool(sysconfig.get_config_var("Py_GIL_DISABLED"))
    verify(compare(probe(), free_threaded=free), "the import changed the state of the GIL")


def test_compare_finds_a_wrong_pair() -> None:
    """A changed pair, or a True value with a free-threaded Python, is not good."""
    verify(not compare({"before": False, "after": True}, free_threaded=False), "a changed pair passed")
    verify(not compare({"before": True, "after": True}, free_threaded=True), "a locked pair passed")
    verify(compare({"before": True, "after": True}, free_threaded=False), "a same pair failed")
    verify(compare({"before": False, "after": False}, free_threaded=True), "a free pair failed")
