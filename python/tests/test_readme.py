#!/usr/bin/env python3
# Copyright 2026 Kevin J. Rice
"""Check the PyPI readme of the Python package: its example, its links and its metadata."""

import re
import subprocess
import sys
from pathlib import Path
from unittest import TestCase

import pyrmathstability as rm

ROOT = Path(__file__).resolve().parents[2]
README = ROOT / "python/README.md"
PYPROJECT = ROOT / "python/pyproject.toml"
verify = TestCase().assertTrue

SECTIONS = (
    "Install",
    "Example",
    "What you can calculate",
    "Errors and number types",
    "Accuracy",
    "Rust core",
    "Licence",
)
FORBIDDEN = ("factory-progress", "dev-0", "owner", "path/to/")


def readme() -> str:
    """Return the text of the package readme."""
    return README.read_text(encoding="utf-8")


def example_and_output(text: str) -> tuple[str, str]:
    """Return the first python block and the first text block after it."""
    code = re.search(r"^```python\n(.*?)^```\n", text, re.DOTALL | re.MULTILINE)
    verify(code is not None, "no python block in the readme")
    assert code is not None
    output = re.search(r"^```text\n(.*?)^```\n", text[code.end() :], re.DOTALL | re.MULTILINE)
    verify(output is not None, "no output block after the python block")
    assert output is not None
    return code.group(1), output.group(1)


def test_readme_example_output_matches() -> None:
    """Given the readme, when its example runs, then stdout equals the output block."""
    code, expected = example_and_output(readme())
    result = subprocess.run(
        [sys.executable, "-c", code],
        cwd=ROOT,
        check=True,
        capture_output=True,
        text=True,
        timeout=10,
    )
    verify(result.stdout == expected, f"readme example output differs: {result.stdout!r}")
    verify(not result.stderr, result.stderr)


def test_readme_sections_in_order() -> None:
    """Given the readme, when read, then the title and the sections are in order."""
    text = readme()
    verify(text.startswith("# pyrmathstability\n"), "the first line is not the package title")
    remainder = text
    for heading in SECTIONS:
        marker = "\n## " + heading + "\n"
        verify(marker in remainder, f"missing or out-of-order section: {heading}")
        remainder = remainder.split(marker, 1)[1]
    install = text.split("\n## Install\n", 1)[1].split("\n## ", 1)[0]
    verify("pip install pyrmathstability" in install, "no pip command in Install")
    verify("MIT OR Apache-2.0" in remainder, "no licence expression")


def test_readme_names_exported_functions() -> None:
    """Given the readme, when read, then each named function is a package export."""
    section = readme().split("\n## What you can calculate\n", 1)[1].split("\n## ", 1)[0]
    names = {n for n in re.findall(r"`([a-z_][a-z0-9_]*)`", section) if "_" in n}
    exports = set(vars(rm)["__all__"])
    verify(names - {"_f32"} <= exports, f"unknown names: {names - exports}")


def test_readme_links_are_absolute() -> None:
    """Given the readme, when read, then every link starts with https://."""
    text = readme()
    links = re.findall(r"\]\(([^)]*)\)", text) + re.findall(r"<([a-z]+:[^>]*)>", text)
    verify(links, "the readme has no link")
    for link in links:
        verify(link.startswith("https://"), f"link is not absolute: {link}")


def test_readme_has_no_repository_work_text() -> None:
    """Given the readme, when read, then no text about the repository work occurs."""
    text = readme()
    for word in FORBIDDEN:
        verify(word not in text, f"forbidden text in the readme: {word}")


def test_pyproject_uses_the_readme_file() -> None:
    """Given pyproject.toml, when read, then readme is the file and the urls are set."""
    text = PYPROJECT.read_text(encoding="utf-8")
    readme_lines = [line for line in text.splitlines() if line.startswith("readme")]
    verify(readme_lines == ['readme = "README.md"'], f"readme setting: {readme_lines}")
    urls = text.split("[project.urls]\n", 1)[1].split("\n[", 1)[0]
    for key in ("Homepage", "Documentation", "Repository", "Issues"):
        verify(re.search(rf'^{key} = "https://', urls, re.MULTILINE), f"no url: {key}")
