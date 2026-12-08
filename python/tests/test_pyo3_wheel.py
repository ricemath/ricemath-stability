#!/usr/bin/env python3
# Copyright 2026 Kevin J. Rice
"""The maturin wheel: pyo3 module and ctypes layer, the wheels workflow and the Python docs.

The installed-wheel tests run when RICEMATH_STABILITY_WHEEL names the wheel; the wheel step of
tools/gate.sh sets it and runs them in a fresh virtual environment with the wheel installed.
"""

import os
import pathlib
import re
import tomllib
import zipfile
from importlib import import_module
from unittest import TestCase

import pyrmathstability as rm
import pytest

verify = TestCase().assertTrue
ROOT = pathlib.Path(__file__).resolve().parents[2]
PLATFORMS = ("linux-x86_64", "linux-aarch64", "macos-x86_64", "macos-arm64", "windows-amd64")
MATURIN_ACTION = "PyO3/maturin-action@e83996d129638aa358a18fbd1dfb82f0b0fb5d3b"


def wheel_path() -> pathlib.Path:
    """Return the installed wheel that the gate names, else skip."""
    path = os.environ.get("RICEMATH_STABILITY_WHEEL")
    if not path:
        pytest.skip("RICEMATH_STABILITY_WHEEL is not set; the wheel step of tools/gate.sh sets it")
    return pathlib.Path(path)


def test_installed_wheel_uses_the_pyo3_module() -> None:
    """Given the installed wheel, import pyrmathstability uses the compiled _native_pyo3."""
    wheel_path()
    native = import_module("pyrmathstability._native_pyo3")
    native_file = native.__file__
    if native_file is None:
        pytest.fail("pyrmathstability._native_pyo3 has no __file__; it is not a compiled module")
    location = pathlib.Path(native_file).resolve()
    verify(rm.BACKEND == "pyo3", f"backend is {rm.BACKEND}")
    verify(location.suffix in {".so", ".pyd"}, f"not a compiled module: {location}")
    verify("site-packages" in location.parts, f"module not from the installed wheel: {location}")
    verify(rm.euler_load is native.euler_load)


def test_wheel_holds_the_pyo3_module_and_the_ctypes_layer() -> None:
    """Given the built wheel, it holds the pyo3 module, the ctypes files and the C library."""
    with zipfile.ZipFile(wheel_path()) as wheel:
        names = set(wheel.namelist())
    verify(re.search(r"-cp311-abi3-", wheel_path().name) is not None, wheel_path().name)
    verify(any(re.fullmatch(r"pyrmathstability/_native_pyo3\.(abi3\.so|pyd)", n) for n in names))
    for name in ("_native.py", "_functions.py", "_errors.py", "_types.py", "py.typed"):
        verify(f"pyrmathstability/{name}" in names, f"wheel has no pyrmathstability/{name}")
    capi = "ricemath_stability_capi"
    verify(any(n.startswith("pyrmathstability/_lib/") and capi in n for n in names))


def test_pyproject_builds_with_maturin_pyo3_abi3() -> None:
    """Given python/pyproject.toml, the backend is maturin with pyo3, the module name and abi3."""
    project = tomllib.loads((ROOT / "python" / "pyproject.toml").read_text(encoding="utf-8"))
    verify(project["build-system"]["build-backend"] == "maturin")
    verify(all(r.startswith("maturin") for r in project["build-system"]["requires"]))
    maturin = project["tool"]["maturin"]
    verify(maturin["bindings"] == "pyo3")
    verify(maturin["module-name"] == "pyrmathstability._native_pyo3")
    verify("pyo3/abi3-py311" in maturin["features"])
    verify(maturin["manifest-path"] == "pyo3/Cargo.toml")
    verify(any(item["path"] == "pyrmathstability/_lib/*" for item in maturin["include"]))
    verify(not (ROOT / "python" / "setup.py").exists(), "setup.py of the old backend remains")


def test_wheels_workflow_builds_with_maturin_without_publish_or_secrets() -> None:
    """Given wheels.yml, it builds with maturin-action on the five platforms, with no publish."""
    text = (ROOT / ".github" / "workflows" / "wheels.yml").read_text(encoding="utf-8")
    verify(MATURIN_ACTION in text)
    verify("cibuildwheel" not in text)
    for platform in PLATFORMS:
        verify(f"name: {platform}," in text, f"platform {platform} is missing")
    lowered = text.lower()
    verify("publish" not in lowered.replace("publishes nothing", ""), "a publish step")
    verify("secrets." not in lowered and "token" not in lowered, "a secret reference")
    pins = re.findall(r"uses: ([^@\s]+)@([^\s]+)", text)
    verify(bool(pins) and all(re.fullmatch(r"[0-9a-f]{40}", sha) for _, sha in pins), str(pins))


def test_python_docs_describe_the_compiled_module() -> None:
    """Given docs/python.md, it says the wheel uses the compiled module and notes call overhead."""
    text = (ROOT / "docs" / "python.md").read_text(encoding="utf-8")
    verify("wheel uses the compiled module" in text)
    verify("## Call overhead: ctypes and pyo3" in text)
    verify("maturin" in text)
