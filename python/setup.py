#!/usr/bin/env python3
# Copyright 2026 Kevin J. Rice
"""Build the platform wheel: cargo builds the C library, which goes into pyrmstability/_lib/."""

import os
import shutil
import subprocess
import sys
from pathlib import Path

from setuptools import Distribution, setup
from setuptools.command.build_py import build_py

try:
    from setuptools.command.bdist_wheel import bdist_wheel
except ImportError:  # setuptools before 70.1 keeps the command in the wheel package.
    from wheel.bdist_wheel import bdist_wheel

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent
LICENCES = ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE")


def library_name() -> str:
    """Return the platform file name of the shared C library."""
    stem = "ricemath_stability_capi"
    if sys.platform == "win32":
        return stem + ".dll"
    if sys.platform == "darwin":
        return "lib" + stem + ".dylib"
    return "lib" + stem + ".so"


def copy_licences() -> None:
    """Copy the root licence files next to pyproject.toml, which names them."""
    for name in LICENCES:
        source = ROOT / name
        if source.is_file():
            shutil.copyfile(source, HERE / name)


class BuildWithLibrary(build_py):
    """Build the Python files, then build and add the C library of capi/."""

    def run(self) -> None:
        """Run cargo in the repository root and copy the library into the build copy."""
        super().run()
        cargo = shutil.which("cargo")
        if cargo is None:
            message = "cargo is not on PATH; it is needed to build the C library"
            raise RuntimeError(message)
        # argv[0] is only the program name; `executable` is the absolute cargo path from PATH.
        subprocess.run(
            ["./cargo", "build", "--release", "--locked", "-p", "ricemath-stability-capi"],
            executable=cargo,
            cwd=ROOT,
            check=True,
        )
        release = ROOT / "target"
        triple = os.environ.get("CARGO_BUILD_TARGET")
        if triple:
            release /= triple
        library = release / "release" / library_name()
        if not library.is_file():
            message = f"cargo did not build {library}"
            raise RuntimeError(message)
        destination = Path(self.build_lib) / "pyrmstability" / "_lib"
        destination.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(library, destination / library_name())


class PlatformWheel(bdist_wheel):
    """Tag the wheel py3-none-<platform>: the library is native, the Python is not."""

    def get_tag(self) -> tuple[str, str, str]:
        """Keep the platform tag and replace the interpreter and ABI tags."""
        _, _, platform = super().get_tag()
        return "py3", "none", platform


class BinaryDistribution(Distribution):
    """A distribution with native content, so the wheel is never tagged -any."""

    def has_ext_modules(self) -> bool:
        """Report native content."""
        return True


copy_licences()
setup(
    distclass=BinaryDistribution,
    cmdclass={"build_py": BuildWithLibrary, "bdist_wheel": PlatformWheel},
)
