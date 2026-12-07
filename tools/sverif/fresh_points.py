"""SVERIF fresh points: inputs that are not in tests/fixtures/, with oracle values.

Run from the repository root:  python3 -I tools/sverif/fresh_points.py [--upstream-src PATH]

The oracle is tools/oracle/formulas.py (mpmath, route O); route X is numpy float64 closed
forms where one exists, else '-'. No value of the crate is used. Inputs are drawn by rule
(main range, near a range end, each side of a regime change), rounded to the type of the
row, and dropped or nudged when they equal a fixture row after rounding.
Output: tests/sverif/generated/fresh_points.tsv. Columns: function prec index args o x k.
--extend retains the previous independent rows for routes whose optional imports are absent.
--bindings replays committed O tuples through the local bindings using the standard library;
run it after the gate has built the C and wasm artifacts. It does not generate reference values.
k starts at the largest per-function fixture factor. Inverse sway near K=1 and
amplification near its critical load additionally propagate input-dependent cancellation
and pole sensitivity; see point_rows and docs/sverif/report.md.
"""

from __future__ import annotations

import asyncio
import ctypes as ct
import dataclasses
import datetime as dt
import importlib
import json
import math
import os
import re
import shutil
import struct
import sys
import tempfile
from pathlib import Path
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from collections.abc import Callable
    from typing import Any

sys.dont_write_bytecode = True
ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools" / "oracle"))
if "--bindings" not in sys.argv:
    mp = importlib.import_module("mpmath")
    np = importlib.import_module("numpy")
    F = importlib.import_module("formulas")


def r32(v: float) -> float:
    """Round a float to the nearest float32."""
    return struct.unpack("f", struct.pack("f", v))[0]


def fixture_tuples(name: str, rnd: Callable[[float], float]) -> tuple[set, dict]:
    """Return the set of (function, rounded args) and the largest k per function."""
    seen, ks = set(), {}
    for line in (ROOT / "tests" / "fixtures" / name).read_text().splitlines():
        if line.startswith(("#", "function\t")):
            continue
        f = line.split("\t")
        if f[5] != "-":
            continue
        args = tuple(rnd(float(a)) for a in f[3].split(","))
        seen.add((f[0], args))
        ks[f[0]] = max(ks.get(f[0], 16.0), float(f[8]))
    return seen, ks


def euler_se(e: float, lam: float) -> float:
    """Return the Euler stress of modulus e at slenderness lam."""
    return math.pi**2 * e / lam**2


def points() -> dict[str, list[tuple]]:
    """Return the raw inputs of each function, drawn by rule."""
    p: dict[str, list[tuple]] = {}
    p["euler_load"] = [
        (2.1e11, 3.37e-6, 5.5),
        (7.3e4, 4.1e5, 1234.5),
        (1.3e-3, 2.9e-7, 1.0e-4),
        (6.1e9, 8.8e3, 9.7e3),
    ]
    p["euler_stress"] = [(2.05e11, 17.3), (7.1e4, 199.9), (1.3e7, 1.0e-2), (3.3e9, 1.0e4)]
    p["euler_slenderness"] = [(2.05e11, 3.1e8), (7.1e4, 11.7), (4.4e10, 1.3e6), (1.0e9, 9.9e-3)]
    sec_f = [0.0003, 0.213, 0.58, 0.9, 0.9998]
    sec_lam = (10.0, 63.7, 150.3, 399.9, 220.5)
    sec_ecc = (1.9999, 0.31, 0.0, 0.77, 2.0)
    p["secant_max_stress"] = [
        (f * euler_se(2.0e5, lam), 2.0e5, lam, ecc)
        for f, lam, ecc in zip(sec_f, sec_lam, sec_ecc, strict=True)
    ]
    p["secant_yield_stress"] = [
        (250.0, 2.0e5, 10.5, 1.0e-6),
        (345.7, 2.1e5, 87.3, 0.27),
        (250.0, 2.0e5, 399.0, 1.99),
        (410.2, 1.9e5, 142.2, 0.5),
    ]
    p["johnson_transition"] = [(355.5, 2.03e5), (1.0e-3, 7.7), (4.4e9, 1.9e11)]
    sy, e = 275.5, 1.97e5
    lt = math.pi * math.sqrt(2 * e / sy)
    p["johnson_stress"] = [
        (sy, e, 0.0),
        (sy, e, lt * 0.999),
        (sy, e, lt * 1.001),
        (sy, e, 0.37 * lt),
        (sy, e, 3.3 * lt),
    ]
    p["rankine_stress"] = [(sy, e, 0.0), (sy, e, 31.7), (sy, e, lt), (sy, e, 412.9)]
    p["k_braced"] = [(1.0e-6, 2.3), (0.37, 0.83), (1.0e6, 4.4), (15.5, 0.044), (2.7, 2.7)]
    p["k_sway"] = [(1.0e-6, 2.3), (0.37, 0.83), (1.0e6, 4.4), (15.5, 0.044), (1.7, 1.7)]
    p["torsional_load"] = [
        (2.0e11, 7.7e10, 3.1e-8, 2.2e-7, 4.3, 0.081),
        (1.9e5, 7.3e4, 1.1e3, 2.4e7, 3300.0, 51.5),
        (2.0e5, 7.7e4, 9.0e2, 0.0, 2500.0, 40.0),
    ]
    p["flexural_torsional_symmetric"] = [
        (1000.0, 1500.0, 0.7),
        (1000.0, 1000.0, 0.9),
        (800.0, 2500.0, 0.999),
        (1200.0, 900.0, 0.35),
        (1500.0, 500.0, 1.0),
    ]
    p["flexural_torsional_load"] = [
        (1000.0, 1500.0, 2000.0, 0.3, 0.2, 1.1),
        (900.0, 900.0, 1700.0, -0.4, 0.25, 0.9),
        (1200.0, 700.0, 3000.0, 0.0, 0.0, 1.3),
        (500.0, 800.0, 1300.0, 0.6, -0.1, 0.62),
    ]
    p["ltb_moment"] = [
        (2.0e5, 7.7e4, 1.3e7, 2.9e5, 3.3e11, 4300.0, 1.0, 1.0),
        (2.1e5, 8.1e4, 4.3e6, 1.1e5, 0.0, 2750.0, 1.0, 1.0),
        (2.0e5, 7.7e4, 1.3e7, 2.9e5, 3.3e11, 9100.0, 0.7, 0.7),
        (2.0e5, 7.7e4, 8.8e6, 6.1e4, 1.9e11, 1.5e4, 1.0, 0.5),
    ]
    p["ltb_length"] = [
        (2.0e5, 7.7e4, 1.3e7, 2.9e5, 3.3e11, 1.9e9),
        (2.1e5, 8.1e4, 4.3e6, 1.1e5, 0.0, 3.3e8),
        (2.0e5, 7.7e4, 8.8e6, 6.1e4, 1.9e11, 4.7e8),
    ]
    p["plate_k_compression"] = [(0.1001,), (0.37,), (1.41,), (1.42,), (2.443,), (7.3,)]
    p["plate_k_biaxial"] = [(1.3, 0.5), (2.7, -0.4), (0.55, 1.9), (4.1, 2.0), (1.0e3 + 0.37, 1.0)]
    p["plate_critical_stress"] = [
        (4.37, 2.05e11, 0.31, 0.0123, 0.47),
        (3.9, 7.1e4, -0.3, 2.3, 140.0),
        (6.2, 2.0e5, 0.5, 4.4, 105.0),
    ]
    p["amplification_uniform_load"] = [(0.0007,), (0.31,), (0.8765,), (0.9989,)]
    p["amplification_point_load"] = [(0.0007,), (0.31,), (0.8765,), (0.9989,)]
    u = math.pi / 2 * math.sqrt(0.5)
    bc = math.cos(2 * u)
    p["amplification_end_moments"] = [
        (0.5, bc - 1.0e-3),
        (0.5, bc + 1.0e-3),
        (0.2, -0.77),
        (0.93, 0.42),
        (0.77, 1.0),
        (0.4, -1.0),
    ]
    for path in sorted((ROOT / "tests" / "data").glob("*.tsv")):
        if "_f32" in path.stem:
            continue
        for line in path.read_text().splitlines():
            if line.startswith(("#", "function")):
                continue
            f = line.split("\t")
            if f[5] == "-" and f[0] not in p:
                raw = tuple(float(v) for v in f[3].split(","))
                p[f[0]] = [
                    tuple((v or 0.00031) * factor for v in raw) for factor in (1.001, 1.003, 1.007)
                ]
    return edge_points(p)


def edge_points(p: dict[str, list[tuple]]) -> dict[str, list[tuple]]:
    """Add explicit endpoints, series joins, mode changes and asymmetric branches."""
    for name in (
        "amplification_fixed_uniform_end",
        "amplification_fixed_uniform_mid",
        "amplification_fixed_point_load",
        "deflection_amplification_uniform_load",
        "deflection_amplification_point_load",
        "deflection_amplification_fixed_uniform_load",
        "deflection_amplification_fixed_point_load",
    ):
        fixed = "fixed" in name
        end = 4.0 if fixed else 1.0
        join = (16.0 if fixed and "deflection" in name else 4.0) / math.pi**2
        p[name] = [(v,) for v in (0.00000003, join * 0.9999, join * 1.0001, end * 0.9997)]
    p["stability_functions"] = [(v,) for v in (0.00000003, 0.413, 3.9997)]
    p["g_for_k_braced"] = [(0.713, 2.31), (0.913, 200.0)]
    p["g_for_k_sway"] = [(1.0003, 0.00001), (13.1, 200.0)]
    p["plate_k_compression_clamped"] = [(0.713,), (1.317,), (2.631,), (5.713,)]
    p["plate_k_compression_free_edge"] = [
        (a, nu) for a in (0.173, 3.713) for nu in (0.0001, 0.4999)
    ]
    p["euler_load_foundation"] = [
        (1.7, 2.3, 3.1, f * 4 * math.pi**4 * 1.7 * 2.3 / 3.1**4) for f in (0.9999, 1.0001)
    ]
    p["stepped_column_factor"] = [
        (1.7, 2.3, 0.71, 1.0, 2.3, 1.31, 1.0),
        (1.7, 0.23, 0.71, 0.01, 23.0, 1.31, 1.0),
    ]
    p["ltb_moment_monosymmetric"] = [
        (2e5, 7.7e4, 1.3e7, 2.9e5, cw, beta, 4301.0)
        for cw in (0.0, 3.3e11)
        for beta in (-31.7, 31.7)
    ]
    p["tangent_modulus"] = [(2e5, 347.1, 4.7, v) for v in (0.000031, 347.0, 347.2, 713.1)]
    p["tangent_modulus_stress"] = [(2e5, 347.1, 4.7, v) for v in (0.031, 31.7, 713.1)]
    p["secant_max_stress_unequal"] = [(31.7, 2e5, 71.3, 0.0, v) for v in (0.000031, 0.713)]
    p["secant_yield_stress_unequal"] = [(347.1, 2e5, 71.3, 0.0, v) for v in (0.000031, 0.713)]
    return p


def oracle(name: str, a: tuple) -> list:
    """Return the list of mpmath results (one per component) at the rounded inputs."""
    m = [mp.mpf(x) for x in a]
    one = {
        "euler_load": F.euler_load,
        "euler_slenderness": F.euler_slenderness,
        "secant_max_stress": F.secant_max,
        "secant_yield_stress": F.secant_yield,
        "johnson_transition": F.johnson_transition,
        "johnson_stress": F.johnson,
        "rankine_stress": F.rankine,
        "k_braced": F.k_braced,
        "k_sway": F.k_sway,
        "torsional_load": F.torsional,
        "flexural_torsional_symmetric": F.ft_symmetric,
        "flexural_torsional_load": F.ft_general,
        "ltb_moment": F.ltb,
        "ltb_length": F.ltb_length,
        "plate_critical_stress": F.plate_stress,
        "amplification_uniform_load": F.amp_uniform,
        "amplification_point_load": F.amp_point,
        "amplification_end_moments": F.amp_end,
    }
    pair = {"plate_k_compression": F.plate_k, "plate_k_biaxial": F.plate_biaxial}
    if name in pair:
        k, mode = pair[name](*m)
        return [k, mp.mpf(mode)]
    one["euler_stress"] = lambda e, lam: mp.pi**2 * e / lam**2
    if name in one:
        return [one[name](*m)]
    return extended_oracle(name, a)


def extended_oracle(name: str, a: tuple) -> list:
    """Evaluate the later public contracts independently."""
    m = [mp.mpf(x) for x in a]
    g = importlib.import_module("gen_alignment_inverse")
    extra = {
        "g_for_k_braced": g.braced_o,
        "g_for_k_sway": g.sway_o,
        "stability_functions": g.stab_o,
    }
    if name in extra:
        v = extra[name](*m)
        return list(v) if isinstance(v, list) else [v]
    if name == "euler_load_foundation":
        e, inertia, length, foundation = m
        return list(
            min(
                (
                    mp.pi**2 * e * inertia * j * j / length**2
                    + foundation * length**2 / (j * j * mp.pi**2),
                    j,
                )
                for j in range(1, 201)
            )
        )
    return special_oracle(name, a)


def special_oracle(name: str, a: tuple) -> list:
    """Use existing reference routes for the extended mechanics."""
    modules = {
        "stepped_column_factor": "stepped_column",
        "ltb_moment_monosymmetric": "ltb_mono",
        "plate_k_compression_clamped": "plate_clamped",
        "plate_k_compression_free_edge": "plate_free",
    }
    if name in modules:
        mod = importlib.import_module("gen_" + modules[name])
        adapters = {
            "stepped_column_factor": lambda: [mod.references(list(a))[0]],
            "ltb_moment_monosymmetric": lambda: [mod.reference(list(a))[0]],
            "plate_k_compression_clamped": lambda: clamped(a[0]),
            "plate_k_compression_free_edge": lambda: [mod.reference(*a)[0]],
        }
        return adapters[name]()
    if name.startswith("tangent_modulus"):
        return [importlib.import_module("gen_tangent_modulus").reference(name, list(a))[0]]
    if name.endswith("unequal"):
        return [
            importlib.import_module("gen_secant_unequal").reference(
                list(a), inverse="yield" in name
            )[0]
        ]
    return beam_oracle(name, a)


def beam_oracle(name: str, a: tuple) -> list:
    """Evaluate fixed moment and deflection closed forms at 60 digits."""
    u = mp.pi / 2 * mp.sqrt(mp.mpf(a[0]))
    if name.startswith("deflection_"):
        h = u / (2 if "fixed" in name else 1)
        return [
            24 * (1 / mp.cos(h) - 1 - h * h / 2) / (5 * h**4)
            if name == "deflection_amplification_uniform_load"
            else 3 * (mp.tan(h) - h) / h**3
        ]
    return [
        {
            "amplification_fixed_uniform_end": 3
            * (mp.sin(u) - u * mp.cos(u))
            / (u * u * mp.sin(u)),
            "amplification_fixed_uniform_mid": 6 * (u - mp.sin(u)) / (u * u * mp.sin(u)),
            "amplification_fixed_point_load": mp.tan(u / 2) / (u / 2),
        }[name]
    ]


def clamped(alpha: float) -> list:
    """O symmetric clamped determinant; avoid the unavailable S solver path."""
    a = mp.mpf(alpha)
    candidates = []
    for j in range(max(1, int(a / mp.mpf("0.7"))), int(a / mp.mpf("0.6")) + 2):
        q = j * mp.pi / (2 * a)
        z = F.bisect(
            lambda z, q=q: (
                -(
                    z * mp.sin(z)
                    + mp.sqrt(z * z + 2 * q * q) * mp.tanh(mp.sqrt(z * z + 2 * q * q)) * mp.cos(z)
                )
            ),
            mp.pi / 2,
            mp.pi,
        )
        candidates.append(((2 * (z * z + q * q) / (mp.pi * q)) ** 2, j))
    return list(min(candidates))


def route_x(name: str, a: tuple) -> float | None:
    """Return the numpy float64 value of route X, or None."""
    pi = np.pi
    v: list[Any] = [np.float64(t) for t in a]
    inner = v[1] * v[3] + pi**2 * v[0] * v[4] / (v[7] * v[5]) ** 2 if len(v) > 7 else 0.0
    table = {
        "euler_load": lambda: pi**2 * v[0] * v[1] / v[2] ** 2,
        "euler_stress": lambda: pi**2 * v[0] / v[1] ** 2,
        "euler_slenderness": lambda: pi * np.sqrt(v[0] / v[1]),
        "johnson_transition": lambda: pi * np.sqrt(2 * v[1] / v[0]),
        "rankine_stress": lambda: v[0] / (1 + v[0] * v[2] ** 2 / (pi**2 * v[1])),
        "torsional_load": lambda: (v[1] * v[2] + pi**2 * v[0] * v[3] / v[4] ** 2) / v[5] ** 2,
        "ltb_moment": lambda: pi / (v[6] * v[5]) * np.sqrt(v[0] * v[2] * inner),
        "plate_critical_stress": lambda: (
            v[0] * pi**2 * v[1] / (12 * (1 - v[2] ** 2)) * (v[3] / v[4]) ** 2
        ),
        "secant_max_stress": lambda: v[0] * (1 + v[3] / np.cos(v[2] / 2 * np.sqrt(v[0] / v[1]))),
    }
    return table[name]() if name in table else None


def point_rows(name: str, a: tuple, prec: str, k: float) -> list[str]:
    """Return the tsv rows of one function at one rounded input."""
    x = route_x(name, a)
    # Near K=1 the inverse sway numerator subtracts O(1) terms to obtain O(K-1).
    # Propagating an absolute rounding error through that cancellation contributes
    # eps/(K-1) relative error. This bound depends only on inputs, never on Rust.
    if name == "g_for_k_sway":
        k *= max(1.0, 1.0 / abs(a[0] - 1.0))
    # Amplification has a simple pole at the elastic critical load. An O(eps)
    # phase error becomes O(eps / (1-p/pcrit)) relative error near that pole.
    if "amplification" in name:
        critical = 4.0 if "fixed" in name else 1.0
        k *= max(1.0, 1.0 / (1.0 - a[0] / critical))
    rows = []
    for idx, ov in enumerate(oracle(name, a)):
        xs = "-" if (x is None or idx > 0) else repr(float(x))
        fields = [name, prec, str(idx), ",".join(repr(v) for v in a), mp.nstr(ov, 17), xs, repr(k)]
        rows.append("\t".join(fields))
    return rows


def main() -> None:
    """Write tests/sverif/generated/fresh_points.tsv."""
    upstream = "none"
    if "--upstream-src" in sys.argv:
        path = Path(sys.argv[sys.argv.index("--upstream-src") + 1])
        sys.path.insert(1, str(path))
        upstream = path.name
    seen64, k64 = fixture_tuples("cases.tsv", float)
    seen32, k32 = fixture_tuples("cases_f32.tsv", r32)
    mp.mp.prec = 200
    for path in (ROOT / "tests" / "data").glob("*.tsv"):
        ks = k32 if "_f32" in path.stem else k64
        for line in path.read_text().splitlines():
            if line.startswith(("#", "function")):
                continue
            f = line.split("\t")
            if f[5] == "-":
                ks[f[0]] = max(ks.get(f[0], 16.0), float(f[8]))
    out = ROOT / "tests" / "sverif" / "generated" / "fresh_points.tsv"
    rows = generate_rows(seen64, k64, seen32, k32, out)
    write_rows(rows, out, upstream)


def generate_rows(seen64: set, k64: dict, seen32: set, k32: dict, out: Path) -> list[str]:
    """Compute new tuples, preserving unavailable extended routes only on request."""
    rows: list[str] = []
    skipped = []
    for name, plist in points().items():
        for prec, rnd, seen, ks in (("f64", float, seen64, k64), ("f32", r32, seen32, k32)):
            for raw in plist:
                a = tuple(rnd(v) for v in raw)
                while (name, a) in seen:
                    a = tuple(rnd(v * 1.0009765625) for v in a)
                try:
                    rows.extend(point_rows(name, a, prec, ks[name]))
                except ModuleNotFoundError as error:
                    if "--extend" not in sys.argv:
                        raise
                    skipped.append(name)
                    print(f"SKIPPED generation {name}: {error}")
                    break
    if skipped:
        rows = [row for row in rows if row.split("\t")[0] not in skipped]
        rows.extend(
            line
            for line in out.read_text().splitlines()
            if not line.startswith(("#", "function\t")) and line.split("\t")[0] in skipped
        )
    return rows


def write_rows(rows: list[str], out: Path, upstream: str) -> None:
    """Write generated rows with the actual environment metadata."""
    today = dt.datetime.now(tz=dt.UTC).date().isoformat()
    head = (
        f"# generator: tools/sverif/fresh_points.py {today} "
        f"mpmath {mp.__version__} numpy {np.__version__} precision 200 bits upstream {upstream}\n"
        "# --extend retains prior rows when optional scipy is unavailable; see report.\n"
        "# columns: function prec index args o x k; check |y - o| <= k * eps * |o|; "
        "x: route X numpy float64 or -\n"
        "function\tprec\tindex\targs\to\tx\tk\n"
    )
    out = ROOT / "tests" / "sverif" / "generated" / "fresh_points.tsv"
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(head + "\n".join(rows) + "\n")
    print(f"{len(rows)} rows")


def binding_rows() -> list[list[str]]:
    """Read independent O tuples without importing an oracle package."""
    return [
        line.split("\t")
        for line in (ROOT / "tests/sverif/generated/fresh_points.tsv").read_text().splitlines()
        if not line.startswith(("#", "function\t"))
    ]


def check_value(row: list[str], value: float) -> None:
    """Apply the committed route O bound to a binding component."""
    eps = 2.0 ** (-23 if row[1] == "f32" else -52)
    oracle_value = float(row[4])
    assert math.isfinite(value), (row, value)
    assert abs(value - oracle_value) <= float(row[6]) * eps * abs(oracle_value), (row, value)
    if int(row[2]) > 0 and row[0] != "stability_functions":
        assert value == oracle_value, (row, value)


def native_bindings(rows: list[list[str]]) -> None:
    """Replay C and Python and check complete reachable error records."""
    sys.path.insert(0, str(ROOT / "python"))
    api = importlib.import_module("ricemath_stability")
    native = importlib.import_module("ricemath_stability._native")
    for row in rows:
        name = row[0] + ("_f32" if row[1] == "f32" else "")
        args = [float(a) for a in row[3].split(",")]
        result = getattr(api, name)(*args)
        values = dataclasses.astuple(result) if dataclasses.is_dataclass(result) else (result,)
        check_value(row, values[int(row[2])])
        scalar = ct.c_float if row[1] == "f32" else ct.c_double
        outputs = [scalar() for _ in values]
        detail = native.Detail()
        ct.memset(ct.byref(detail), 0xA5, ct.sizeof(detail))
        code = getattr(native.LIB, "rm_stability_" + name)(
            *args, *(ct.byref(v) for v in outputs), ct.byref(detail)
        )
        assert code == 0
        assert bytes(detail) == bytes(native.Detail())
        check_value(row, outputs[int(row[2])].value)
    for suffix, scalar, maximum in (
        ("", ct.c_double, sys.float_info.max),
        ("_f32", ct.c_float, float.fromhex("0x1.fffffep127")),
    ):
        witnesses = [
            ("euler_load", [-1.0, 1.0, 1.0], 257, 0, "e", "must be finite and greater than 0"),
            ("euler_load", [maximum, maximum, 1.0], 2, 0, "", ""),
            ("plate_k_compression_clamped", [1e20], 3, 2, "", ""),
            ("k_braced", [maximum, maximum], 3, 2, "", ""),
        ]
        for name, args, code, mask, field, reason in witnesses:
            outputs = [scalar(-7.0) for _ in range(2 if "plate" in name else 1)]
            detail = native.Detail()
            ct.memset(ct.byref(detail), 0xA5, ct.sizeof(detail))
            actual = getattr(native.LIB, "rm_stability_" + name + suffix)(
                *args, *(ct.byref(v) for v in outputs), ct.byref(detail)
            )
            expected = native.Detail(
                code=code, set=mask, field=field.encode(), reason=reason.encode()
            )
            steps = 1 if name == "k_braced" and not suffix else 0
            expected.found = steps
            assert actual == code
            assert bytes(detail) == bytes(expected)
            assert all(v.value == -7.0 for v in outputs)
            captured = None
            try:
                getattr(api, name + suffix)(*args)
            except api.StabilityError as error:
                captured = error
            assert captured is not None
            check_python_error(captured, code, field, reason, steps)
    print(
        f"C/Python fresh oracle replay: {len(rows)} components each; "
        "complete reachable payloads PASS"
    )


def check_python_error(error: object, code: int, field: str, reason: str, steps: int) -> None:
    """Compare all exposed Python error fields with the independent contract."""
    expected_kind = {257: "invalid_input", 2: "not_finite", 3: "not_converged"}[code]
    assert (
        type(error).__name__
        == {257: "InvalidInputError", 2: "NotFiniteError", 3: "NotConvergedError"}[code]
    )
    assert (
        error.status,
        error.kind,
        error.kind_name,
        error.position,
        error.name,
        error.reason,
    ) == (code, code & 255, expected_kind, 0 if code == 257 else None, field, reason)
    assert {
        key: getattr(error, key)
        for key in ("expected", "found", "index", "expected_value", "found_value")
        if hasattr(error, key)
    } == ({"found": steps} if code == 3 else {})


NODE_REPLAY = r"""
import {readFileSync} from 'node:fs';
import assert from 'node:assert/strict';
const {load} = await import(process.env.SVERIF_WRAPPER);
const api = await load(readFileSync(process.env.SVERIF_WASM));
const rows = JSON.parse(readFileSync(0, 'utf8'));
for (const r of rows) {
  const raw = api[r[1]].call(r[0], r[3].split(',').map(Number));
  const y = (Array.isArray(raw) ? raw : [raw])[Number(r[2])];
  const o = Number(r[4]), bound = Number(r[6]) * 2**(r[1] === 'f32' ? -23 : -52) * Math.abs(o);
  assert(Number.isFinite(y) && Math.abs(y-o) <= bound, `${r}: ${y}`);
  if (Number(r[2]) > 0 && r[0] !== 'stability_functions') assert.equal(y,o);
}
for (const prec of ['f64','f32']) {
  const max = prec === 'f64' ? Number.MAX_VALUE : (2-2**-23)*2**127;
  for (const [fn,args,status,input,reason,set] of [
    ['euler_load',[-1,1,1],257,'e','must be finite and greater than 0',0],
    ['euler_load',[max,max,1],2,'','',0],
    ['plate_k_compression_clamped',[1e20],3,'','',2],
    ['k_braced',[max,max],3,'','',2]]) {
    assert.throws(() => api[prec].call(fn,args), e => {
      assert.equal(e.name, 'StabilityError');
      assert.equal(e.status,status); assert.equal(e.input,input); assert.equal(e.reason,reason);
      const code = status === 257 ? 'invalid_input' :
        status === 2 ? 'not_finite' : 'not_converged';
      assert.equal(e.code, code);
      const found = fn === 'k_braced' && prec === 'f64' ? 1 : 0;
      assert.deepEqual(e.detail,{set,expected:0,found,index:0,expectedValue:0,foundValue:0});
      return true;
    });
  }
}
console.log(`wasm fresh oracle replay: ${rows.length} components; payloads PASS`);
"""


async def run_program(
    args: list[str], *, env: dict, cwd: Path = ROOT, data: bytes | None = None
) -> None:
    """Run a local binding adapter with a bounded duration and checked status."""
    executable = shutil.which(args[0])
    assert executable is not None
    child = await asyncio.create_subprocess_exec(
        executable,
        *args[1:],
        cwd=cwd,
        env=env,
        stdin=asyncio.subprocess.PIPE if data is not None else None,
    )
    try:
        await asyncio.wait_for(child.communicate(data), timeout=55)
    except TimeoutError:
        child.kill()
        await child.wait()
        raise
    assert child.returncode == 0, (args[0], child.returncode)


def go_bindings(rows: list[list[str]]) -> None:
    """Compile a temporary Go replay adapter for the base-present exports."""
    exports = (ROOT / "go/cgo/stabilitycgo.go").read_text()
    cases = []
    seen = {"s": set(), "c": set()}
    for row in rows:
        name = "".join(part.capitalize() for part in row[0].split("_"))
        if row[0] == "stability_functions":
            name = "Functions"
        args = row[3].split(",")
        for pkg in ("s", "c"):
            suffix = "F32" if row[1] == "f32" else ""
            if pkg == "c" and not re.search(r"func " + name + suffix + r"\(", exports):
                continue
            seen[pkg].add((row[0], row[1]))
            typ = "float32" if row[1] == "f32" else "float64"
            fn = name + suffix if pkg == "c" else name + "[" + typ + "]"
            argtext = ",".join(typ + "(" + a + ")" for a in args)
            pair = row[0] in {
                "plate_k_compression",
                "plate_k_biaxial",
                "stability_functions",
                "plate_k_compression_clamped",
                "euler_load_foundation",
            }
            value = "v[" + row[2] + "]" if pair else "v"
            eps = 2.0 ** (-23 if row[1] == "f32" else -52)
            bound = float(row[6]) * eps * abs(float(row[4]))
            cases.append(
                "{v,e:="
                + pkg
                + "."
                + fn
                + "("
                + argtext
                + "); check(float64("
                + value
                + "),e,"
                + row[4]
                + ","
                + repr(bound)
                + ")}"
            )
    assert len(seen["s"]) == 80
    assert len(seen["c"]) == 42
    source = (
        """package main
import("math"; "fmt"
s "github.com/ricemath/ricemath-stability-rust/go"
c "github.com/ricemath/ricemath-stability-rust/go/cgo")
func check(y float64,e error,o,b float64){
if e!=nil||math.IsNaN(y)||math.IsInf(y,0)||math.Abs(y-o)>b{panic(fmt.Sprint(y,e,o,b))}}
func main(){
"""
        + "\n".join(cases)
        + """
for _,f:=range []func(float64,float64,float64)(float64,error){s.EulerLoad[float64],c.EulerLoad}{
_,e:=f(-1,1,1); v,ok:=e.(*s.InvalidInputError)
if !ok||v.Name!="e"||v.Reason!="must be finite and greater than 0"{panic(e)}
_,e=f(math.MaxFloat64,math.MaxFloat64,1); if _,ok:=e.(*s.NotFiniteError);!ok{panic(e)}
}
for _,f:=range []func(float32,float32,float32)(float32,error){s.EulerLoad[float32],c.EulerLoadF32}{
_,e:=f(-1,1,1); v,ok:=e.(*s.InvalidInputError)
if !ok||v.Name!="e"||v.Reason!="must be finite and greater than 0"{panic(e)}
_,e=f(math.MaxFloat32,math.MaxFloat32,1); if _,ok:=e.(*s.NotFiniteError);!ok{panic(e)}
}
_,e:=s.PlateKCompressionClamped(1e20);v,ok:=e.(*s.NotConvergedError)
if !ok||v.Steps!=0{panic(e)}
_,e=s.PlateKCompressionClamped(float32(1e20));v,ok=e.(*s.NotConvergedError)
if !ok||v.Steps!=0{panic(e)}
for _,f:=range []func(float64,float64)(float64,error){s.KBraced[float64],c.KBraced}{
_,e:=f(math.MaxFloat64,math.MaxFloat64);v,ok:=e.(*s.NotConvergedError)
if !ok||v.Steps!=1{panic(e)}
}
for _,f:=range []func(float32,float32)(float32,error){s.KBraced[float32],c.KBracedF32}{
_,e:=f(math.MaxFloat32,math.MaxFloat32);v,ok:=e.(*s.NotConvergedError)
if !ok||v.Steps!=0{panic(e)}
}
fmt.Println("Go/cgo fresh oracle replay and reachable payloads PASS")
}
"""
    )
    folder = ROOT / "target/sverif"
    folder.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=folder) as tmp:
        path = Path(tmp) / "main.go"
        path.write_text(source)
        asyncio.run(
            run_program(
                ["go", "run", str(path)],
                cwd=ROOT / "go",
                env=os.environ
                | {"GOPROXY": "off", "GOTOOLCHAIN": "local", "GOWORK": "off", "GOFLAGS": "-p=2"},
            )
        )


def bindings() -> None:
    """Run fresh binding verification; report absent optional tools explicitly."""
    rows = binding_rows()
    native_bindings(rows)
    if shutil.which("node"):
        asyncio.run(
            run_program(
                ["node", "--input-type=module", "-e", NODE_REPLAY],
                data=json.dumps(rows).encode(),
                env=os.environ
                | {
                    "SVERIF_WRAPPER": (ROOT / "wasm/js/stability.js").as_uri(),
                    "SVERIF_WASM": str(ROOT / "target/wasm/ricemath_stability_wasm.wasm"),
                },
            )
        )
    else:
        print("SKIPPED wasm fresh replay: node unavailable")
    if shutil.which("go"):
        go_bindings(rows)
    else:
        print("SKIPPED Go/cgo fresh replay: go unavailable")


if __name__ == "__main__":
    if "--bindings" in sys.argv:
        bindings()
    else:
        main()
