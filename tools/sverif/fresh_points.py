"""SVERIF fresh points: inputs that are not in tests/fixtures/, with oracle values.

Run from the repository root:  python3 -I tools/sverif/fresh_points.py [--upstream-src PATH]

The oracle is tools/oracle/formulas.py (mpmath, route O); route X is numpy float64 closed
forms where one exists, else '-'. No value of the crate is used. Inputs are drawn by rule
(main range, near a range end, each side of a regime change), rounded to the type of the
row, and dropped or nudged when they equal a fixture row after rounding.
Output: tests/sverif/generated/fresh_points.tsv. Columns: function prec index args o x k.
--extend retains independent rows for unavailable routes; --bindings replays committed O
through local bindings after their gate builds, without generating reference values.
k starts at the largest per-function fixture factor. Inverse sway near K=1 and
beam amplification bounds are measured at each rounded tuple by the independent
float mirror (PLAN D10); see point_rows and docs/sverif/report.md.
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
from itertools import starmap
from pathlib import Path
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from collections.abc import Callable
    from typing import Any

    Mpf = Any  # mpmath is loaded at run time; its mpf type is opaque to the checker.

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
    paths = [ROOT / "tests/fixtures" / name]
    paths.extend(path for path in (ROOT / "tests/data").glob("*.tsv")
                 if ("_f32" in path.stem) == (rnd is r32)
                 and path.name != "uncertain_reference.tsv")  # tests/uncertain.rs replays it
    for path in paths:
        for line in path.read_text().splitlines():
            if line.startswith(("#", "function\t")):
                continue
            f = line.split("\t")
            if f[5] == "-":
                seen.add((f[0], tuple(rnd(float(a)) for a in f[3].split(","))))
                ks[f[0]] = max(ks.get(f[0], 16.0), float(f[8]))
    return seen, ks


def euler_se(e: float, lam: float) -> float:
    """Return the Euler stress of modulus e at slenderness lam."""
    return math.pi**2 * e / lam**2


def points() -> dict[str, list[tuple]]:
    """Return the raw inputs of each function, drawn by rule."""
    p: dict[str, list[tuple]] = {}
    p["euler_load"] = [(2.1e11, 3.37e-6, 5.5), (7.3e4, 4.1e5, 1234.5),
                       (1.3e-3, 2.9e-7, 1.0e-4), (6.1e9, 8.8e3, 9.7e3)]
    p["euler_stress"] = [(2.05e11, 17.3), (7.1e4, 199.9), (1.3e7, 1.0e-2), (3.3e9, 1.0e4)]
    p["euler_slenderness"] = [(2.05e11, 3.1e8), (7.1e4, 11.7), (4.4e10, 1.3e6), (1.0e9, 9.9e-3)]
    sec_f = [0.0003, 0.213, 0.58, 0.9, 0.9998]
    sec_lam = (10.0, 63.7, 150.3, 399.9, 220.5)
    sec_ecc = (1.9999, 0.31, 0.0, 0.77, 2.0)
    p["secant_max_stress"] = [(f * euler_se(2.0e5, lam), 2.0e5, lam, ecc)
                              for f, lam, ecc in zip(sec_f, sec_lam, sec_ecc, strict=True)]
    p["secant_yield_stress"] = [(250.0, 2.0e5, 10.5, 1.0e-6), (345.7, 2.1e5, 87.3, 0.27),
                                (250.0, 2.0e5, 399.0, 1.99), (410.2, 1.9e5, 142.2, 0.5)]
    p["johnson_transition"] = [(355.5, 2.03e5), (1.0e-3, 7.7), (4.4e9, 1.9e11)]
    sy, e = 275.5, 1.97e5
    lt = math.pi * math.sqrt(2 * e / sy)
    p["johnson_stress"] = [(sy, e, 0.0), (sy, e, lt * 0.999), (sy, e, lt * 1.001),
                           (sy, e, 0.37 * lt), (sy, e, 3.3 * lt)]
    p["rankine_stress"] = [(sy, e, 0.0), (sy, e, 31.7), (sy, e, lt), (sy, e, 412.9)]
    p["k_braced"] = [(1.0e-6, 2.3), (0.37, 0.83), (1.0e6, 4.4), (15.5, 0.044), (2.7, 2.7)]
    p["k_sway"] = [(1.0e-6, 2.3), (0.37, 0.83), (1.0e6, 4.4), (15.5, 0.044), (1.7, 1.7)]
    p["torsional_load"] = [(2.0e11, 7.7e10, 3.1e-8, 2.2e-7, 4.3, 0.081),
                           (1.9e5, 7.3e4, 1.1e3, 2.4e7, 3300.0, 51.5),
                           (2.0e5, 7.7e4, 9.0e2, 0.0, 2500.0, 40.0)]
    p["flexural_torsional_symmetric"] = [(1000.0, 1500.0, 0.7), (1000.0, 1000.0, 0.9),
                                         (800.0, 2500.0, 0.999), (1200.0, 900.0, 0.35),
                                         (1500.0, 500.0, 1.0)]
    p["flexural_torsional_load"] = [(1000.0, 1500.0, 2000.0, 0.3, 0.2, 1.1),
                                    (900.0, 900.0, 1700.0, -0.4, 0.25, 0.9),
                                    (1200.0, 700.0, 3000.0, 0.0, 0.0, 1.3),
                                    (500.0, 800.0, 1300.0, 0.6, -0.1, 0.62)]
    p["ltb_moment"] = [(2.0e5, 7.7e4, 1.3e7, 2.9e5, 3.3e11, 4300.0, 1.0, 1.0),
                       (2.1e5, 8.1e4, 4.3e6, 1.1e5, 0.0, 2750.0, 1.0, 1.0),
                       (2.0e5, 7.7e4, 1.3e7, 2.9e5, 3.3e11, 9100.0, 0.7, 0.7),
                       (2.0e5, 7.7e4, 8.8e6, 6.1e4, 1.9e11, 1.5e4, 1.0, 0.5)]
    p["ltb_length"] = [(2.0e5, 7.7e4, 1.3e7, 2.9e5, 3.3e11, 1.9e9),
                       (2.1e5, 8.1e4, 4.3e6, 1.1e5, 0.0, 3.3e8),
                       (2.0e5, 7.7e4, 8.8e6, 6.1e4, 1.9e11, 4.7e8)]
    p["plate_k_compression"] = [(0.1001,), (0.37,), (1.41,), (1.42,), (2.443,), (7.3,)]
    p["plate_k_biaxial"] = [(1.3, 0.5), (2.7, -0.4), (0.55, 1.9), (4.1, 2.0), (1.0e3 + 0.37, 1.0)]
    p["plate_critical_stress"] = [(4.37, 2.05e11, 0.31, 0.0123, 0.47),
                                  (3.9, 7.1e4, -0.3, 2.3, 140.0),
                                  (6.2, 2.0e5, 0.5, 4.4, 105.0)]
    p["amplification_uniform_load"] = [(0.0007,), (0.31,), (0.8765,), (0.9989,)]
    p["amplification_point_load"] = [(0.0007,), (0.31,), (0.8765,), (0.9989,)]
    u = math.pi / 2 * math.sqrt(0.5)
    bc = math.cos(2 * u)
    p["amplification_end_moments"] = [(0.5, bc - 1.0e-3), (0.5, bc + 1.0e-3), (0.2, -0.77),
                                      (0.93, 0.42), (0.77, 1.0), (0.4, -1.0)]
    for path in sorted((ROOT / "tests" / "data").glob("*.tsv")):
        if "_f32" in path.stem:
            continue
        if path.name == "uncertain_reference.tsv":  # tests/uncertain.rs replays it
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
    for name in [n for n in p if "amplification" in n
                 and ("fixed" in n or n.startswith("deflection_"))]:
        fixed = "fixed" in name
        end = 4.0 if fixed else 1.0
        join = (16.0 if fixed and "deflection" in name else 4.0) / math.pi**2
        p[name] = [(v,) for v in (0.00000003, join * 0.9999, join * 1.0001, end * 0.9997)]
    p["stability_functions"] = [(v,) for v in (0.00000003, 0.413, 3.9997)]
    p["g_for_k_braced"] = [(0.713, 2.31), (0.913, 200.0)]
    p["g_for_k_sway"] = [(1.0003, 0.00001), (13.1, 200.0)]
    p["plate_k_compression_clamped"] = [(0.713,), (1.317,), (2.631,), (5.713,)]
    p["plate_k_compression_free_edge"] = [(a, nu) for a in (0.173, 3.713)
                                           for nu in (0.0001, 0.4999)]
    p["euler_load_foundation"] = [
        (1.7, 2.3, 3.1, f * 4 * math.pi**4 * 1.7 * 2.3 / 3.1**4) for f in (0.9999, 1.0001)
    ]
    p["stepped_column_factor"] = [
        (1.7, 2.3, 0.71, 1.0, 2.3, 1.31, 1.0),
        (1.7, 0.23, 0.71, 0.01, 23.0, 1.31, 1.0),
    ]
    p["ltb_moment_monosymmetric"] = [
        (2e5, 7.7e4, 1.3e7, 2.9e5, cw, beta, 4301.0)
        for cw in (0.0, 3.3e11) for beta in (-31.7, 31.7)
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
    """Reuse independent oracle routes for the later public contracts."""
    if name == "euler_load_foundation":
        e, inertia, length, foundation = map(mp.mpf, a)
        return list(min(
            (mp.pi**2 * e * inertia * j*j / length**2
             + foundation * length**2 / (j*j * mp.pi**2), j) for j in range(1, 201)
        ))
    if name.startswith("tangent_modulus"):
        return [importlib.import_module("gen_tangent_modulus").reference(name, list(a))[0]]
    if name.endswith("unequal"):
        return [importlib.import_module("gen_secant_unequal").reference(
            list(a), inverse="yield" in name)[0]]
    routes = {
        "g_for_k_braced": ("alignment_inverse", "braced_o", False),
        "g_for_k_sway": ("alignment_inverse", "sway_o", False),
        "stability_functions": ("alignment_inverse", "stab_o", False),
        "stepped_column_factor": ("stepped_column", "references", True),
        "ltb_moment_monosymmetric": ("ltb_mono", "reference", True),
        "plate_k_compression_free_edge": ("plate_free", "reference", False),
    }
    if name not in routes:
        clamped = name == "plate_k_compression_clamped"
        return clamped_reference(a[0]) if clamped else beam_oracle(name, a)
    module, function, packed = routes[name]
    reference = getattr(importlib.import_module("gen_" + module), function)
    value = reference(list(a)) if packed else reference(*map(mp.mpf, a))
    if value is None:
        # The free-edge oracle brackets only the lowest root inside (1/a^2, (a+1/a)^2).
        print(f"SKIPPED point {name} {a}: lowest root outside the oracle interval")
        return []
    value = value if module == "alignment_inverse" else value[0]
    return value if isinstance(value, list) else [value]


def laplace_det(rows: list[list]) -> Mpf:
    """Return the determinant by cofactor expansion along the first row (no pivoting)."""
    if len(rows) == 1:
        return rows[0][0]
    return mp.fsum((-1) ** j * rows[0][j] * laplace_det([r[:j] + r[j + 1:] for r in rows[1:]])
                   for j in range(len(rows)))


def clamped_determinant(z: Mpf, q: Mpf) -> Mpf:
    """Return the 4x4 clamped-edge determinant of both parities at y=+-b/2."""
    r = mp.sqrt(z * z + 2 * q * q)
    t, c, s, v = mp.tanh(r), mp.cos(z), mp.sin(z), z / r
    return laplace_det([[1, -t, c, -s], [-t, 1, v * s, v * c],
                        [1, t, c, s], [t, 1, -v * s, v * c]])


def sign_bisect(
    f: Callable[[Mpf], Mpf], lo: Mpf, hi: Mpf,
) -> Mpf | None:
    """Return the sign-change root of f in (lo, hi) to 1e-55 relative, or None."""
    flo = f(lo)
    if flo * f(hi) > 0:
        return None
    while hi - lo > mp.mpf("1e-55") * hi:
        mid = (lo + hi) / 2
        fmid = f(mid)
        if fmid == 0:
            return mid
        if (fmid > 0) == (flo > 0):
            lo, flo = mid, fmid
        else:
            hi = mid
    return (lo + hi) / 2


def clamped_reference(alpha: float) -> list:
    """Return [k, mode] of the clamped plate: O scalar bisection, S full determinant.

    S replaces the LU determinant of gen_plate_clamped, which fails in the installed mpmath
    when its secant iterate leaves the bracket, by an explicit cofactor expansion and a
    sign-change bisection. Both parities and modes 1..50 plus the O candidates are searched.
    """
    a = mp.mpf(alpha)
    modes = range(max(1, int(a / mp.mpf("0.7"))), int(a / mp.mpf("0.6")) + 2)
    candidates = []
    for m in modes:
        q = m * mp.pi / (2 * a)
        z = F.bisect(lambda z, q=q: -(z * mp.sin(z) + mp.sqrt(z * z + 2 * q * q)
                                      * mp.tanh(mp.sqrt(z * z + 2 * q * q)) * mp.cos(z)),
                     mp.pi / 2, mp.pi)
        candidates.append(((2 * (z * z + q * q) / (mp.pi * q)) ** 2, m))
    o, mode = min(candidates)
    independent = []
    for n in sorted(set(range(1, 51)) | set(modes)):
        q = n * mp.pi / (2 * a)
        for lo, hi in ((mp.pi / 2, mp.pi), (mp.pi, 3 * mp.pi / 2)):
            z = sign_bisect(lambda z, q=q: clamped_determinant(z, q), lo, hi)
            if z is not None:
                independent.append(((2 * (z * z + q * q) / (mp.pi * q)) ** 2, n))
    s, smode = min(independent)
    assert abs(o - s) < mp.mpf("1e-44") * o, (alpha, o, s)
    assert mode == smode, (alpha, mode, smode)
    return [o, mp.mpf(mode)]


def beam_oracle(name: str, a: tuple) -> list:
    """Evaluate fixed moment and deflection closed forms at 60 digits."""
    u = mp.pi / 2 * mp.sqrt(mp.mpf(a[0]))
    if name.startswith("deflection_"):
        h = u / (2 if "fixed" in name else 1)
        ratio = importlib.import_module("gen_beamcolumn_deflection").ratio
        return [ratio(h, mp.cos, mp.tan, uniform=name == "deflection_amplification_uniform_load")]
    return [{
        "amplification_fixed_uniform_end": 3 * (mp.sin(u) - u * mp.cos(u)) / (u*u*mp.sin(u)),
        "amplification_fixed_uniform_mid": 6 * (u - mp.sin(u)) / (u*u*mp.sin(u)),
        "amplification_fixed_point_load": mp.tan(u / 2) / (u / 2),
    }[name]]


def route_x(name: str, a: tuple) -> float | list[float] | None:
    """Return the numpy float64 value of route X, or None."""
    pi = np.pi
    v: list[Any] = [np.float64(t) for t in a]
    if name in {"g_for_k_braced", "g_for_k_sway"}:
        x = pi / v[0]
        ct = x / np.tan(x)
        if name == "g_for_k_braced":
            return (1 - 2 * np.tan(x / 2) / x - v[1] / 2 * (1 - ct)) / (
                v[1] / 4 * x*x + (1 - ct) / 2)
        return (36 + 6 * v[1] * ct) / (v[1] * x*x - 6 * ct)
    if name == "stability_functions":
        w = pi * np.sqrt(v[0])
        if w == 0:
            return [4.0, 2.0]
        denominator = 2 - 2 * np.cos(w) - w * np.sin(w)
        return [w * (np.sin(w) - w * np.cos(w)) / denominator,
                w * (w - np.sin(w)) / denominator]
    inner = (
        v[1] * v[3] + pi**2 * v[0] * v[4] / (v[7] * v[5]) ** 2 if len(v) > 7 else 0.0
    )
    table = {
        "euler_load": lambda: pi**2 * v[0] * v[1] / v[2] ** 2,
        "euler_stress": lambda: pi**2 * v[0] / v[1] ** 2,
        "euler_slenderness": lambda: pi * np.sqrt(v[0] / v[1]),
        "johnson_transition": lambda: pi * np.sqrt(2 * v[1] / v[0]),
        "rankine_stress": lambda: v[0] / (1 + v[0] * v[2] ** 2 / (pi**2 * v[1])),
        "torsional_load": lambda: (v[1] * v[2] + pi**2 * v[0] * v[3] / v[4] ** 2)
        / v[5] ** 2,
        "ltb_moment": lambda: pi / (v[6] * v[5]) * np.sqrt(v[0] * v[2] * inner),
        "plate_critical_stress": lambda: v[0]
        * pi**2
        * v[1]
        / (12 * (1 - v[2] ** 2))
        * (v[3] / v[4]) ** 2,
        "secant_max_stress": lambda: v[0]
        * (1 + v[3] / np.cos(v[2] / 2 * np.sqrt(v[0] / v[1]))),
    }
    return table[name]() if name in table else None


def point_rows(name: str, a: tuple, prec: str, k: float) -> list[str]:
    """Return the tsv rows of one function at one rounded input."""
    x = route_x(name, a)
    # Near K=1 cancellation contributes eps/(K-1) relative error, from inputs alone.
    if name == "g_for_k_sway":
        k *= max(1.0, 1.0 / abs(a[0] - 1.0))
    # Reusing the largest near-pole fixture factor and multiplying by pole sensitivity
    # counts the same conditioning twice. Measure each amplification tuple using the
    # independent numpy mirror, with the D10 factor four and power-of-two rounding.
    if "amplification" in name:
        dtype = np.float32 if prec == "f32" else np.float64
        if name.startswith("deflection_"):
            module = importlib.import_module("gen_beamcolumn_deflection")
            value = module.mirror(a[0], dtype, module.NAMES.index(name))
        elif "fixed" in name:
            module = importlib.import_module("gen_beamcolumn_fixed")
            value = module.mirror(a[0], dtype, module.NAMES.index(name))
        else:
            mirror = importlib.import_module("mirror").Mirror(dtype)
            method = {"amplification_uniform_load": "amp_uniform",
                      "amplification_point_load": "amp_point",
                      "amplification_end_moments": "amp_end"}[name]
            value = getattr(mirror, method)(*a)
        expected = oracle(name, a)[0]
        error = float(abs(mp.mpf(float(value)) - expected) / abs(expected))
        k = 2 ** math.ceil(math.log2(max(16.0, 4 * error / float(np.finfo(dtype).eps))))
    rows = []
    for idx, ov in enumerate(oracle(name, a)):
        component = x[idx] if isinstance(x, list) else x if idx == 0 else None
        xs = "-" if component is None else repr(float(component))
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
    rows = generate_rows(seen64, k64, seen32, k32)

    today = dt.datetime.now(tz=dt.UTC).date().isoformat()
    head = (f"# generator: tools/sverif/fresh_points.py {today} "
        f"mpmath {mp.__version__} numpy {np.__version__} precision 200 bits upstream {upstream}\n"
        "# --extend retains prior rows when optional scipy is unavailable; see report.\n"
        "# columns: function prec index args o x k; check |y - o| <= k * eps * |o|; "
        "x: route X numpy float64 or -\n"
        "function\tprec\tindex\targs\to\tx\tk\n")
    out = ROOT / "tests" / "sverif" / "generated" / "fresh_points.tsv"
    if "--check" in sys.argv:
        if rows != ["\t".join(row) for row in binding_rows()]:
            message = "fresh rows differ: regenerate tools/sverif/fresh_points.py"
            raise SystemExit(message)
        print(f"{len(rows)} rows independently reproduced")
    else:
        out.write_text(head + "\n".join(rows) + "\n")
        print(f"{len(rows)} rows")


def generate_rows(seen64: set, k64: dict, seen32: set, k32: dict) -> list[str]:
    """Compute new tuples, preserving unavailable extended routes only on request."""
    rows: list[str] = []
    for name, plist in points().items():
        generated = []
        try:
            for prec, rnd, seen, ks in (("f64", float, seen64, k64), ("f32", r32, seen32, k32)):
                for raw in plist:
                    a = tuple(rnd(v) for v in raw)
                    while (name, a) in seen:
                        a = tuple(rnd(v * 1.0009765625) for v in a)
                    generated.extend(point_rows(name, a, prec, ks[name]))
        except ModuleNotFoundError as error:
            if "--extend" not in sys.argv:
                raise
            print(f"SKIPPED generation {name}: {error}")
            generated = ["\t".join(row) for row in binding_rows() if row[0] == name]
        rows.extend(generated)
    return rows


def binding_rows() -> list[list[str]]:
    """Read independent O tuples without importing an oracle package."""
    path = ROOT / "tests/sverif/generated/fresh_points.tsv"
    return [line.split("\t") for line in path.read_text().splitlines()
            if not line.startswith(("#", "function\t"))]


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
    api = importlib.import_module("pyrmathstability")
    native = importlib.import_module("pyrmathstability._native")
    for row in rows:
        name = row[0] + ("_f32" if row[1] == "f32" else "")
        args = [float(a) for a in row[3].split(",")]
        result = getattr(api, name)(*args)
        values = (result,) if isinstance(result, float) else dataclasses.astuple(result)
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
            steps = 1 if name == "k_braced" and not suffix else 0
            expected = native.Detail(
                code=code, set=mask, found=steps, field=field.encode(), reason=reason.encode()
            )
            assert actual == code
            assert bytes(detail) == bytes(expected)
            assert all(v.value == -7.0 for v in outputs)
            try:
                getattr(api, name + suffix)(*args)
            except api.StabilityError as error:
                caught = error
            else:
                raise AssertionError((name, suffix, "missing Python exception"))
            kind = {257: "invalid_input", 2: "not_finite", 3: "not_converged"}[code]
            error_class = "".join(part.title() for part in kind.split("_")) + "Error"
            assert type(caught).__name__ == error_class
            assert vars(caught) == {
                "status": code, "kind": code & 255, "kind_name": kind,
                "position": 0 if code == 257 else None, "name": field, "reason": reason,
            } | ({"found": steps} if code == 3 else {})
    print(f"C/Python fresh oracle replay: {len(rows)} components each; payloads PASS")


NODE_REPLAY = r"""
import {readFileSync} from 'node:fs';
import assert from 'node:assert/strict';
const {load} = await import(process.argv[1]);
const api = await load(readFileSync(process.argv[2]));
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
    args: list[str], *, env: dict | None = None, cwd: Path = ROOT, data: bytes | None = None
) -> None:
    """Run a local binding adapter with a bounded duration and checked status."""
    executable = shutil.which(args[0])
    if executable is None:
        message = f"MISSING TOOL: {args[0]}"
        raise SystemExit(message)
    child = await asyncio.create_subprocess_exec(
        executable, *args[1:], cwd=cwd, env=os.environ | (env or {}),
        stdin=asyncio.subprocess.PIPE if data is not None else None,
    )
    try:
        await asyncio.wait_for(child.communicate(data), timeout=240)
    except TimeoutError:
        child.kill()
        await child.wait()
        raise
    assert child.returncode == 0, (args[0], child.returncode)


def go_errors(typ: str, suffix: str, maximum: str) -> str:
    """Generate the same complete error witnesses for both Go precisions."""
    steps = 1 if typ == "float64" else 0
    return f"""
for _,f:=range []func({typ},{typ},{typ})({typ},error){{s.EulerLoad[{typ}],c.EulerLoad{suffix}}}{{
_,e:=f(-1,1,1); v,ok:=e.(*s.InvalidInputError)
if !ok||v.Name!="e"||v.Reason!="must be finite and greater than 0"{{panic(e)}}
_,e=f({maximum},{maximum},1); if _,ok:=e.(*s.NotFiniteError);!ok{{panic(e)}}
}}
_,e{suffix}:=s.PlateKCompressionClamped({typ}(1e20));v{suffix},ok{suffix}:=e{suffix}.(*s.NotConvergedError)
if !ok{suffix}||v{suffix}.Steps!=0{{panic(e{suffix})}}
for _,f:=range []func({typ},{typ})({typ},error){{s.KBraced[{typ}],c.KBraced{suffix}}}{{
_,e:=f({maximum},{maximum});v,ok:=e.(*s.NotConvergedError)
if !ok||v.Steps!={steps}{{panic(e)}}
}}
"""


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
            pair = row[0] in {r[0] for r in rows if r[2] == "1"}
            value = "v[" + row[2] + "]" if pair else "v"
            eps = 2.0 ** (-23 if row[1] == "f32" else -52)
            bound = float(row[6]) * eps * abs(float(row[4]))
            cases.append(
                f"{{v,e:={pkg}.{fn}({argtext}); check(float64({value}),e,{row[4]},{bound!r})}}"
            )
    assert (len(seen["s"]), len(seen["c"])) == (80, 42)
    source = (
        """package main
import("math"; "fmt"
s "ricemath.com/stability"
c "ricemath.com/stability/cgo")
func check(y float64,e error,o,b float64){
if e!=nil||math.IsNaN(y)||math.IsInf(y,0)||math.Abs(y-o)>b{panic(fmt.Sprint(y,e,o,b))}}
func main(){
"""
        + "\n".join(cases)
        + "\n".join(starmap(go_errors, (
            ("float64", "", "math.MaxFloat64"), ("float32", "F32", "math.MaxFloat32")
        )))
        + """
fmt.Println("Go/cgo fresh oracle replay and reachable payloads PASS")
}
"""
    )
    folder = ROOT / "target/sverif"
    folder.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=folder) as tmp:
        path = Path(tmp) / "main.go"
        path.write_text(source)
        asyncio.run(run_program(
            ["go", "run", "-tags", "ricemath_capi", str(path)], cwd=ROOT / "go",
            env={"GOPROXY": "off", "GOTOOLCHAIN": "local", "GOWORK": "off", "GOFLAGS": "-p=2"},
        ))


def bindings() -> None:
    """Run fresh binding verification; report absent optional tools explicitly."""
    rows = binding_rows()
    native_bindings(rows)
    asyncio.run(run_program(
        ["node", "--input-type=module", "-e", NODE_REPLAY,
         (ROOT / "wasm/js/stability.js").as_uri(),
         str(ROOT / "target/wasm/ricemath_stability_wasm.wasm")],
        data=json.dumps(rows).encode(),
    ))
    go_bindings(rows)


if __name__ == "__main__":
    if "--bindings" in sys.argv:
        bindings()
    else:
        main()
