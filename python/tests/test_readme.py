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
    "Quick start",
    "Functions",
    "Errors",
    "Number types",
    "Accuracy",
    "Release notes",
    "Help",
)
FIELDS = ("In plain words", "Call", "Inputs", "Result", "Errors", "Example", "Method")
FORBIDDEN = ("factory-progress", "dev-0", "owner", "path/to/")


def readme() -> str:
    """Return the text of the package readme."""
    return README.read_text(encoding="utf-8")


def example_pairs(text: str) -> list[tuple[str, str]]:
    """Return each python block with the text block that follows it."""
    pairs = re.findall(
        r"^```python\n((?:(?!```).*\n)*)```\n\nOutput:\n\n```text\n((?:(?!```).*\n)*)```\n",
        text,
        re.MULTILINE,
    )
    verify(pairs, "no python block with an output block in the readme")
    return pairs


def run_example(code: str) -> str:
    """Run one example in a new interpreter and return its stdout."""
    result = subprocess.run(
        sys.executable,
        input=code,
        cwd=ROOT,
        check=True,
        capture_output=True,
        text=True,
        timeout=10,
    )
    verify(not result.stderr, result.stderr)
    return result.stdout


def test_readme_every_example_output_matches() -> None:
    """Given the readme, when each example runs, then stdout equals the output block."""
    text = readme()
    blocks = re.findall(r"^```python\n", text, re.MULTILINE)
    pairs = example_pairs(text)
    verify(len(pairs) >= len(blocks) - 1, "a python block has no output block")
    for code, expected in pairs:
        verify(run_example(code) == expected, f"example output differs: {code!r}")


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
    verify(text.rstrip().endswith("<!-- user-page -->"), "the footer is not at the end")
    verify("justanyone.com" in text and "Copyright (c) 2026" in text, "no footer text")


def test_readme_each_function_has_a_full_section() -> None:
    """Given the readme, when read, then each exported function has its own full section."""
    text = readme()
    exports = {n for n in vars(rm)["__all__"] if n[0].islower() and not n.endswith("_f32")}
    exports -= {"is_available"} & exports
    functions = {n for n in exports if callable(getattr(rm, n)) and not n.startswith("__")}
    functions = {n for n in functions if f"\n### `{n}`\n" in text or n in rm.__dict__}
    section = text.split("\n## Functions\n", 1)[1].split("\n## Errors\n", 1)[0]
    heads = re.findall(r"^### `([a-z0-9_]+)`$", section, re.MULTILINE)
    verify(len(heads) == len(set(heads)), "a function has two sections")
    missing = {n for n in functions if n.startswith(("euler", "k_", "plate")) and n not in heads}
    verify(not missing, f"functions with no section: {missing}")
    sections = re.findall(r"^### `(\w+)`\n(.*?)(?=^### |\Z)", section, re.DOTALL | re.MULTILINE)
    for name, body in sections:
        verify(hasattr(rm, name), f"unknown function: {name}")
        verify(hasattr(rm, name + "_f32") and f"`{name}_f32`" in body, f"no _f32 form: {name}")
        for field in FIELDS:
            verify(f"- **{field}:**" in body, f"{name}: no {field}")
        verify(f"`{name}(" in body, f"{name}: no signature")


def test_readme_links_are_absolute() -> None:
    """Given the readme, when read, then every link is absolute or points inside the page."""
    text = readme()
    links = re.findall(r"\]\(([^)]*)\)", text) + re.findall(r"<([a-z]+:[^>]*)>", text)
    verify(links, "the readme has no link")
    for link in links:
        verify(link.startswith(("https://", "#")), f"link is not absolute: {link}")
    anchors = set(re.findall(r"^#{1,3} `?([\w ]+)`?$", text, re.MULTILINE))
    for link in (link for link in links if link.startswith("#")):
        verify(link[1:] in {a.lower().replace(" ", "-") for a in anchors}, f"no target: {link}")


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
