#!/usr/bin/env python3
# Copyright 2026 Kevin J. Rice
"""Print the state of the GIL before and after the import of the package, as JSON."""

import json
import sys

before = sys._is_gil_enabled()  # noqa: SLF001
import pyrmathstability  # noqa: E402,F401

after = sys._is_gil_enabled()  # noqa: SLF001
print(json.dumps({"before": before, "after": after}))
