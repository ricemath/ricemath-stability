"""Generate tangent modulus data; run with the oracle Python and --date YYYY-MM-DD."""

from __future__ import annotations

import argparse
import importlib
import math
import pathlib
import platform
import sys

import mpmath as mp
import numpy as np
import scipy
from scipy.optimize import brentq

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
fo = importlib.import_module("formulas")
mi = importlib.import_module("mirror")
ROOT = pathlib.Path(__file__).resolve().parents[2]


def power(x: np.floating, y: np.floating, dtype: type) -> np.floating:
    """Mirror libm double power rounded to the input type."""
    return dtype(np.power(np.float64(x), np.float64(y)))


def reference(name: str, args: list[float]) -> tuple[float, float]:
    """Compute independent routes O/S at 60 digits, and route X in float64."""
    e, sy, n, v = map(fo.mpf, args)
    a = mp.mpf("0.002")
    if name == "tangent_modulus":
        o = e / (1 + a * n * e / sy * (v / sy) ** (n - 1))
        s = e if v == 0 else 1 / mp.diff(lambda t: t / e + a * (t / sy) ** n, v)
        x = args[0] / (1 + 0.002 * args[2] * args[0] / args[1]
                       * (args[3] / args[1]) ** (args[2] - 1))
    else:
        target = mp.pi**2 / v**2
        hi = min(e * target, sy * (target / (a * n)) ** (1 / n))
        o = fo.bisect(lambda t: t / e + a * n * (t / sy) ** n - target, mp.mpf(0), 2 * hi)
        s = mp.findroot(lambda t: t - mp.pi**2 * e
                        / (1 + a * n * e / sy * (t / sy) ** (n - 1)) / v**2,
                        (o * mp.mpf("0.999"), o * mp.mpf("1.001")))
        ef, sf, nf, vf = args
        tf = math.pi**2 / vf**2
        x = brentq(lambda t: t / ef + 0.002 * nf * (t / sf) ** nf - tf,
                   0, float(2 * hi), xtol=1e-300, rtol=4 * np.finfo(float).eps)
    assert abs(o - s) <= mp.mpf("1e-45") * max(abs(o), 1), (name, args, o, s)
    return float(o), float(x)


def mirror(name: str, args: list[float], dtype: type) -> float:
    """Evaluate the prescribed operation order with numpy rounded at each step."""
    e, sy, n, v = map(dtype, args)
    a, one = dtype(0.002), dtype(1)
    if name == "tangent_modulus":
        return float(e if v == 0 else e / (one + a * n * (e / sy)
                                          * power(v / sy, n - one, dtype)))
    q = dtype(math.pi) / v
    target = q * q
    hi = min(target * e, sy * power(target / (a * n), one / n, dtype))
    return float(mi.Mirror(dtype).bisect(
        lambda t: t / e + a * n * power(t / sy, n, dtype) - target, dtype(0), hi))


def write(dtype: type, date: str) -> None:
    """Write both functions, normal cases and input/overflow errors for one type."""
    rows = []
    names = ("tangent_modulus", "tangent_modulus_stress")
    for name in names:
        values = [0, 1, 50, 125, 250, 375] if name == names[0] else [5, 10, 30, 50, 100, 200, 300]
        for e, sy in [(200_000, 250), (70_000, 300), (200_000_000_000, 250_000_000)]:
            for n in [1.01, 2, 5, 10, 25, 50]:
                for v in values:
                    # Stress inputs scale with the units of the curve.
                    last = v * sy / 250 if name == names[0] else v
                    args = [float(dtype(t)) for t in [e, sy, n, last]]
                    o, x = reference(name, args)
                    scale = abs(o) if o else 1
                    error = abs(mirror(name, args, dtype) - o) / (np.finfo(dtype).eps * scale)
                    k = 2.0 ** math.ceil(math.log2(max(16, 4 * error)))
                    rows.append([name, "-", f"p{len(rows)}", ",".join(map(repr, args)),
                                 "0", "-", repr(o), repr(scale), repr(k), repr(x)])
        for index, arg in enumerate(["e", "sigma_02", "n", "sigma" if name == names[0]
                                    else "slenderness"]):
            bad = [math.nan, math.inf, -math.inf, -1]
            if arg != "sigma":
                bad.append(0)
            if arg == "n":
                bad.extend([0.5, 1])
            for value in bad:
                args = [200_000.0, 250.0, 5.0, 50.0]
                args[index] = value
                rows.append([name, "-", f"invalid{len(rows)}", ",".join(map(repr, args)),
                             "0", f"InvalidInput:{arg}", "-", "-", "-", "-"])
        args = ([float(np.finfo(dtype).max), float(np.finfo(dtype).tiny), 50.0, 1.0]
                if name == names[0] else [200_000.0, 250.0, 5.0, float(np.finfo(dtype).tiny)])
        rows.append([name, "-", "overflow", ",".join(map(repr, args)),
                     "0", "NotFinite", "-", "-", "-", "-"])
    header = [("# generator: tools/oracle/gen_tangent_modulus.py 1.0; "
               f"python {platform.python_version()}; mpmath {mp.__version__}; "
               f"numpy {np.__version__}; scipy {scipy.__version__}; date {date}"),
              f"# {dtype.__name__}; inputs rounded to type; O/S precision {fo.DPS} decimal digits",
              ("# O: mpmath bisection/direct; S: equilibrium findroot/strain derivative; "
               "agreement 1e-45"),
              "# bound: |y-o| <= k eps scale; scale=|o| (1 for zero); eps of input type",
              "# k: smallest power of two >= max(16, 4 * mirror error/(eps scale))",
              "# X: scipy brentq/direct float64; |y-x| <= k eps scale + |x-o|",
              "function\tmethod\tcase\targs\tindex\terror\to\tscale\tk\tx"]
    path = ROOT / "tests" / "data"
    path.mkdir(exist_ok=True)
    suffix = "_f32" if dtype is np.float32 else ""
    (path / f"tangent_modulus{suffix}.tsv").write_text(
        "\n".join([*header, *("\t".join(row) for row in rows)]) + "\n", encoding="utf-8")


def main() -> None:
    """Generate the two committed data files deterministically for the supplied date."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    for dtype in [np.float64, np.float32]:
        write(dtype, date)


if __name__ == "__main__":
    main()
