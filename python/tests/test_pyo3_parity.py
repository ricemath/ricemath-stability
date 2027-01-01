#!/usr/bin/env python3
# Copyright 2026 Kevin J. Rice
"""Check the pyo3 module pyrmathstability._native_pyo3 against the ctypes layer.

Plain pytest (this project has no pytest-bdd). One test per criterion of the task: public names
and signatures, f64 and f32 forms, buffer inputs, bad inputs, no unsafe and no numpy crate, the
import fallback and the stubs. The gate builds the module and gives its path in
RICEMATH_STABILITY_PYO3.
"""

import array
import ast
import ctypes
import inspect
import itertools
import math
import os
import pathlib
import shutil
import subprocess
import sys
from types import ModuleType
from unittest import TestCase

import pyrmathstability._errors as ctypes_errors
import pytest
from pyrmathstability import _types
from pyrmathstability._functions import EXPORTS, FUNCTIONS
from test_bdd_pyo3_errors import load_pyo3

verify = TestCase().assertTrue
same = TestCase().assertEqual
ROOT = pathlib.Path(__file__).resolve().parents[2]
PACKAGE = ROOT / "python" / "pyrmathstability"
# Probe inputs that reach the value path and every error path; they are not fixture values.
PROBES = (1.0, 0.5, 2.0, 0.0, -1.0, math.nan, math.inf)
FIELDS = ("status", "kind", "kind_name", "name", "reason", "position", "found", "args")


@pytest.fixture(scope="module")
def pyo3() -> ModuleType:
    """Return the built pyo3 module."""
    return load_pyo3()


def parameters(function: object) -> list[tuple[str, object, object]]:
    """Return the name, kind and default of each parameter of a function."""
    signature = inspect.signature(function)
    return [(p.name, p.kind, p.default) for p in signature.parameters.values()]


def outcome(function: object, args: tuple[object, ...]) -> tuple[str, object]:
    """Return ("value", result) or ("error", class and public fields) of one call."""
    try:
        value = function(*args)
    except (ArithmeticError, LookupError, TypeError, ValueError, ctypes.ArgumentError) as error:
        fields = tuple(repr(getattr(error, name, None)) for name in FIELDS)
        return "error", (type(error), *fields)
    if isinstance(value, float):
        return "value", repr(value)
    return "value", (type(value), repr(value))


def test_pyo3_and_ctypes_public_names_match(pyo3: ModuleType) -> None:
    """Each public name is in both layers; functions share signatures, classes are shared."""
    same(sorted(pyo3.__all__), sorted(EXPORTS))
    for name, ctypes_object in EXPORTS.items():
        pyo3_object = getattr(pyo3, name)
        if name in FUNCTIONS:
            same(parameters(pyo3_object), parameters(ctypes_object), name)
        else:
            verify(pyo3_object is ctypes_object, f"{name} is not the same class")
    for error in (*ctypes_errors.ERRORS, ctypes_errors.StabilityError):
        verify(getattr(pyo3, error.__name__) is error, error.__name__)


def test_f64_and_f32_forms_match(pyo3: ModuleType) -> None:
    """Each f64 function and its f32 form exist in pyo3 with the same parameters and defaults."""
    bases = [name for name in FUNCTIONS if not name.endswith("_f32")]
    verify(len(bases) * 2 == len(FUNCTIONS), "each f64 function has an f32 form")
    for name in bases:
        same(parameters(getattr(pyo3, name)), parameters(getattr(pyo3, name + "_f32")), name)
        same(parameters(getattr(pyo3, name)), parameters(FUNCTIONS[name + "_f32"]), name)


def test_values_and_errors_match_the_ctypes_layer(pyo3: ModuleType) -> None:
    """Each function gives the ctypes value or the ctypes error class and fields for probes."""
    for name, ctypes_function in FUNCTIONS.items():
        count = len(inspect.signature(ctypes_function).parameters)
        for probe in PROBES:
            for args in {(probe,) * count, (*PROBES[:count], *(probe,) * count)[:count]}:
                same(outcome(getattr(pyo3, name), args), outcome(ctypes_function, args), name)


def test_buffer_protocol_input_gives_the_ctypes_result(pyo3: ModuleType) -> None:
    """The ctypes layer has no slice function; buffer inputs give the ctypes outcome."""
    for function in FUNCTIONS.values():
        annotations = {p.annotation for p in inspect.signature(function).parameters.values()}
        same(annotations, {float}, "every ctypes parameter is a scalar float")
    buffers = (b"\x00" * 8, bytearray(8), array.array("d", [1.0]), memoryview(b"\x00" * 8))
    for name, ctypes_function in FUNCTIONS.items():
        count = len(inspect.signature(ctypes_function).parameters)
        for buffer in buffers:
            args = (buffer, *(1.0,) * (count - 1))
            ours, theirs = outcome(getattr(pyo3, name), args), outcome(ctypes_function, args)
            same((ours[0], ours[1][0]), ("error", TypeError), name)
            same((theirs[0], theirs[1][0]), ("error", TypeError), name)


def test_bad_buffer_input_raises_the_ctypes_error_class(pyo3: ModuleType) -> None:
    """A wrong type or a wrong number of arguments raises the ctypes error class."""
    bad = ("1.0", None, array.array("f", [1.0, 2.0]), [1.0], b"")
    for name, ctypes_function in FUNCTIONS.items():
        count = len(inspect.signature(ctypes_function).parameters)
        cases = [(value, *(1.0,) * (count - 1)) for value in bad]
        cases += [(1.0,) * (count + 1), (1.0,) * (count - 1)]
        for args in cases:
            ours, theirs = outcome(getattr(pyo3, name), args), outcome(ctypes_function, args)
            same((ours[0], ours[1][0]), (theirs[0], theirs[1][0]), f"{name}{args!r}")


def test_pyo3_module_has_no_unsafe_and_no_numpy_crate() -> None:
    """The pyo3 sources have no unsafe block and the crate has no numpy dependency."""
    sources = sorted((ROOT / "python" / "pyo3").rglob("*.rs"))
    verify(bool(sources), "python/pyo3 has Rust sources")
    for source in sources:
        verify("unsafe" not in source.read_text(encoding="utf-8"), f"unsafe in {source}")
    for manifest in ("Cargo.toml", "Cargo.lock"):
        text = (ROOT / "python" / "pyo3" / manifest).read_text(encoding="utf-8")
        verify("numpy" not in text, f"numpy in python/pyo3/{manifest}")


def backend(tmp_path: pathlib.Path, *, with_pyo3: bool) -> str:
    """Return BACKEND of a copy of the package, with or without the pyo3 module."""
    folder = tmp_path / ("with" if with_pyo3 else "without")
    shutil.copytree(
        PACKAGE,
        folder / "pyrmathstability",
        ignore=shutil.ignore_patterns("__pycache__"),
    )
    env = os.environ | {"PYTHONPATH": str(folder), "PYTHONDONTWRITEBYTECODE": "1"}
    if with_pyo3:
        shutil.copy(os.environ["RICEMATH_STABILITY_PYO3"], folder / "pyrmathstability")
        env["RICEMATH_STABILITY_LIB"] = str(folder / "no-such-library.so")
    result = subprocess.run(
        [
            sys.executable,
            "-c",
            (
                "import pyrmathstability as p; "
                "print(p.BACKEND, p.euler_load.__module__, p.__version__)"
            ),
        ],
        capture_output=True,
        check=True,
        cwd=folder,
        env=env,
        text=True,
    )
    return result.stdout.strip()


def test_import_falls_back_to_the_ctypes_layer(pyo3: ModuleType, tmp_path: pathlib.Path) -> None:
    """The package uses pyo3 when present (no C library needed), else the ctypes layer."""
    verify(bool(pyo3.__all__), "the module loads")
    with_pyo3 = backend(tmp_path, with_pyo3=True).split()
    without = backend(tmp_path, with_pyo3=False).split()
    same(with_pyo3[0], "pyo3")
    same(without[:2], ["ctypes", "pyrmathstability._functions"])
    same(with_pyo3[2], without[2], "both layers give the same version")


def test_stubs_cover_the_pyo3_public_names(pyo3: ModuleType) -> None:
    """Each public name of the module has a stub entry with the same parameter names."""
    tree = ast.parse((PACKAGE / "__init__.pyi").read_text(encoding="utf-8"))
    stubs: dict[str, object] = {}
    for node in tree.body:
        if isinstance(node, (ast.FunctionDef, ast.ClassDef)):
            stubs[node.name] = node
        elif isinstance(node, (ast.Assign, ast.AnnAssign)):
            targets = node.targets if isinstance(node, ast.Assign) else [node.target]
            stubs.update((t.id, node) for t in targets if isinstance(t, ast.Name))
    for name in itertools.chain(pyo3.__all__, ("BACKEND", "__version__")):
        verify(name in stubs, f"no stub for {name}")
        node = stubs[name]
        if isinstance(node, ast.FunctionDef):
            stub_names = [arg.arg for arg in node.args.args]
            same(stub_names, [p[0] for p in parameters(getattr(pyo3, name))], name)
    verify(_types.PlateResult is pyo3.PlateResult, "result classes are shared")
