#!/usr/bin/env python3
# Copyright 2026 Kevin J. Rice
"""The assistant catalog is a package resource equal to its documentation source."""

from importlib.resources import files
from pathlib import Path
from unittest import TestCase


def test_assistant_resource_matches_documentation() -> None:
    """Given the package, reading its assistant resource returns the documented catalog."""
    source = Path(__file__).resolve().parents[2] / "docs/assistant/functions.json"
    TestCase().assertEqual(
        files("pyrmathstability").joinpath("assistant.json").read_bytes(),
        source.read_bytes(),
    )
