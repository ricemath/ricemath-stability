"""Write tests/fixtures/cases.tsv, cases_f32.tsv and MANIFEST.

Run from the repository root with the oracle Python (mpmath, numpy, scipy):
    nice -n 10 python -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD
"""

from __future__ import annotations

import argparse
import hashlib
import importlib
import math
import pathlib
import sys
import warnings

import mpmath as mp
import numpy as np
import scipy
from scipy import optimize

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
fo = importlib.import_module("formulas")
mi = importlib.import_module("mirror")

VERSION = "1.0"
ROOT = pathlib.Path(__file__).resolve().parents[2]
FIX = ROOT / "tests" / "fixtures"
SOURCES = ["tools/oracle/formulas.py", "tools/oracle/mirror.py", "tools/oracle/gen_fixtures.py"]
COLUMNS = ["function", "method", "case", "args", "index", "error", "o", "scale", "k", "x"]
AGREE = 1e-30


def pow2ceil(v: float) -> float:
    """Return the smallest power of two at least v (v > 0)."""
    return 2.0 ** math.ceil(math.log2(v))


def text(v: float) -> str:
    """Return the shortest round-trip text of a float64 value."""
    if math.isnan(v):
        return "nan"
    if math.isinf(v):
        return "inf" if v > 0 else "-inf"
    return repr(float(v))


def brent(fn: object, lo: float, hi: float) -> float | None:
    """Return scipy.optimize.brentq of fn on [lo, hi], or None when it fails."""
    try:
        return float(optimize.brentq(fn, lo, hi, xtol=1e-300, rtol=4 * np.finfo(float).eps,
                                     maxiter=500))
    except (ValueError, RuntimeError):
        return None


class Writer:
    """Collects the rows of one file and the measurements of its header."""

    def __init__(self, dtype: type) -> None:
        """Start an empty file for the type."""
        self.dtype = dtype
        self.m = mi.Mirror(dtype)
        self.eps = float(np.finfo(dtype).eps)
        self.big = float(np.finfo(dtype).max)
        self.rows: list[list[str]] = []
        self.worst: dict[str, float] = {}
        self.os_diff = 0.0
        self.os_rows = 0
        self.x_dropped = 0

    def r(self, v: float) -> float:
        """Round an input to the type (exact as float64)."""
        return float(self.dtype(v))

    def note_s(self, o: mp.mpf, s: mp.mpf, scale: float) -> None:
        """Compare route O with route S; stop when they differ by more than AGREE * scale."""
        d = float(abs(o - s)) / scale
        self.os_diff = max(self.os_diff, d)
        self.os_rows += 1
        if not d <= AGREE:
            msg = f"routes O and S differ: {o} {s} (relative {d:.3e})"
            raise ValueError(msg)

    def value(self, key: tuple, args: list[float], o: mp.mpf, mirror: object,
              *routes: float | mp.mpf | None) -> None:
        """Add one value row (or a NotFinite row when o overflows the type).

        key = (function, method, case, index). The scale is |o| (1 for o = 0). Route X is kept
        when |x - o| <= 1e-6 (scale + |o|). routes = (x, s): the optional routes X and S.
        """
        x, s = (*routes, None, None)[:2]
        function, method, case, index = key
        of = float(o) if abs(o) < mp.mpf(10) ** 300 else math.inf
        if not abs(of) <= self.big:
            if mirror is not None:
                msg = f"mirror finite but oracle not: {key} {args}"
                raise ValueError(msg)
            self.error_row(key[:3], args, "NotFinite")
            return
        if mirror is None:
            msg = f"mirror not finite: {key} {args} o={of}"
            raise ValueError(msg)
        scale = abs(of) if of != 0 else 1.0
        if s is not None:
            self.note_s(o, s, scale)
        err = abs(float(mirror) - of) / (self.eps * scale)
        tag = f"{function} {method}"
        self.worst[tag] = max(self.worst.get(tag, 0.0), err)
        k = max(16.0, pow2ceil(4 * err)) if err > 0 else 16.0
        xs = "-"
        if x is not None and math.isfinite(x):
            if abs(x - of) <= 1e-6 * (scale + abs(of)):
                xs = text(x)
            else:
                self.x_dropped += 1
        self.rows.append([function, method, case, ",".join(text(a) for a in args), str(index),
                          "-", text(of), text(scale), text(k), xs])

    def error_row(self, key: tuple, args: list[float], error: str) -> None:
        """Add one error row; key = (function, method, case)."""
        function, method, case = key
        self.rows.append([function, method, case, ",".join(text(a) for a in args), "0", error,
                          "nan", "nan", "nan", "-"])

    def errors(self, function: str, bad: list[tuple[list[float], str]]) -> None:
        """Add the input error rows of a function: (args, argument name)."""
        for i, (args, name) in enumerate(bad):
            self.error_row((function, "-", f"bad{i}_{name}"), [self.r(a) for a in args],
                           f"InvalidInput:{name}")


def mpa(args: list[float]) -> list[mp.mpf]:
    """Return the exact mpmath values of the inputs."""
    return [fo.mpf(a) for a in args]


# ---- Euler and secant (seed) ---------------------------------------------------------------


def gen_euler(w: Writer) -> None:
    """Rows of euler_load, euler_stress, euler_slenderness."""
    for i, raw in enumerate([(200e9, 8e-6, 4.0), (2e5, 1e7, 4000.0), (70e3, 3.3e5, 1500.0),
                             (1.0, 1.0, 1.0), (3e4, 2.5e9, 12000.0), (1e-20, 1e-20, 1e-10),
                             (1e30, 1e30, 1.0), (210e9, 1.2e-9, 0.05)]):
        args = [w.r(a) for a in raw]
        m = mpa(args)
        o = fo.euler_load(*m)
        x = float(np.pi**2 * args[0] * args[1] / args[2] ** 2)
        w.value(("euler_load", "-", f"p{i}", 0), args, o, w.m.euler_load(*args), x,
                fo.euler_load_s(*m))
    w.errors("euler_load", [([0.0, 1.0, 1.0], "e"), ([1.0, math.nan, 1.0], "i"),
                            ([1.0, 1.0, -1.0], "l_eff"), ([math.inf, 1.0, 1.0], "e")])
    n = 0
    for e0 in [2e5, 200e9, 1.0]:
        for lam in [0.5, 10.0, 50.0, 100.0, 200.0, 1e3, 1e6]:
            args = [w.r(e0), w.r(lam)]
            m = mpa(args)
            o = fo.euler_load(m[0], 1, m[1])
            w.value(("euler_stress", "-", f"s{n}", 0), args, o, w.m.euler_stress(*args),
                    float(np.pi**2 * args[0] / args[1] ** 2), fo.euler_load_s(m[0], 1, m[1]))
            n += 1
    args = [w.r(1e30), w.r(1e-5)]
    w.value(("euler_stress", "-", "overflow", 0), args, fo.euler_load(fo.mpf(args[0]), 1,
            fo.mpf(args[1])), w.m.euler_stress(*args))
    w.errors("euler_stress", [([0.0, 1.0], "e"), ([1.0, math.inf], "slenderness"),
                              ([1.0, -2.0], "slenderness")])
    for i, raw in enumerate([(2e5, 250.0), (2e5, 1.0), (200e9, 355e6), (1.0, 1e-30),
                             (7e4, 2.4e2), (1e38, 1e-38)]):
        args = [w.r(a) for a in raw]
        m = mpa(args)
        o = fo.euler_slenderness(*m)
        s = fo.euler_slenderness_s(*m) if o < mp.mpf(10) ** 30 else None
        w.value(("euler_slenderness", "-", f"l{i}", 0), args, o, w.m.euler_slenderness(*args),
                float(np.pi * np.sqrt(args[0] / args[1])), s)
    w.errors("euler_slenderness", [([0.0, 1.0], "e"), ([1.0, 0.0], "stress"),
                                   ([1.0, math.nan], "stress")])


def gen_secant(w: Writer) -> None:
    """Rows of secant_max_stress and secant_yield_stress."""
    e0 = 2e5
    n = 0
    for lam in [20.0, 80.0, 150.0, 300.0]:
        se = math.pi**2 * e0 / lam**2
        for frac in [0.0, 0.1, 0.5, 0.9, 0.99, 0.9999]:
            for ecc in [0.0, 0.05, 0.3, 1.0]:
                args = [w.r(frac * se), w.r(e0), w.r(lam), w.r(ecc)]
                m = mpa(args)
                o = fo.secant_max(*m)
                u = args[2] / 2 * math.sqrt(args[0] / args[1])
                x = args[0] * (1 + args[3] / math.cos(u))
                w.value(("secant_max_stress", "-", f"m{n}", 0), args, o, w.m.secant_max(*args),
                        x, fo.secant_max_s(*m))
                n += 1
    se = math.pi**2 * e0 / 80.0**2
    w.errors("secant_max_stress", [([1.01 * se, e0, 80.0, 0.1], "sigma"),
                                   ([-1.0, e0, 80.0, 0.1], "sigma"),
                                   ([1.0, 0.0, 80.0, 0.1], "e"),
                                   ([1.0, e0, math.nan, 0.1], "slenderness"),
                                   ([1.0, e0, 80.0, -0.1], "ecc")])
    n = 0
    for sy in [250.0, 355.0]:
        for lam in [10.0, 50.0, 89.0, 120.0, 200.0, 400.0]:
            for ecc in [1e-6, 0.01, 0.1, 0.5, 2.0]:
                args = [w.r(sy), w.r(e0), w.r(lam), w.r(ecc)]
                m = mpa(args)
                o = fo.secant_yield(*m)
                se = math.pi**2 * args[1] / args[2] ** 2
                hi = min(args[0], se) * (1 - 1e-12)

                def fx(s: float, a: list[float] = args) -> float:
                    return s * (1 + a[3] / math.cos(a[2] / 2 * math.sqrt(s / a[1]))) - a[0]
                w.value(("secant_yield_stress", "-", f"y{n}", 0), args, o,
                        w.m.secant_yield(*args), brent(fx, 0.0, hi),
                        fo.secant_yield_s(*m, o))
                n += 1
    w.errors("secant_yield_stress", [([250.0, e0, 80.0, 0.0], "ecc"),
                                     ([0.0, e0, 80.0, 0.1], "yield_stress"),
                                     ([250.0, -1.0, 80.0, 0.1], "e"),
                                     ([250.0, e0, 0.0, 0.1], "slenderness")])


# ---- Johnson and Rankine-Gordon ------------------------------------------------------------


def gen_johnson(w: Writer) -> None:
    """Rows of johnson_transition, johnson_stress, rankine_stress."""
    for i, raw in enumerate([(250.0, 2e5), (355.0, 2.1e5), (1.0, 1.0), (1e-30, 1e30),
                             (240e6, 70e9), (1e-38, 1e38)]):
        args = [w.r(a) for a in raw]
        m = mpa(args)
        o = fo.johnson_transition(*m)
        s = fo.johnson_tangency(*m)[1] if o < mp.mpf(10) ** 30 else None
        w.value(("johnson_transition", "-", f"t{i}", 0), args, o,
                w.m.johnson_transition(*args), float(np.pi * np.sqrt(2 * args[1] / args[0])), s)
    w.errors("johnson_transition", [([0.0, 2e5], "yield_stress"), ([250.0, math.nan], "e")])
    sets = [(250.0, 2e5, [0.0, 10.0, 60.0, 125.0, 125.66370614359172, 126.0, 200.0, 1e4]),
            (355.0, 2.1e5, [0.0, 40.0, 107.3, 107.9, 300.0]), (1.0, 1.0, [0.5, 2.0, 5.0])]
    n = 0
    for sy, e0, lams in sets:
        for lam in lams:
            args = [w.r(sy), w.r(e0), w.r(lam)]
            m = mpa(args)
            sy_, e_, lam_ = args
            lt = math.pi * math.sqrt(2 * e_ / sy_)
            xj = sy_ - sy_**2 / (4 * math.pi**2 * e_) * lam_**2 if lam_ <= lt else (
                math.pi**2 * e_ / lam_**2)
            w.value(("johnson_stress", "-", f"j{n}", 0), args, fo.johnson(*m),
                    w.m.johnson(*args), xj, fo.johnson_s(*m))
            xr = sy_ / (1 + sy_ * lam_**2 / (math.pi**2 * e_))
            w.value(("rankine_stress", "-", f"r{n}", 0), args, fo.rankine(*m),
                    w.m.rankine(*args), xr, fo.rankine_s(*m))
            n += 1
    for f in ("johnson_stress", "rankine_stress"):
        w.errors(f, [([250.0, 2e5, -1.0], "slenderness"), ([math.nan, 2e5, 50.0], "yield_stress"),
                     ([250.0, 0.0, 50.0], "e")])


# ---- alignment chart -----------------------------------------------------------------------


def chart_braced(x: float, ga: float, gb: float) -> float:
    """Return the braced chart equation as printed (with its poles), float64."""
    return (ga * gb / 4 * x * x + (ga + gb) / 2 * (1 - x / math.tan(x))
            + 2 * math.tan(x / 2) / x - 1)


def chart_sway(x: float, ga: float, gb: float) -> float:
    """Return the sway chart equation as printed (with its pole), float64."""
    return (ga * gb * x * x - 36) / (6 * (ga + gb)) - x / math.tan(x)


def gen_alignment(w: Writer) -> None:
    """Rows of k_braced and k_sway."""
    gs = [1e-6, 0.1, 0.5, 1.0, 2.0, 5.0, 10.0, 1e6]
    n = 0
    for i, ga in enumerate(gs):
        for gb in gs[i:]:
            args = [w.r(ga), w.r(gb)]
            m = mpa(args)
            o = fo.k_braced(*m)
            xb = brent(lambda x, a=args: chart_braced(x, *a), math.pi + 1e-9,
                       2 * math.pi - 1e-9)
            w.value(("k_braced", "-", f"b{n}", 0), args, o, w.m.k_braced(*args),
                    math.pi / xb if xb else None, fo.k_braced_s(*m))
            o = fo.k_sway(*m)
            xs = brent(lambda x, a=args: chart_sway(x, *a), 1e-12, math.pi - 1e-9)
            w.value(("k_sway", "-", f"s{n}", 0), args, o, w.m.k_sway(*args),
                    math.pi / xs if xs else None, fo.k_sway_s(*m))
            n += 1
    for f in ("k_braced", "k_sway"):
        w.errors(f, [([0.0, 1.0], "ga"), ([1.0, math.inf], "gb"), ([math.nan, 1.0], "ga"),
                     ([1.0, -2.0], "gb")])


# ---- torsional and flexural-torsional ------------------------------------------------------


def gen_torsional(w: Writer) -> None:
    """Rows of torsional_load, flexural_torsional_symmetric, flexural_torsional_load."""
    for i, raw in enumerate([(2e5, 7.7e4, 1.6e5, 1.3e11, 3000.0, 120.0),
                             (2e5, 7.7e4, 1.6e5, 0.0, 3000.0, 120.0),
                             (2e5, 7.7e4, 5e4, 2e12, 8000.0, 150.0),
                             (210e9, 81e9, 2e-7, 1.5e-8, 4.0, 0.08),
                             (1.0, 1.0, 1.0, 1.0, 1.0, 1.0),
                             (2e5, 7.7e4, 1e3, 5e13, 500.0, 40.0)]):
        args = [w.r(a) for a in raw]
        m = mpa(args)
        e, g, j, cw, lz, r0 = args
        x = (g * j + math.pi**2 * e * cw / lz**2) / r0**2
        w.value(("torsional_load", "-", f"z{i}", 0), args, fo.torsional(*m),
                w.m.torsional(*args), x, fo.torsional_s(*m))
    w.errors("torsional_load", [([2e5, 7.7e4, 0.0, 1.0, 1.0, 1.0], "j"),
                                ([2e5, 7.7e4, 1.0, -1.0, 1.0, 1.0], "cw"),
                                ([2e5, 7.7e4, 1.0, 1.0, math.inf, 1.0], "l_z"),
                                ([2e5, 7.7e4, 1.0, 1.0, 1.0, 0.0], "r0")])
    for i, raw in enumerate([(1e6, 2e6, 0.6), (1e6, 1e6, 1.0), (1e6, 1e6, 0.999999),
                             (3e5, 9e6, 0.2), (1.0, 1.0, 1e-6), (5e20, 7e20, 0.5),
                             (4e6, 2.5e5, 0.85)]):
        args = [w.r(a) for a in raw]
        m = mpa(args)
        py, pz, h = args
        rts = np.roots([h, -(py + pz), py * pz])
        x = float(min(r.real for r in rts))
        w.value(("flexural_torsional_symmetric", "-", f"q{i}", 0), args, fo.ft_symmetric(*m),
                w.m.ft_symmetric(*args), x, fo.ft_symmetric_s(*m))
    w.errors("flexural_torsional_symmetric", [([1.0, 1.0, 0.0], "h"), ([1.0, 1.0, 1.5], "h"),
                                              ([-1.0, 1.0, 0.5], "py"),
                                              ([1.0, math.nan, 0.5], "pz")])
    for i, raw in enumerate([(3e6, 1e6, 2e6, 20.0, 30.0, 80.0), (1e6, 1e6, 1e6, 10.0, 10.0, 50.0),
                             (2e6, 5e6, 1e6, 0.0, 40.0, 90.0), (2e6, 5e6, 1e6, 0.0, 0.0, 90.0),
                             (4e6, 1.5e6, 9e5, -35.0, 12.0, 60.0),
                             (1.0, 2.0, 3.0, 0.5, 0.5, 1.0), (1e6, 1e6, 1e6, 49.0, 0.0, 50.0)]):
        args = [w.r(a) for a in raw]
        m = mpa(args)
        px, py, pz, x0, y0, r0 = args
        coef = np.polynomial.polynomial.polyfromroots([px, py, pz]) * r0**2
        coef[2:] -= x0**2 * np.array([-py, 1.0])
        coef[2:] -= y0**2 * np.array([-px, 1.0])
        rts = np.polynomial.polynomial.polyroots(coef)
        real = [r.real for r in rts if abs(r.imag) <= 1e-9 * abs(r) and r.real > 0]
        x = float(min(real)) if real else None
        w.value(("flexural_torsional_load", "-", f"c{i}", 0), args, fo.ft_general(*m),
                w.m.ft_general(*args), x, fo.ft_general_s(*m))
    w.errors("flexural_torsional_load", [([1.0, 1.0, 1.0, 3.0, 4.0, 4.9], "r0"),
                                         ([0.0, 1.0, 1.0, 0.0, 0.0, 1.0], "px"),
                                         ([1.0, 1.0, 1.0, math.nan, 0.0, 1.0], "x0"),
                                         ([1.0, 1.0, 1.0, 0.0, 0.0, -1.0], "r0")])


# ---- lateral-torsional buckling ------------------------------------------------------------


def gen_ltb(w: Writer) -> None:
    """Rows of ltb_moment and ltb_length."""
    sec = [(2.1e5, 8.1e4, 6.04e6, 2.01e5, 1.26e11), (2.1e5, 8.1e4, 1.3e5, 4.0e5, 0.0),
           (210e9, 81e9, 6.04e-6, 2.01e-7, 1.26e-7), (2e5, 7.7e4, 3.9e7, 1.6e6, 4.4e12)]
    n = 0
    for s0 in sec:
        for l0 in [1000.0, 3000.0, 6000.0, 15000.0]:
            ll = l0 / 1000.0 if s0[0] > 1e9 else l0
            for k0, kw0 in [(1.0, 1.0), (0.5, 0.5), (1.0, 0.5), (0.7, 1.0)]:
                args = [w.r(a) for a in (*s0, ll, k0, kw0)]
                m = mpa(args)
                e, g, iy, j, cw, span, k, kw = args
                x = math.pi / (k * span) * math.sqrt(e * iy * (g * j + math.pi**2 * e * cw
                                                                / (kw * span) ** 2))
                w.value(("ltb_moment", "-", f"m{n}", 0), args, fo.ltb(*m), w.m.ltb(*args), x,
                        fo.ltb_s(*m))
                n += 1
    w.errors("ltb_moment", [([2e5, 8e4, 1.0, 0.0, 1.0, 1.0, 1.0, 1.0], "j"),
                            ([2e5, 8e4, 1.0, 1.0, -1.0, 1.0, 1.0, 1.0], "cw"),
                            ([2e5, 8e4, 1.0, 1.0, 1.0, 1.0, 1.0, 0.0], "kw"),
                            ([2e5, 8e4, 1.0, 1.0, 1.0, math.nan, 1.0, 1.0], "l")])
    n = 0
    for s0 in sec:
        for l0 in [1000.0, 3000.0, 6000.0, 15000.0, 1e5]:
            ll = l0 / 1000.0 if s0[0] > 1e9 else l0
            mm = float(fo.ltb(*mpa(list(s0)), fo.mpf(ll), 1, 1))
            args = [w.r(a) for a in (*s0, mm)]
            m = mpa(args)

            def fx(lv: float, a: list[float] = args) -> float:
                e, g, iy, j, cw, mv = a
                return math.pi / lv * math.sqrt(e * iy * (g * j + math.pi**2 * e * cw
                                                          / lv**2)) / mv - 1.0
            o = fo.ltb_length(*m)
            w.value(("ltb_length", "-", f"l{n}", 0), args, o, w.m.ltb_length(*args),
                    brent(fx, float(o) / 100, float(o) * 100), fo.ltb_length_s(*m))
            n += 1
    w.errors("ltb_length", [([2e5, 8e4, 1.0, 1.0, 1.0, 0.0], "m"),
                            ([2e5, 8e4, -1.0, 1.0, 1.0, 1.0], "iy")])


# ---- plates --------------------------------------------------------------------------------


def near_tie(alpha: mp.mpf, m: int, phi: mp.mpf | None) -> bool:
    """Return True when the k of m and of a neighbour differ by less than 1e-6 (no m row)."""
    def kk(q: int) -> mp.mpf:
        if q < 1:
            return mp.inf
        mu = (q / alpha) ** 2
        if phi is None:
            return (q / alpha + alpha / q) ** 2
        return (mu + 1) ** 2 / (mu + phi) if mu + phi > 0 else mp.inf
    k = kk(m)
    return any(abs(kk(q) - k) <= mp.mpf("1e-6") * k for q in (m - 1, m + 1))


def gen_plate(w: Writer) -> None:
    """Rows of plate_k_compression."""
    for i, a0 in enumerate([0.1, 0.5, 1.0, 1.2, math.sqrt(2.0), 1.5, 2.0, math.sqrt(6.0), 3.7,
                            10.0, 1000.5, 1e6, 1e-20]):
        args = [w.r(a0)]
        al = fo.mpf(args[0])
        k, m = fo.plate_k(al)
        ks, ms = fo.plate_k_s(al)
        mir = w.m.plate_k(*args)
        ms_ = np.arange(1, int(args[0]) + 3, dtype=float)
        xk = float(np.min((ms_ / args[0] + args[0] / ms_) ** 2)) if args[0] < 1e7 else None
        w.value(("plate_k_compression", "-", f"a{i}", 0), args, k,
                None if mir is None else mir[0], xk, ks)
        if mir is not None and not near_tie(al, m, None):
            if ms != m:
                msg = f"plate m routes differ {m} {ms}"
                raise ValueError(msg)
            w.value(("plate_k_compression", "-", f"a{i}", 1), args, mp.mpf(m), mir[1], float(m))
    w.errors("plate_k_compression", [([0.0], "alpha"), ([math.nan], "alpha"), ([-1.0], "alpha")])


def x_biaxial(alpha: float, phi: float) -> float:
    """Return route X of plate_k_biaxial: a float64 search over m = 1 to 59 and n = 1 to 4."""
    best = math.inf
    for mq in range(1, 60):
        for nq in range(1, 5):
            den = mq * mq / alpha**2 + phi * nq * nq
            if den > 0:
                best = min(best, (mq * mq / alpha**2 + nq * nq) ** 2 / den)
    return best


def gen_plate_biaxial(w: Writer) -> None:
    """Rows of plate_k_biaxial."""
    n = 0
    for a0 in [0.5, 1.0, 1.5, 3.0, 7.5]:
        for ph in [-1.0, -0.25, 0.0, 0.3, 0.5, 1.0, 2.0]:
            args = [w.r(a0), w.r(ph)]
            al, phm = mpa(args)
            k, m = fo.plate_biaxial(al, phm)
            ks, _, ns = fo.plate_biaxial_s(al, phm)
            if ns != 1:
                msg = f"plate biaxial: n = {ns} is smaller for {args}"
                raise ValueError(msg)
            mir = w.m.plate_biaxial(*args)
            w.value(("plate_k_biaxial", "-", f"b{n}", 0), args, k, mir[0], x_biaxial(*args), ks)
            if not near_tie(al, m, phm):
                w.value(("plate_k_biaxial", "-", f"b{n}", 1), args, mp.mpf(m), mir[1], float(m))
            n += 1
    w.errors("plate_k_biaxial", [([1.0, 2.5], "phi"), ([0.0, 0.0], "alpha"),
                                 ([1.0, math.nan], "phi")])


def gen_plate_stress(w: Writer) -> None:
    """Rows of plate_critical_stress."""
    for i, raw in enumerate([(4.0, 2e5, 0.3, 10.0, 300.0), (4.0, 210e9, 0.3, 0.01, 0.3),
                             (0.425, 7e4, 0.33, 2.0, 60.0), (6.97, 2e5, 0.0, 5.0, 100.0),
                             (4.0, 2e5, -0.5, 1.0, 10.0), (4.0, 2e5, 0.5, 1.0, 10.0),
                             (4.0, 2e5, 0.4999, 1.0, 10.0), (5.35, 2e5, 0.3, 1e-3, 1e5)]):
        args = [w.r(a) for a in raw]
        m = mpa(args)
        k, e, nu, t, b = args
        x = k * math.pi**2 * e / (12 * (1 - nu**2)) * (t / b) ** 2
        w.value(("plate_critical_stress", "-", f"s{i}", 0), args, fo.plate_stress(*m),
                w.m.plate_stress(*args), x, fo.plate_stress_s(*m))
    w.errors("plate_critical_stress", [([4.0, 2e5, -1.0, 1.0, 1.0], "nu"),
                                       ([4.0, 2e5, 0.6, 1.0, 1.0], "nu"),
                                       ([4.0, 2e5, 0.3, 0.0, 1.0], "t"),
                                       ([-4.0, 2e5, 0.3, 1.0, 1.0], "k")])


# ---- beam-columns --------------------------------------------------------------------------


def gen_beamcolumn(w: Writer) -> None:
    """Rows of the three amplification functions."""
    ps = [0.0, 1e-12, 1e-6, 0.01, 0.1, 0.3, 0.5, 0.7, 0.9, 0.99, 0.999]
    for i, p0 in enumerate(ps):
        args = [w.r(p0)]
        m = mpa(args)
        u = math.pi / 2 * math.sqrt(args[0])
        xu = 2 * (1 / math.cos(u) - 1) / u**2 if u > 0 else 1.0
        w.value(("amplification_uniform_load", "-", f"u{i}", 0), args, fo.amp_uniform(*m),
                w.m.amp_uniform(*args), xu, fo.amp_uniform_s(*m))
        xp = math.tan(u) / u if u > 0 else 1.0
        w.value(("amplification_point_load", "-", f"p{i}", 0), args, fo.amp_point(*m),
                w.m.amp_point(*args), xp, fo.amp_point_s(*m))
    for f in ("amplification_uniform_load", "amplification_point_load"):
        w.errors(f, [([1.0], "p"), ([-0.1], "p"), ([math.nan], "p")])
    n = 0
    for p0 in [0.0, 1e-6, 0.05, 0.2, 0.5, 0.8, 0.95, 0.999]:
        for b0 in [-1.0, -0.5, 0.0, 0.3, 0.5, 0.9, 1.0]:
            args = [w.r(p0), w.r(b0)]
            m = mpa(args)
            th = math.pi * math.sqrt(args[0])
            bt = args[1]
            xe = (math.sqrt(bt * bt - 2 * bt * math.cos(th) + 1) / math.sin(th)
                  if bt > math.cos(th) else 1.0)
            w.value(("amplification_end_moments", "-", f"e{n}", 0), args, fo.amp_end(*m),
                    w.m.amp_end(*args), xe, fo.amp_end_s(*m))
            n += 1
    w.errors("amplification_end_moments", [([0.5, 1.5], "beta"), ([1.0, 0.5], "p"),
                                           ([0.5, math.nan], "beta")])


# ---- files ---------------------------------------------------------------------------------


def write_file(w: Writer, path: pathlib.Path, date: str) -> None:
    """Write one fixture file with its header."""
    name = "f64" if w.dtype is np.float64 else "f32"
    worst = ", ".join(f"{k} {v:.2f}" for k, v in sorted(w.worst.items()))
    head = [
        (f"# generator: tools/oracle/gen_fixtures.py {VERSION}; python {sys.version.split()[0]}; "
         f"mpmath {mp.__version__}; numpy {np.__version__}; scipy {scipy.__version__}; "
         f"date {date}"),
        (f"# file: {name} values of every function of the plan; {len(w.rows)} rows; inputs "
         f"rounded to {name}"),
        ("# columns: function method case args index error o scale k x. args: the comma list "
         "of the inputs of the row, in the order of the signature. index: the component of the "
         "result (0 for a scalar result)."),
        (f"# error: '-' or the Error variant (InvalidInput:<name>, NotFinite). o: route O, mpmath "
         f"{mp.__version__} at {fo.DPS} digits, as the nearest float64. scale: |o| (1 for 0)."),
        ("# check: |y - o| <= k * eps * scale (eps of the type). k: the smallest power of two "
         ">= 4 * (error of the float mirror tools/oracle/mirror.py in units of eps * scale), at "
         "least 16."),
        ("# x (route X): numpy float64, scipy.optimize.brentq or numpy polynomial roots; check "
         "|y - x| <= k * eps * scale + |x - o|; '-': none or dropped (|x - o| > 1e-6 of "
         "scale + |o|)"),
        (f"# largest difference of routes O and S (units of scale): {w.os_diff:.2e} over "
         f"{w.os_rows} values"),
        f"# largest error of the float mirror per function and method (eps * scale): {worst}",
        f"# x values dropped: {w.x_dropped}",
    ]
    lines = [*head, "\t".join(COLUMNS), *("\t".join(r) for r in w.rows)]
    path.write_text("\n".join(lines) + "\n", encoding="utf-8")


def main() -> None:
    """Run the generator."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    warnings.simplefilter("ignore", RuntimeWarning)
    FIX.mkdir(parents=True, exist_ok=True)
    files = []
    for dtype, fname in [(np.float64, "cases.tsv"), (np.float32, "cases_f32.tsv")]:
        w = Writer(dtype)
        for part in (gen_euler, gen_secant, gen_johnson, gen_alignment, gen_torsional, gen_ltb,
                     gen_plate, gen_plate_biaxial, gen_plate_stress, gen_beamcolumn):
            part(w)
        path = FIX / fname
        write_file(w, path, args.date)
        files.append((path, len(w.rows)))
        print(f"{fname}: {len(w.rows)} rows; O-S {w.os_diff:.2e}; x dropped {w.x_dropped}")
    manifest = [("# sha256 of each fixture file and of the generator sources; rows = data rows "
                 "(0 for a source file). Written by tools/oracle/gen_fixtures.py; checked by "
                 "tools/check_fixtures.py.")]
    for path, rows in files:
        digest = hashlib.sha256(path.read_bytes()).hexdigest()
        manifest.append(f"{digest}  {rows}  {path.relative_to(ROOT)}")
    for rel in SOURCES:
        digest = hashlib.sha256((ROOT / rel).read_bytes()).hexdigest()
        manifest.append(f"{digest}  0  {rel}")
    (FIX / "MANIFEST").write_text("\n".join(manifest) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
