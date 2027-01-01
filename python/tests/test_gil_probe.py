#!/usr/bin/env python3
# Copyright 2026 Kevin J. Rice
"""Check that the import of the package does not turn the GIL on (gil_used = false)."""

import json
import subprocess
import sys
import sysconfig
from pathlib import Path
from unittest import TestCase

verify = TestCase().assertTrue
PROBE = Path(__file__).resolve().parent / "gil_probe.py"


def compare(states: dict[str, bool], *, free_threaded: bool) -> bool:
    """Return True when the two values are the same, and both False when free-threaded."""
    same = states["before"] == states["after"]
    return same and not (states["before"] or states["after"]) if free_threaded else same


def probe() -> dict[str, bool]:
    """Run the probe in a fresh process."""
    done = subprocess.run(
        sys.executable,
        input=PROBE.read_text(encoding="utf-8"),
        capture_output=True,
        text=True,
        check=True,
        timeout=30,
    )
    return json.loads(done.stdout)


def test_import_keeps_the_gil_state() -> None:
    """The two values are the same; both are False with a free-threaded Python."""
    free = bool(sysconfig.get_config_var("Py_GIL_DISABLED"))
    verify(compare(probe(), free_threaded=free), "the import changed the state of the GIL")


def test_compare_finds_a_wrong_pair() -> None:
    """A changed pair, or a True value with a free-threaded Python, is wrong."""
    verify(not compare({"before": False, "after": True}, free_threaded=False), "changed pair")
    verify(not compare({"before": True, "after": True}, free_threaded=True), "locked pair")
    verify(compare({"before": True, "after": True}, free_threaded=False), "same pair")
    verify(compare({"before": False, "after": False}, free_threaded=True), "free pair")
