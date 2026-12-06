"""SVERIF fresh points: inputs that are not in tests/fixtures/, with oracle values.

Run from the repository root:  python3 -I tools/sverif/fresh_points.py [--upstream-src PATH]

The oracle is tools/oracle/formulas.py (mpmath, route O); route X is numpy float64 closed
forms where one exists, else '-'. No value of the crate is used. Inputs are drawn by rule
(main range, near a range end, each side of a regime change), rounded to the type of the
row, and dropped or nudged when they equal a fixture row after rounding.
Output: tests/sverif/generated/fresh_points.tsv. Columns: function prec index args o x k.
k is the largest bound factor that the fixture file of the type holds for the function.
"""

from __future__ import annotations

import datetime as dt
import importlib
import math
import struct
import sys
from pathlib import Path
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from collections.abc import Callable

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools" / "oracle"))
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
    if name == "euler_stress":
        return [mp.pi**2 * m[0] / m[1] ** 2]
    if name == "plate_k_compression":
        k, mode = F.plate_k(*m)
        return [k, mp.mpf(mode)]
    if name == "plate_k_biaxial":
        k, mode = F.plate_biaxial(*m)
        return [k, mp.mpf(mode)]
    return [one[name](*m)]


def route_x(name: str, a: tuple) -> object:
    """Return the numpy float64 value of route X, or None."""
    pi = np.pi
    v = tuple(np.float64(t) for t in a)
    if name == "euler_load":
        return pi**2 * v[0] * v[1] / v[2] ** 2
    if name == "euler_stress":
        return pi**2 * v[0] / v[1] ** 2
    if name == "euler_slenderness":
        return pi * np.sqrt(v[0] / v[1])
    if name == "johnson_transition":
        return pi * np.sqrt(2 * v[1] / v[0])
    if name == "rankine_stress":
        return v[0] / (1 + v[0] * v[2] ** 2 / (pi**2 * v[1]))
    if name == "torsional_load":
        return (v[1] * v[2] + pi**2 * v[0] * v[3] / v[4] ** 2) / v[5] ** 2
    if name == "ltb_moment":
        inner = v[1] * v[3] + pi**2 * v[0] * v[4] / (v[7] * v[5]) ** 2
        return pi / (v[6] * v[5]) * np.sqrt(v[0] * v[2] * inner)
    if name == "plate_critical_stress":
        return v[0] * pi**2 * v[1] / (12 * (1 - v[2] ** 2)) * (v[3] / v[4]) ** 2
    if name == "secant_max_stress":
        u = v[2] / 2 * np.sqrt(v[0] / v[1])
        return v[0] * (1 + v[3] / np.cos(u))
    return None


def point_rows(name: str, a: tuple, prec: str, k: float) -> list[str]:
    """Return the tsv rows of one function at one rounded input."""
    x = route_x(name, a)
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
    rows: list[str] = []
    for name, plist in points().items():
        for prec, rnd, seen, ks in (("f64", float, seen64, k64), ("f32", r32, seen32, k32)):
            for raw in plist:
                a = tuple(rnd(v) for v in raw)
                while (name, a) in seen:
                    a = tuple(rnd(v * 1.0009765625) for v in a)
                rows.extend(point_rows(name, a, prec, ks[name]))
    today = dt.datetime.now(tz=dt.timezone.utc).date().isoformat()
    head = (f"# generator: tools/sverif/fresh_points.py {today} "
            f"mpmath {mp.__version__} upstream {upstream}\n"
            "# columns: function prec index args o x k; check |y - o| <= k * eps * |o|; "
            "x: route X numpy float64 or -\n"
            "function\tprec\tindex\targs\to\tx\tk\n")
    out = ROOT / "tests" / "sverif" / "generated" / "fresh_points.tsv"
    out.write_text(head + "\n".join(rows) + "\n")
    print(f"{len(rows)} rows")


if __name__ == "__main__":
    main()
