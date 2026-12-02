"""Generate fixtures of the stability functions and the inverse alignment chart (mpmath, numpy)."""

from __future__ import annotations

import argparse
import datetime as dt
import math
import pathlib
import sys

import mpmath as mp
import numpy as np

ROOT = pathlib.Path(__file__).resolve().parents[2]
BRACED = [(0.55, 0.1), (0.6, 1.0), (0.7, 2.0), (0.8, 5.0), (0.9, 10.0), (0.95, 0.5)]
SWAY = [(1.1, 0.1), (1.3, 1.0), (1.7, 2.0), (2.0, 5.0), (2.5, 10.0), (3.0, 0.5)]
PS = [0.0, 0.01, 0.25, 1.0, 2.0457, 3.99]


def ct_of(x):
    return x * mp.cos(x) / mp.sin(x)


def braced_o(k, gb):
    x = mp.pi / k
    c = ct_of(x)
    return ((1 - 2 * mp.tan(x / 2) / x - gb / 2 * (1 - c))
            / (gb / 4 * x**2 + (1 - c) / 2))


def sway_o(k, gb):
    x = mp.pi / k
    c = ct_of(x)
    return (36 + 6 * gb * c) / (gb * x**2 - 6 * c)


def braced_residual(ga, gb, k):
    x = mp.pi / k
    return (ga * gb / 4 * x**2 + (ga + gb) / 2 * (1 - ct_of(x))
            + 2 * mp.tan(x / 2) / x - 1)


def sway_residual(ga, gb, k):
    x = mp.pi / k
    return (ga * gb * x**2 - 36) / (6 * (ga + gb)) - ct_of(x)


def stab_o(p):
    if p == 0:
        return [mp.mpf(4), mp.mpf(2)]
    w = mp.pi * mp.sqrt(p)

    def f(v):
        return mp.sin(v) - v * mp.cos(v)
    den = 4 * mp.sin(w / 2) * f(w / 2)
    return [w * f(w) / den, w * (w - mp.sin(w)) / den]


def stab_shoot(p):
    """Route S: end moments of a unit end rotation, by shooting (linear in the two moments)."""
    k2 = mp.pi**2 * p

    def run(c1, c2, y1, dy0):
        sol = mp.odefun(lambda x, u: [u[1], -k2 * u[0] - (c1 * (1 - x) + c2 * x)],
                        0, [mp.mpf(0), dy0], tol=mp.mpf(10) ** -45, degree=40)
        return sol(1)
    base = run(0, 0, 0, 1)
    a = run(1, 0, 0, 0)
    b = run(0, 1, 0, 0)
    det = a[0] * b[1] - a[1] * b[0]
    c1 = (-base[0] * b[1] + base[1] * b[0]) / det
    c2 = (-a[0] * base[1] + a[1] * base[0]) / det
    return [c1, -c2]


def mirror_stab(p, dt_):
    f = dt_
    pi = f(np.pi)
    w = pi * np.sqrt(f(p))
    h = w / f(2)
    den = f(4) * np.sin(h) * (np.sin(h) - h * np.cos(h))
    return [w * (np.sin(w) - w * np.cos(w)) / den, w * (w - np.sin(w)) / den]


def mirror_g(kind, k, gb, dt_):
    f = dt_
    x = f(np.pi) / f(k)
    gb = f(gb)
    c = x * np.cos(x) / np.sin(x)
    if kind == "braced":
        return (f(1) - f(2) * np.tan(x / f(2)) / x - gb / f(2) * (f(1) - c)) / (
            gb / f(4) * x * x + (f(1) - c) / f(2))
    return (f(36) + f(6) * gb * c) / (gb * x * x - f(6) * c)


def row(name, case, args, idx, err, o, scale, k):
    return (f"{name}\t-\t{case}\t{','.join(map(repr, args))}\t{idx}\t{err}\t{o}\t{scale}\t{k}\t-")


def bound_k(got, expected, eps, scale):
    err = abs(float(got) - expected) / (eps * scale)
    return max(16.0, 2.0 ** math.ceil(math.log2(4.0 * err))) if err else 16.0


def generate(dtype, filename, date):
    eps = float(np.finfo(dtype).eps)
    lines = [f"# generator: tools/oracle/gen_alignment_inverse.py 1.0; python {sys.version.split()[0]}; "
             f"mpmath {mp.__version__}; numpy {np.__version__}; date {date}; precision 60 digits",
             f"# bound: |y-o| <= k eps scale; eps of {dtype.__name__}; k from float mirror",
             "function\tmethod\tcase\targs\tindex\terror\to\tscale\tk\tx"]
    for kind, cases, fn, resid in (("braced", BRACED, braced_o, braced_residual),
                                   ("sway", SWAY, sway_o, sway_residual)):
        name = f"g_for_k_{kind}"
        for n, (k, gb) in enumerate(cases):
            k, gb = float(dtype(k)), float(dtype(gb))
            ga = fn(mp.mpf(k), mp.mpf(gb))
            if ga <= 0:
                lines.append(row(name, f"{kind}{n}", [k, gb], 0, "InvalidInput:k", "nan", "nan", "nan"))
                continue
            assert abs(resid(ga, mp.mpf(gb), mp.mpf(k))) < mp.mpf(10) ** -40
            expected = float(ga)
            got = mirror_g(kind, k, gb, dtype)
            lines.append(row(name, f"{kind}{n}", [k, gb], 0, "-", repr(expected), repr(abs(expected)),
                             repr(bound_k(got, expected, eps, abs(expected)))))
    bad = [("g_for_k_braced", [1.0, 1.0]), ("g_for_k_braced", [0.5, 1.0]),
           ("g_for_k_braced", [0.7, 0.0]), ("g_for_k_sway", [1.0, 1.0]),
           ("g_for_k_sway", [math.nan, 1.0]), ("g_for_k_sway", [2.0, -1.0])]
    for n, (name, args) in enumerate(bad):
        which = "gb" if args[1] <= 0 else "k"
        lines.append(row(name, f"bad{n}", [float(dtype(a)) for a in args], 0,
                         f"InvalidInput:{which}", "nan", "nan", "nan"))
    for n, p in enumerate(PS):
        p = float(dtype(p))
        o = stab_o(mp.mpf(p))
        if n in (1, 3, 5):
            sh = stab_shoot(mp.mpf(p))
            assert all(abs(a - b) < mp.mpf(10) ** -30 * abs(b) for a, b in zip(sh, o, strict=True))
        got = mirror_stab(p, dtype) if p else [4.0, 2.0]
        for idx in (0, 1):
            expected = float(o[idx])
            lines.append(row("stability_functions", f"p{n}", [p], idx, "-", repr(expected),
                             repr(abs(expected)), repr(bound_k(got[idx], expected, eps, abs(expected)))))
    for n, p in enumerate([4.0, -0.5, math.nan]):
        lines.append(row("stability_functions", f"bad{n}", [p], 0, "InvalidInput:p", "nan", "nan", "nan"))
    (ROOT / "tests" / "data" / filename).write_text("\n".join(lines) + "\n", encoding="utf-8")


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    dt.date.fromisoformat(args.date)
    mp.mp.dps = 60
    generate(np.float64, "alignment_inverse.tsv", args.date)
    generate(np.float32, "alignment_inverse_f32.tsv", args.date)


if __name__ == "__main__":
    main()
