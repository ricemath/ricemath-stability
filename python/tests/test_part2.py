#!/usr/bin/env python3
# Copyright 2026 Kevin J. Rice
"""Given the C library, verify the remaining wrappers against native Rust bits."""

import dataclasses
import inspect
import struct
from unittest import TestCase

import pytest
import ricemath_stability as rm

verify = TestCase().assertTrue


# Hex bit patterns captured from one run of the native Rust fixture_results example.
# f32 results are packed at their own width with struct.pack("<f", value).
@pytest.mark.parametrize(
    ("name", "args", "bits64", "bits32"),
    [
        ("johnson_transition", (250.0, 200000.0), ("5f3855297a6a5f40",), ("d153fb42",)),
        ("johnson_transition", (240000000.0, 70000000000.0), ("8d7c90611bf85240",), ("dbc09742",)),
        ("johnson_stress", (250.0, 200000.0, 0.0), ("0000000000406f40",), ("00007a43",)),
        ("johnson_stress", (1.0, 1.0, 5.0), ("267845d92444d93f",), ("2821ca3e",)),
        ("rankine_stress", (250.0, 200000.0, 0.0), ("0000000000406f40",), ("00007a43",)),
        ("rankine_stress", (1.0, 1.0, 5.0), ("bc6c7d39611dd23f",), ("0aeb903e",)),
        ("tangent_modulus", (200000.0, 250.0, 1.01, 0.0), ("00000000006a0841",), ("00504348",)),
        (
            "tangent_modulus",
            (200000000000.0, 250000000.0, 50.0, 375000000.0),
            ("e4947cb161861740",),
            ("0e33bc40",),
        ),
        (
            "tangent_modulus_stress",
            (200000.0, 250.0, 1.01, 5.0),
            ("08884325cc9cdc40",),
            ("63e6e446",),
        ),
        (
            "tangent_modulus_stress",
            (200000000000.0, 250000000.0, 50.0, 300.0),
            ("462398639aea7441",),
            ("d354a74b",),
        ),
        (
            "ltb_moment",
            (210000.0, 81000.0, 6040000.0, 201000.0, 126000000000.0, 1000.0, 1.0, 1.0),
            ("87e300a71cc5db41",),
            ("e528de4e",),
        ),
        (
            "ltb_moment",
            (200000.0, 77000.0, 39000000.0, 1600000.0, 4400000000000.0, 15000.0, 0.7, 1.0),
            ("70e158b1d508b441",),
            ("ad46a04d",),
        ),
        (
            "ltb_length",
            (210000.0, 81000.0, 6040000.0, 201000.0, 126000000000.0, 1863611036.0138874),
            ("feffffffff3f8f40",),
            ("00007a44",),
        ),
        (
            "ltb_length",
            (200000.0, 77000.0, 39000000.0, 1600000.0, 4400000000000.0, 30904945.632303853),
            ("ffffffffff69f840",),
            ("0150c347",),
        ),
        (
            "ltb_moment_monosymmetric",
            (200000.0, 80000.0, 1000000.0, 10000.0, 10000000000.0, 0.0, 1.0),
            ("6483d8b0dd70e642",),
            ("ee863357",),
        ),
        (
            "ltb_moment_monosymmetric",
            (210000.0, 81000.0, 500000.0, 5000.0, 2000000000.0, -10.0, 30.0),
            ("f4cfaf177c562f42",),
            ("dfb37a51",),
        ),
        (
            "plate_k_compression",
            (0.1,),
            ("703d0ad7a3805940", "000000000000f03f"),
            ("2005cc42", "0000803f"),
        ),
        (
            "plate_k_compression",
            (1000000.0,),
            ("0000000000001040", "0000000080842e41"),
            ("00008040", "00247449"),
        ),
        (
            "plate_k_biaxial",
            (0.5, -1.0),
            ("abaaaaaaaaaa2040", "000000000000f03f"),
            ("55550541", "0000803f"),
        ),
        (
            "plate_k_biaxial",
            (7.5, 2.0),
            ("6406ac258c6de03f", "000000000000f03f"),
            ("626c033f", "0000803f"),
        ),
        (
            "plate_critical_stress",
            (4.0, 200000.0, 0.3, 10.0, 300.0),
            ("b52099c2171b8940",),
            ("c1d84844",),
        ),
        (
            "plate_critical_stress",
            (5.35, 200000.0, 0.3, 0.001, 100000.0),
            ("7c40835d3295da3d",),
            ("95a9d42e",),
        ),
        (
            "plate_k_compression_clamped",
            (0.2,),
            ("635b63efc5763b40", "000000000000f03f"),
            ("30b6db41", "0000803f"),
        ),
        (
            "plate_k_compression_clamped",
            (1000.0,),
            ("9a8d37dc34e21b40", "0000000000a49740"),
            ("a711df40", "0020bd44"),
        ),
        ("plate_k_compression_free_edge", (0.1, 0.0), ("da2d5fc709205940",), ("4e00c942",)),
        ("plate_k_compression_free_edge", (1000000.0, 0.5), ("ec879f892374d33f",), ("1ca19b3e",)),
        (
            "torsional_load",
            (200000.0, 77000.0, 160000.0, 130000000000.0, 3000.0, 120.0),
            ("b2a75f6438a24541",),
            ("c5112d4a",),
        ),
        (
            "torsional_load",
            (200000.0, 77000.0, 1000.0, 50000000000000.0, 500.0, 40.0),
            ("f31d64036eb94c42",),
            ("70cb6552",),
        ),
        (
            "flexural_torsional_symmetric",
            (1000000.0, 2000000.0, 0.6),
            ("745ba3bedd2c2841",),
            ("ee664149",),
        ),
        (
            "flexural_torsional_symmetric",
            (4000000.0, 250000.0, 0.85),
            ("3a852cd3f2370e41",),
            ("97bf7148",),
        ),
        (
            "flexural_torsional_load",
            (3000000.0, 1000000.0, 2000000.0, 20.0, 30.0, 80.0),
            ("3b3bd2b4f7542b41",),
            ("bda75a49",),
        ),
        (
            "flexural_torsional_load",
            (1000000.0, 1000000.0, 1000000.0, 49.0, 0.0, 50.0),
            ("0000000080842e41",),
            ("00247449",),
        ),
    ],
)
@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_core_bits(
    name: str,
    args: tuple[float, ...],
    bits64: tuple[str, ...],
    bits32: tuple[str, ...],
    suffix: str,
) -> None:
    """Given two valid inputs per function, return Rust bits in both precisions."""
    function = getattr(rm, name + suffix)
    result = function(*args)
    if isinstance(result, rm.PlateResult):
        verify(dataclasses.is_dataclass(result))
        verify((result.k, result.m) == dataclasses.astuple(result))
        for field in ("k", "m"):
            with pytest.raises(dataclasses.FrozenInstanceError):
                setattr(result, field, 0)
        values = dataclasses.astuple(result)
    else:
        verify(isinstance(result, float))
        values = (result,)
    fmt, expected = ("<f", bits32) if suffix else ("<d", bits64)
    verify(tuple(struct.pack(fmt, value).hex() for value in values) == expected)
    keywords = dict(zip(inspect.signature(function).parameters, args, strict=True))
    verify(function(**keywords) == result)
    verify(name + suffix in vars(rm)["__all__"])


@pytest.mark.parametrize(
    ("name", "args", "field", "position"),
    [
        ("johnson_stress", (250, 200000, -1), "slenderness", 2),
        ("ltb_moment", (200000, 77000, 1000, 1000, -1, 1000, 1, 1), "cw", 4),
        ("plate_critical_stress", (4, 200000, 0.3, 10, -1), "b", 4),
        ("torsional_load", (200000, 77000, 1000, 0, 1000, -1), "r0", 5),
    ],
)
@pytest.mark.parametrize("suffix", ["", "_f32"])
def test_errors(name: str, args: tuple[float, ...], field: str, position: int, suffix: str) -> None:
    """Given invalid input, retain this call's C status, name, reason and position."""
    with pytest.raises(rm.InvalidInputError) as caught:
        getattr(rm, name + suffix)(*args)
    error = caught.value
    # A later call with a different error must not overwrite the copied detail.
    with pytest.raises(rm.InvalidInputError):
        getattr(rm, "johnson_transition" + suffix)(-1, 200000)
    getattr(rm, "johnson_transition" + suffix)(250, 200000)
    verify(
        (error.status, error.kind, error.kind_name)
        == (
            1 + 256 * (position + 1),
            1,
            "invalid_input",
        ),
    )
    reason = "must be finite and " + (
        "not negative" if field in {"cw", "slenderness"} else "greater than 0"
    )
    verify((error.name, error.reason, error.position) == (field, reason, position))
