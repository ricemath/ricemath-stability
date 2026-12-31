# Copyright 2026 Kevin J. Rice
"""Given real argument types, select the listed number form without silent integer loss."""

from fractions import Fraction

import pyrmathstability as rm
import pytest


@pytest.mark.parametrize("value", [2**53 + 1, Fraction(2**53 + 1)])
def test_rounded_integer_loss(value: int | Fraction) -> None:
    """Given an unrepresentable integer, when rounded, then report an error."""
    with pytest.raises((ValueError, OverflowError)):
        rm.euler_stress(value, 100)


@pytest.mark.parametrize("value", [True, False])
def test_bool_refused(value: bool) -> None:
    """Given a bool, when bound to a real input, then refuse the call."""
    with pytest.raises(TypeError):
        rm.euler_stress(200_000.0, value)
