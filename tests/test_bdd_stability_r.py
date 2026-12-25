# Copyright 2026 Kevin J. Rice
"""One test per scenario of tests/features/stability_r.feature (plain pytest).

Each test installs the R package into target/r/lib and runs the testthat test of the same name in
r/tests/testthat/test-uncertain.R. Set RICEMATH_STABILITY_LIB to the C library (default
target/release/libricemath_stability_capi.so).
"""

import asyncio
import os
import re
import shutil
import time
from dataclasses import dataclass
from pathlib import Path
from unittest import TestCase

import pytest

verify = TestCase().assertTrue
ROOT = Path(__file__).resolve().parents[1]
LIBDIR = ROOT / "target/r/lib"


def r_env() -> dict[str, str]:
    """Return the environment for R: the R tools, the package library and the C library."""
    env = os.environ.copy()
    env["PATH"] = str(Path.home() / ".local/rlang/bin") + os.pathsep + env["PATH"]
    env["R_LIBS"] = str(LIBDIR)
    default = ROOT / "target/release/libricemath_stability_capi.so"
    env.setdefault("RICEMATH_STABILITY_LIB", str(default))
    return env


@dataclass(frozen=True)
class Done:
    """Result of one finished child process."""

    returncode: int
    stdout: str
    stderr: str


async def _spawn(argv: list[str], cwd: Path, env: dict[str, str]) -> Done:
    """Run the child process and collect its output as text."""
    child = await asyncio.create_subprocess_exec(
        *argv,
        cwd=cwd,
        env=env,
        stdout=asyncio.subprocess.PIPE,
        stderr=asyncio.subprocess.PIPE,
    )
    out, err = await child.communicate()
    return Done(child.returncode or 0, out.decode(), err.decode())


def execute(argv: list[str], cwd: Path, env: dict[str, str]) -> Done:
    """Run a child process to the end, without a shell."""
    return asyncio.run(_spawn(argv, cwd, env))


@pytest.fixture(scope="module")
def installed() -> dict[str, str]:
    """Install the R package once for the module."""
    env = r_env()
    LIBDIR.mkdir(parents=True, exist_ok=True)
    done = execute(
        [shutil.which("R") or "R", "CMD", "INSTALL", "--no-docs", f"--library={LIBDIR}", "r"],
        ROOT,
        env,
    )
    verify(done.returncode == 0, done.stderr)
    return env


def run_scenario(env: dict[str, str], scenario: str) -> None:
    """Run the testthat test with this name; fail on any failure or if it ran no expectation."""
    code = (
        "library(testthat); library(ricemathstability);"
        "r <- as.data.frame(test_file('test-uncertain.R', reporter = 'silent', desc = '"
        + scenario
        + "', stop_on_failure = FALSE));"
        "cat('RESULT', sum(r$failed), sum(r$error), sum(r$passed), '\\n')"
    )
    done = execute(
        [shutil.which("Rscript") or "Rscript", "-e", code],
        ROOT / "r/tests/testthat",
        env,
    )
    match = re.search(r"RESULT (\d+) (\w+) (\d+)", done.stdout)
    verify(match is not None, done.stdout + done.stderr)
    assert match is not None
    verify(match.group(1) == "0" and match.group(2) in {"0", "FALSE"}, done.stdout)
    verify(int(match.group(3)) > 0, done.stdout)


@pytest.mark.parametrize(
    "scenario",
    [
        "Plain R compatibility",
        "R measured arguments",
        "R correlation survives calls",
        "R input and propagation errors",
        "R near limit warning",
        "R unavailable outputs",
    ],
)
def test_r_scenario(installed: dict[str, str], scenario: str) -> None:
    """Each testthat scenario passes."""
    run_scenario(installed, scenario)


def test_r_user_examples() -> None:
    """The plain call comes first; a later section shows both calls and the plain-call promise."""
    text = (ROOT / "r/README.md").read_text()
    first = text.index("euler_load(200000, 8, 4)")
    section = text.index("## Measured inputs")
    verify(first < section, "plain call first")
    verify("uncertain" not in text[:section].lower(), "no uncertainty before the section")
    verify("Plain calls do not change" in text[section:])
    verify("euler_load(lin(" in text[section:] and "plain <- euler_load(" in text[section:])


def test_r_complete_gate(installed: dict[str, str]) -> None:
    """Every scoped function is wrapped by the shared call path, and the run is quick."""
    start = time.perf_counter()
    source = (ROOT / "r/R/functions.R").read_text()
    verify(source.count(".rm_call(") >= 80)
    verify("pyrmathuncertain" not in source)
    run_scenario(installed, "R measured arguments")
    verify(time.perf_counter() - start < 60.0)
