#!/usr/bin/env python3
# Copyright 2026 Kevin J. Rice
"""Check the runnable Python example and the documented public API."""

import re
import subprocess
import sys
from pathlib import Path
from unittest import TestCase

import ricemath_stability as rm

ROOT = Path(__file__).resolve().parents[2]
verify = TestCase().assertTrue


def expected_output(document: str, example: str) -> str:
    """Extract the nonempty text block following the exact example marker."""
    marker = f"<!-- expected output of {example} -->\n```text\n"
    verify(document.count(marker) == 1, f"missing or repeated marker for {example}")
    body, closing, _ = document.split(marker, 1)[1].partition("```")
    verify(closing and body.strip(), f"empty or unclosed output for {example}")
    return body


def test_example_matches_python_and_c_documents() -> None:
    """Given the example, when run, then stdout equals both documented blocks."""
    document = (ROOT / "docs/python.md").read_text(encoding="utf-8")
    expected = expected_output(document, "python/examples/example.py")
    native = expected_output(
        (ROOT / "docs/c-api.md").read_text(encoding="utf-8"),
        "capi/examples/example.c",
    )
    verify(expected == native, "Python and C example documentation differs")
    result = subprocess.run(
        [sys.executable, "python/examples/example.py"],
        cwd=ROOT,
        check=True,
        capture_output=True,
        text=True,
        timeout=10,
    )
    verify(result.stdout == expected, f"example output differs: {result.stdout!r}")
    verify(not result.stderr, result.stderr)


def test_document_sections_and_public_api() -> None:
    """Given the document, when read, then required sections and all exports exist."""
    document = (ROOT / "docs/python.md").read_text(encoding="utf-8")
    remainder = document
    for heading in ("Status", "Why ctypes", "Setup", "API", "Threads", "Equal bits", "Example"):
        marker = "## " + heading + "\n"
        verify(marker in remainder, f"missing or out-of-order section: {heading}")
        remainder = remainder.split(marker, 1)[1]
    api = document.split("## API\n", 1)[1].split("## Threads\n", 1)[0]
    names = set(
        re.findall(
            r"`([A-Za-z_]\w*)`",
            "\n".join(line for line in api.splitlines() if line.startswith("|")),
        ),
    )
    exports = set(vars(rm)["__all__"])
    verify(exports <= names, f"undocumented exports: {exports - names}")
