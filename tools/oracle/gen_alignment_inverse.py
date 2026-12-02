"""Generate fixtures of the stability functions and the inverse alignment chart."""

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
TINY = mp.mpf(10) ** -40


def ct_of(x: mp.mpf) -> mp.mpf:
    """Return x cos x / sin x."""
    return x * mp.cos(x) / mp.sin(x)


def braced_o(k: mp.mpf, gb: mp.mpf) -> mp.mpf:
    """Route O: ga of the braced chart for k and gb."""
    x = mp.pi / k
    c = ct_of(x)
    return (1 - 2 * mp.tan(x / 2) / x - gb / 2 * (1 - c)) / (gb / 4 * x**2 + (1 - c) / 2)


def sway_o(k: mp.mpf, gb: mp.mpf) -> mp.mpf:
    """Route O: ga of the sway chart for k and gb."""
    x = mp.pi / k
    c = ct_of(x)
    return (36 + 6 * gb * c) / (gb * x**2 - 6 * c)


def braced_residual(ga: mp.mpf, gb: mp.mpf, k: mp.mpf) -> mp.mpf:
    """Route S: the braced chart equation at ga, gb, k."""
    x = mp.pi / k
    return (ga * gb / 4 * x**2 + (ga + gb) / 2 * (1 - ct_of(x))
            + 2 * mp.tan(x / 2) / x - 1)


def sway_residual(ga: mp.mpf, gb: mp.mpf, k: mp.mpf) -> mp.mpf:
    """Route S: the sway chart equation at ga, gb, k."""
    x = mp.pi / k
    return (ga * gb * x**2 - 36) / (6 * (ga + gb)) - ct_of(x)


def stab_o(p: mp.mpf) -> list[mp.mpf]:
    """Route O: the stability functions s and s c."""
    if p == 0:
        return [mp.mpf(4), mp.mpf(2)]
    w = mp.pi * mp.sqrt(p)
    h = w / 2
    den = 4 * mp.sin(h) * (mp.sin(h) - h * mp.cos(h))
    return [w * (mp.sin(w) - w * mp.cos(w)) / den, w * (w - mp.sin(w)) / den]


def stab_shoot(p: mp.mpf) -> list[mp.mpf]:
    """Route S: end moments of a unit end rotation by shooting (linear in the moments)."""
    k2 = mp.pi**2 * p
    tol = mp.mpf(10) ** -45

    def run(c1: int, c2: int, dy0: int) -> list[mp.mpf]:
        sol = mp.odefun(lambda x, u: [u[1], -k2 * u[0] - (c1 * (1 - x) + c2 * x)],
                        0, [mp.mpf(0), mp.mpf(dy0)], tol=tol, degree=40)
        return sol(1)
    base, a, b = run(0, 0, 1), run(1, 0, 0), run(0, 1, 0)
    det = a[0] * b[1] - a[1] * b[0]
    c1 = (-base[0] * b[1] + base[1] * b[0]) / det
    c2 = (-a[0] * base[1] + a[1] * base[0]) / det
    return [c1, -c2]


def mirror_stab(p: float, f: type) -> list[float]:
    """Route X: the stability functions in numpy float arithmetic."""
    w = f(np.pi) * np.sqrt(f(p))
    h = w / f(2)
    den = f(4) * np.sin(h) * (np.sin(h) - h * np.cos(h))
    return [w * (np.sin(w) - w * np.cos(w)) / den, w * (w - np.sin(w)) / den]


def mirror_g(kind: str, args: tuple[float, float], f: type) -> float:
    """Route X: ga in numpy float arithmetic."""
    x = f(np.pi) / f(args[0])
    gb = f(args[1])
    c = x * np.cos(x) / np.sin(x)
    if kind == "braced":
        top = f(1) - f(2) * np.tan(x / f(2)) / x - gb / f(2) * (f(1) - c)
        return top / (gb / f(4) * x * x + (f(1) - c) / f(2))
    return (f(36) + f(6) * gb * c) / (gb * x * x - f(6) * c)


def row(head: tuple[str, str, list[float], int], err: str, vals: tuple[str, str, str]) -> str:
    """Return one tab separated row."""
    name, case, args, idx = head
    shown = ",".join(map(repr, args))
    return "\t".join([name, "-", case, shown, str(idx), err, *vals, "-"])


def bound_k(got: float, expected: float, eps: float) -> str:
    """Return k so that the bound k eps |o| holds with a factor 4 margin."""
    err = abs(float(got) - expected) / (eps * abs(expected))
    return repr(max(16.0, 2.0 ** math.ceil(math.log2(4.0 * err))) if err else 16.0)


def value_row(head: tuple[str, str, list[float], int], expected: float, got: float,
              eps: float) -> str:
    """Return a value row with the oracle value, its scale and the bound k."""
    return row(head, "-", (repr(expected), repr(abs(expected)), bound_k(got, expected, eps)))


def error_row(name: str, case: str, args: list[float], which: str) -> str:
    """Return an expected error row."""
    return row((name, case, args, 0), f"InvalidInput:{which}", ("nan", "nan", "nan"))


def generate(dtype: type, filename: str, date: str) -> None:
    """Write the rows for one float type."""
    eps = float(np.finfo(dtype).eps)
    py = sys.version.split()[0]
    head = (f"# generator: tools/oracle/gen_alignment_inverse.py 1.0; python {py}; "
            f"mpmath {mp.__version__}; numpy {np.__version__}; date {date}; precision 60 digits")
    lines = [
        head,
        f"# bound: |y-o| <= k eps scale; eps of {dtype.__name__}; k from float mirror",
        "function\tmethod\tcase\targs\tindex\terror\to\tscale\tk\tx",
    ]
    for kind, cases, fn, resid in (("braced", BRACED, braced_o, braced_residual),
                                   ("sway", SWAY, sway_o, sway_residual)):
        name = f"g_for_k_{kind}"
        for n, raw in enumerate(cases):
            args = [float(dtype(v)) for v in raw]
            ga = fn(mp.mpf(args[0]), mp.mpf(args[1]))
            if ga <= 0:
                lines.append(error_row(name, f"{kind}{n}", args, "k"))
                continue
            assert abs(resid(ga, mp.mpf(args[1]), mp.mpf(args[0]))) < TINY
            got = mirror_g(kind, (args[0], args[1]), dtype)
            lines.append(value_row((name, f"{kind}{n}", args, 0), float(ga), got, eps))
    bad = [("g_for_k_braced", [1.0, 1.0], "k"), ("g_for_k_braced", [0.5, 1.0], "k"),
           ("g_for_k_braced", [0.7, 0.0], "gb"), ("g_for_k_sway", [1.0, 1.0], "k"),
           ("g_for_k_sway", [math.nan, 1.0], "k"), ("g_for_k_sway", [2.0, -1.0], "gb")]
    for n, (name, raw, which) in enumerate(bad):
        lines.append(error_row(name, f"bad{n}", [float(dtype(v)) for v in raw], which))
    for n, raw in enumerate(PS):
        p = float(dtype(raw))
        o = stab_o(mp.mpf(p))
        if n in (1, 3, 5):
            sh = stab_shoot(mp.mpf(p))
            assert all(abs(a - b) < mp.mpf(10) ** -30 * abs(b) for a, b in zip(sh, o, strict=True))
        got = mirror_stab(p, dtype) if p else [4.0, 2.0]
        lines.extend(value_row(("stability_functions", f"p{n}", [p], i), float(o[i]), got[i], eps)
                     for i in (0, 1))
    for n, p in enumerate([4.0, -0.5, math.nan]):
        lines.append(error_row("stability_functions", f"bad{n}", [p], "p"))
    (ROOT / "tests" / "data" / filename).write_text("\n".join(lines) + "\n", encoding="utf-8")


def main() -> None:
    """Generate the f64 and f32 data files."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    dt.date.fromisoformat(args.date)
    mp.mp.dps = 60
    generate(np.float64, "alignment_inverse.tsv", args.date)
    generate(np.float32, "alignment_inverse_f32.tsv", args.date)


if __name__ == "__main__":
    main()
