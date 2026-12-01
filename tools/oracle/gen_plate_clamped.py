"""Generate clamped plate data with independent determinant and scalar routes."""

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
NAME = "plate_k_compression_clamped"


def determinant(z: mp.mpf, q: mp.mpf) -> mp.mpf:
    """Full four boundary conditions on cosh, sinh, cos, sin at y=+-b/2.

    Scale the hyperbolic columns by cosh(R), and derivative rows by R.
    Both symmetric and antisymmetric modes remain in this determinant.
    """
    r = mp.sqrt(z*z + 2*q*q)
    t, c, s, v = mp.tanh(r), mp.cos(z), mp.sin(z), z/r
    return mp.det(mp.matrix([[1, -t, c, -s], [-t, 1, v*s, v*c],
                             [1, t, c, s], [t, 1, -v*s, v*c]]))


def reference(alpha: float) -> tuple[list[float], list[float]]:
    """O scalar bisection; S full determinant, both parities and m=1..50; X brentq.

    At alpha=1000 extend S beyond 50 to cover the possible minimizing half waves.
    """
    a = fo.mpf(alpha)
    modes = range(max(1, int(a / mp.mpf("0.7"))), int(a / mp.mpf("0.6")) + 2)
    candidates = []
    for m in modes:
        q = m*mp.pi/(2*a)
        z = fo.bisect(lambda z, q=q: -(z*mp.sin(z)
                      + mp.sqrt(z*z+2*q*q)*mp.tanh(mp.sqrt(z*z+2*q*q))*mp.cos(z)),
                      mp.pi/2, mp.pi)
        candidates.append(((2*(z*z+q*q)/(mp.pi*q))**2, m))
    o, m = min(candidates)
    independent = []
    for n in sorted(set(range(1, 51)) | set(modes)):
        q = n*mp.pi/(2*a)
        for parity in [0, 1]:
            lo, hi = (mp.pi/2, mp.pi) if parity == 0 else (mp.pi, 3*mp.pi/2)
            z = mp.findroot(lambda z, q=q: determinant(z, q), (lo, hi),
                            solver="anderson", tol=mp.mpf("1e-50"), maxsteps=100)
            assert lo < z < hi
            independent.append(((2*(z*z+q*q)/(mp.pi*q))**2, n))
    s, sm = min(independent)
    assert abs(o-s) < mp.mpf("1e-44")*o, (alpha, o, s)
    assert m == sm, (alpha, m, sm)
    x_values = []
    for n in modes:
        q = n*math.pi/(2*alpha)
        z = brentq(lambda z, q=q: z*math.tan(z)
                   + math.hypot(z, math.sqrt(2)*q)*math.tanh(math.hypot(z, math.sqrt(2)*q)),
                   math.nextafter(math.pi/2, math.inf), math.pi,
                   xtol=1e-14, rtol=4*np.finfo(float).eps)
        x_values.append(((2*(z*z+q*q)/(math.pi*q))**2, n))
    x, xm = min(x_values)
    return [float(o), float(m)], [x, float(xm)]


def mirror(alpha: float, dtype: type) -> list[float]:
    """Numpy float mirror, including the pole-free bisection and operation order."""
    f = dtype
    a, pi = f(alpha), f(math.pi)
    values = []
    for n in range(max(1, int(np.floor(a/f(0.7)))), int(np.floor(a/f(0.6)))+2):
        m = f(n)
        q = f(math.pi/2)/(a/m)

        def equation(z: np.floating, q: np.floating = q) -> np.floating:
            r = np.hypot(z, np.sqrt(f(2))*q)
            return -(z/r*np.sin(z) + f(np.tanh(float(r)))*np.cos(z))

        z = mi.Mirror(dtype).bisect(equation, f(math.pi/2), pi)
        v = f(2)/pi*(z*(z/q)+q)
        values.append([float(v*v), float(m)])
    return min(values)


def write(dtype: type, date: str) -> None:
    """Generate both result indices and input, overflow and precision error rows."""
    rows = []
    alphas = [0.2, 0.3, 0.4, 0.6, 0.66, 0.8, 1, 1.2, 1.5, 2, 3, 4, 5, 7, 10, 15, 20, 1000]
    for alpha in alphas:
        a = float(dtype(alpha))
        oracle, cross = reference(a)
        measured = mirror(a, dtype)
        for index, o in enumerate(oracle):
            error = abs(measured[index]-o)/(np.finfo(dtype).eps*abs(o))
            k = 2.0**math.ceil(math.log2(max(16, 4*error)))
            rows.append([NAME, "-", f"a{alpha}", repr(a), str(index), "-",
                         repr(o), repr(abs(o)), repr(k), repr(cross[index])])
    errors = [(v, "InvalidInput:alpha") for v in [0, -1, math.nan, math.inf, -math.inf]]
    errors += [(float(np.finfo(dtype).tiny), "NotFinite"),
               (float(np.finfo(dtype).max), "NotFinite"),
               (float(2**(np.finfo(dtype).nmant+1)), "NotConverged")]
    for a, error in errors:
        rows.append([NAME, "-", f"error{len(rows)}", repr(a), "0", error, "-", "-", "-", "-"])
    header = [("# generator: tools/oracle/gen_plate_clamped.py 1.0; "
               f"python {platform.python_version()}; mpmath {mp.__version__}; "
               f"numpy {np.__version__}; scipy {scipy.__version__}; date {date}"),
              f"# {dtype.__name__}; inputs rounded to type; O/S precision {fo.DPS} decimal digits",
              "# O: scalar bisection; S: full 4x4 determinant findroot, both parities, m=1..50",
              "# S extends the search to candidate modes for alpha=1000; O/S agreement 1e-44",
              "# bound: |y-o| <= k eps scale; scale=|o|; eps of input type",
              "# k: smallest power of two >= max(16, 4 * mirror error/(eps scale))",
              "# X: scipy brentq of z tan(z)+R tanh(R); |y-x| <= k eps scale + |x-o|",
              "function\tmethod\tcase\targs\tindex\terror\to\tscale\tk\tx"]
    suffix = "_f32" if dtype is np.float32 else ""
    (ROOT / "tests" / "data" / f"plate_clamped{suffix}.tsv").write_text(
        "\n".join([*header, *("\t".join(row) for row in rows)])+"\n", encoding="utf-8")


def main() -> None:
    """Write deterministic data with the explicitly supplied generation date."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    for dtype in [np.float64, np.float32]:
        write(dtype, date)


if __name__ == "__main__":
    main()
