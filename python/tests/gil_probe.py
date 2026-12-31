#!/usr/bin/env python3
# Copyright 2026 Kevin J. Rice
"""Print the state of the GIL before and after the import of the package, as JSON."""

import importlib
import json
import sys


def gil_enabled() -> bool:
    """Return True when the GIL is on; a Python before 3.13 always has one."""
    return getattr(sys, "_is_gil_enabled", lambda: True)()


before = gil_enabled()
importlib.import_module("pyrmathstability")
sys.stdout.write(json.dumps({"before": before, "after": gil_enabled()}) + "\n")
