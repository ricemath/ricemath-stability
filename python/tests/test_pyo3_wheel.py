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
from importlib.resources import files
from unittest import TestCase

import pyrmathstability as rm
import pytest

verify = TestCase().assertTrue
ROOT = pathlib.Path(__file__).resolve().parents[2]
PLATFORMS = (
    "linux-x86_64",
    "linux-aarch64",
    "linux-i686",
    "musllinux-x86_64",
    "musllinux-aarch64",
    "macos-x86_64",
    "macos-arm64",
    "windows-x64",
    "windows-arm64",
)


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
    verify(getattr(rm.euler_load, "__wrapped__", None) is native.euler_load)


def test_wheel_holds_the_pyo3_module_and_the_ctypes_layer() -> None:
    """Given the built wheel, it holds the pyo3 module, the ctypes files and the C library."""
    with zipfile.ZipFile(wheel_path()) as wheel:
        names = set(wheel.namelist())
        for filename in ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE"):
            matches = [
                name
                for name in names
                if ".dist-info/" in name and name.rsplit("/", 1)[-1] == filename
            ]
            verify(len(matches) == 1, f"wheel has {len(matches)} copies of {filename}")
            equal = wheel.read(matches[0]) == (ROOT / filename).read_bytes()
            verify(equal, f"wheel {filename} differs from root")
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
    cargo = tomllib.loads((ROOT / "python/pyo3/Cargo.toml").read_text(encoding="utf-8"))
    verify(cargo["features"]["default"] == ["abi3"])
    verify(cargo["features"]["abi3"] == ["pyo3/abi3-py311"])
    verify("pyo3/abi3-py311" not in maturin["features"], "abi3 must stay a default feature only")
    verify(maturin["manifest-path"] == "pyo3/Cargo.toml")
    verify(any(item["path"] == "pyrmathstability/_lib/*" for item in maturin["include"]))
    verify(not (ROOT / "python" / "setup.py").exists(), "setup.py of the old backend remains")


def test_wheels_workflow_builds_with_maturin_and_publishes_on_py_tag_only() -> None:
    """Given wheels.yml, it builds with the maturin module on nine platforms.

    It publishes on py-v* tags only.
    """
    text = (ROOT / ".github" / "workflows" / "wheels.yml").read_text(encoding="utf-8")
    verify("python -m maturin build --release --locked" in text)
    verify("cibuildwheel" not in text)
    for platform in PLATFORMS:
        verify(f"name: {platform}," in text, f"platform {platform} is missing")
    verify('tags: ["py-v*"]' in text, "the py-v* tag trigger is missing")
    verify("workflow_dispatch:" in text, "workflow_dispatch is missing")
    verify('"v*"' not in text and "'v*'" not in text, "a v* tag trigger")
    # The publish job: needs the build jobs, runs only on a py-v tag, uses the pypi environment.
    publish = text[text.index("\n  publish:") :]
    verify("needs: wheels" in publish, "publish must need the build jobs")
    verify(
        "startsWith(github.ref, 'refs/tags/py-v')" in publish,
        "publish must run only on py-v tags",
    )
    verify("name: pypi" in publish, "publish must use the pypi environment")
    verify("url: https://pypi.org/p/pyrmathstability" in publish, "the pypi url is wrong")
    verify("pypa/gh-action-pypi-publish@" in publish, "publish must use trusted publishing")
    # id-token: write appears only in the publish job; no secret is referenced anywhere.
    verify(text.count("id-token: write") == publish.count("id-token: write") == 1, "id-token scope")
    verify("secrets." not in text.lower(), "a secret reference")
    pins = re.findall(r"uses: ([^@\s]+)@([^\s]+)", text)
    verify(bool(pins) and all(re.fullmatch(r"[0-9a-f]{40}", sha) for _, sha in pins), str(pins))


def test_python_docs_describe_the_compiled_module() -> None:
    """Given docs/python.md, it says the wheel uses the compiled module and notes call overhead."""
    text = (ROOT / "docs" / "python.md").read_text(encoding="utf-8")
    verify("wheel uses the compiled module" in text)
    verify("## Call overhead: ctypes and pyo3" in text)
    verify("maturin" in text)


def test_installed_wheel_assistant_resource() -> None:
    """Given the installed wheel, its assistant resource equals the documentation source."""
    wheel_path()
    resource = files("pyrmathstability").joinpath("assistant.json")
    verify("site-packages" in str(resource), "resource must come from the installed wheel")
    verify(resource.read_bytes() == (ROOT / "docs/assistant/functions.json").read_bytes())
