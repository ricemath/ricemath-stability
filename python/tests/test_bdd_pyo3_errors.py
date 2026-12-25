#!/usr/bin/env python3
# Copyright 2026 Kevin J. Rice
"""Check the pyo3 package and its error classes against the ctypes layer.

One test per scenario of python/tests/features/pyo3_errors.feature. The gate builds the module
and gives its path in RICEMATH_STABILITY_PYO3.
"""

import importlib.util
import os
import pathlib
import tomllib
from types import ModuleType
from unittest import TestCase

import pyrmathstability._errors as ctypes_errors
import pytest
from pyrmathstability._native import Detail

verify = TestCase().assertTrue
ROOT = pathlib.Path(__file__).resolve().parents[2]
CLASS_NAMES = ("StabilityError", *(error.__name__ for error in ctypes_errors.ERRORS))
STATUSES = (1, 2, 3, 4, 5, 6, 7, 255, 1 + 256 * 3, 4 + 256 * 2, 5 + 256)
# The C detail of each kind as the C library writes it: field, reason, found (None: not set).
C_DETAILS = {
    1: (b"length", b"must be finite and greater than 0", None),
    3: (b"", b"", 17),
    4: (b"out", b"the pointer is null", None),
    5: (b"", b"the library had an internal error", None),
}
FOUND_BIT = 2
FIELDS = ("status", "kind", "kind_name", "name", "reason", "position", "found", "args")


def load_pyo3() -> ModuleType:
    """Load the built extension as pyrmathstability._native_pyo3."""
    path = os.environ.get("RICEMATH_STABILITY_PYO3")
    if not path:
        pytest.skip("RICEMATH_STABILITY_PYO3 is not set; tools/gate.sh sets it")
    spec = importlib.util.spec_from_file_location("pyrmathstability._native_pyo3", path)
    verify(spec is not None and spec.loader is not None, f"no extension at {path}")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def ctypes_error(status: int) -> ctypes_errors.StabilityError:
    """Return the exception of the ctypes layer for a status and the C detail of that status."""
    field, reason, found = C_DETAILS.get(status & 255, (b"", b"", None))
    detail = Detail()
    detail.field, detail.reason = field, reason
    if found is not None:
        detail.set, detail.found = FOUND_BIT, found
    with pytest.raises(ctypes_errors.StabilityError) as caught:
        ctypes_errors.check(status, detail)
    return caught.value


def fields(error: BaseException) -> dict[str, object]:
    """Return the public fields of an exception, missing ones as None."""
    return {field: getattr(error, field, None) for field in FIELDS}


def test_pyo3_package_is_excluded_from_the_root_workspace() -> None:
    """Given the root Cargo.toml, when it is read, then python/pyo3 is excluded, not a member."""
    workspace = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))["workspace"]
    verify(workspace["exclude"] == ["python/pyo3"], f"exclude: {workspace.get('exclude')}")
    verify("python/pyo3" not in workspace["members"], "python/pyo3 is a workspace member")


def test_pyo3_package_lints_and_features_match_the_owner_rules() -> None:
    """Given python/pyo3/Cargo.toml, then the lint tables equal the root and pyo3 is pinned."""
    root = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))
    package = tomllib.loads((ROOT / "python/pyo3/Cargo.toml").read_text(encoding="utf-8"))
    verify(package["workspace"]["lints"] == root["workspace"]["lints"], "lint tables differ")
    verify(package["lints"] == {"workspace": True}, "the package does not use the lint tables")
    verify(package["lib"]["crate-type"] == ["cdylib"], "crate-type is not cdylib")
    pyo3 = package["dependencies"]["pyo3"]
    verify(pyo3["version"].startswith("="), f"pyo3 is not pinned: {pyo3['version']}")
    verify(set(pyo3["features"]) == {"extension-module"}, f"{pyo3['features']}")
    verify(package["features"]["abi3"] == ["pyo3/abi3-py311"], "feature abi3 is wrong")
    verify(package["features"]["default"] == ["abi3"], "abi3 is not the default feature")
    verify(package["features"]["free-threaded"] == [], "feature free-threaded is wrong")
    core = package["dependencies"]["ricemath-stability"]
    verify(core == {"path": "../.."}, f"core dependency: {core}")
    verify((ROOT / "python/pyo3/Cargo.lock").is_file(), "python/pyo3/Cargo.lock is missing")


def test_pyo3_exception_classes_match_the_ctypes_error_classes() -> None:
    """Given the built module, then each ctypes class is in it, with the same bases."""
    module = load_pyo3()
    verify(module.__name__ == "pyrmathstability._native_pyo3", module.__name__)
    for name in CLASS_NAMES:
        native = getattr(module, name)
        expected = getattr(ctypes_errors, name)
        verify(native is expected, f"{name} is not the ctypes class")
        verify(native.__bases__ == expected.__bases__, f"{name} bases differ")
    verify(issubclass(module.InvalidInputError, ValueError), "InvalidInputError base")
    verify(issubclass(module.NotFiniteError, ArithmeticError), "NotFiniteError base")


def test_each_status_maps_to_the_same_error_class() -> None:
    """Given each C status, when pyo3 raises it, then class and fields equal the ctypes error."""
    module = load_pyo3()
    for status in STATUSES:
        expected = ctypes_error(status)
        with pytest.raises(ctypes_errors.StabilityError) as caught:
            module.raise_status(status)
        actual = caught.value
        verify(type(actual) is type(expected), f"{status}: {type(actual)} {type(expected)}")
        verify(fields(actual) == fields(expected), f"{status}: {fields(actual)} {fields(expected)}")
        verify(str(actual) == str(expected), f"{status}: {actual} / {expected}")
    with pytest.raises(ValueError, match="status 0"):
        module.raise_status(0)
