"""Generate fixed-ended beam-column references from formulas and displacement shooting."""

from __future__ import annotations

import argparse
import math
import pathlib
import platform

import mpmath as mp
import numpy as np
import scipy

NAMES = ("amplification_fixed_uniform_end", "amplification_fixed_uniform_mid",
         "amplification_fixed_point_load")
PS = (0, 1e-12, 1e-6, 0.01, 0.5, 0.999, 1, 1.001, 2, 3.5, 3.99, 3.9999)


def oracle(p: mp.mpf) -> tuple[mp.mpf, mp.mpf, mp.mpf]:
    """Route O: closed forms at 60 decimal digits."""
    if p == 0:
        return (mp.mpf(1),) * 3
    u = mp.pi / 2 * mp.sqrt(p)
    return (3 * (mp.sin(u) - u * mp.cos(u)) / (u**2 * mp.sin(u)),
            6 * (u - mp.sin(u)) / (u**2 * mp.sin(u)), mp.tan(u / 2) / (u / 2))


def shooting(p: mp.mpf, *, point: bool) -> tuple[mp.mpf, mp.mpf]:
    """Route S: solve w'''' + P w'' = q on half the unit span.

    Clamp w=w'=0 at x=0. Symmetry sets w'=0 at x=1/2. There w'''=0
    for q=1, or w'''=-1/2 for a unit central force. Solve the two unknown
    initial derivatives with a linear system, then extract w'' moments.
    """
    a = mp.zeros(5)
    a[0, 1], a[1, 2], a[2, 3] = 1, 1, 1
    a[3, 2], a[3, 4] = -p * mp.pi**2, 0 if point else 1
    h = mp.expm(a / 2)
    system = mp.matrix([[h[1, 2], h[1, 3]], [h[3, 2], h[3, 3]]])
    rhs = mp.matrix([-h[1, 4], (-mp.mpf(1) / 2 if point else 0) - h[3, 4]])
    curvature, shear = mp.lu_solve(system, rhs)
    mid = h * mp.matrix([0, 0, curvature, shear, 1])
    return (curvature * 8, -mid[2] * 8) if point else (curvature * 12, -mid[2] * 24)


def mirror(p: float, dtype: type[np.float32 | np.float64], kind: int) -> np.floating:
    """Type-rounded stable algorithm; every arithmetic operation matches Rust order."""
    f = dtype
    u = f(np.pi / 2) * np.sqrt(f(p))
    if u == 0:
        return f(1)
    if kind == 2:
        h = u * f(0.5)
        return np.tan(h) / h
    if u <= f(1):
        z = u * u
        term = f(1) / f(6 if kind == 1 else 3)
        total = term
        for n in range(1, 17):
            term = -term * z / f((2 * n + 2) * (2 * n + 3))
            if kind == 0:
                term = term * f(n + 1) / f(n)
            following = total + term
            if following == total:
                break
            total = following
        return f(6 if kind == 1 else 3) * total / (np.sin(u) / u)
    numerator = u - np.sin(u) if kind == 1 else np.sin(u) - u * np.cos(u)
    return f(6 if kind == 1 else 3) * numerator / (u * u * np.sin(u))


def crosscheck(p: float) -> tuple[float, float, float]:
    """Route X: numpy float64 closed forms, independently of the stable mirror."""
    if p == 0:
        return (1.0,) * 3
    u = np.pi / 2 * np.sqrt(np.float64(p))
    return (float(3 * (np.sin(u) - u * np.cos(u)) / (u**2 * np.sin(u))),
            float(6 * (u - np.sin(u)) / (u**2 * np.sin(u))),
            float(np.tan(u / 2) / (u / 2)))


def write(dtype: type[np.float32 | np.float64], date: str) -> None:
    """Write each bound from the independent type-rounded mirror (design point D10)."""
    rows = []
    eps = float(np.finfo(dtype).eps)
    for raw in PS:
        p = float(dtype(raw))
        expected = oracle(mp.mpf(p))
        uniform, point = shooting(mp.mpf(p), point=False), shooting(mp.mpf(p), point=True)
        for o, s in zip((*expected, expected[2]), (*uniform, *point), strict=True):
            if abs(o - s) > mp.mpf("1e-30") * abs(o):
                msg = f"O/S disagree for p={p}: {o}, {s}"
                raise ValueError(msg)
        for i, (name, o, x) in enumerate(zip(NAMES, expected, crosscheck(p), strict=True)):
            value = float(o)
            error = abs(float(mirror(p, dtype, i)) - value) / (eps * abs(value))
            k = 2 ** math.ceil(math.log2(max(16, 4 * error)))
            rows.append(f"{name}\t-\tp{raw}\t{p!r}\t0\t-\t{value!r}\t{abs(value)!r}\t{k}\t{x!r}")
    for name in NAMES:
        rows.extend(
            f"{name}\t-\tinvalid\t{float(dtype(p))!r}\t0\tInvalidInput:p\tnan\tnan\tnan\t-"
            for p in (-1e-3, 4, math.nan, math.inf)
        )
    header = ("# generator: tools/oracle/gen_beamcolumn_fixed.py 1.0; "
              f"python {platform.python_version()}; "
              f"mpmath {mp.__version__}; numpy {np.__version__}; "
              f"scipy {scipy.__version__}; date {date}\n"
              f"# {dtype.__name__}; inputs rounded to type; O/S precision 60 decimal digits\n"
              "# O: closed forms; S: independent displacement expm and linear solve; "
              "relative agreement 1e-30\n"
              "# bound: |y-o| <= k eps scale; scale=|o|; eps of input type\n"
              "# k: smallest power of two >= max(16, 4 * mirror error/(eps scale))\n"
              "# X: numpy float64; |y-x| <= k eps scale + |x-o|\n"
              "function\tmethod\tcase\targs\tindex\terror\to\tscale\tk\tx\n")
    suffix = "_f32" if dtype == np.float32 else ""
    path = pathlib.Path(__file__).resolve().parents[2] / "tests" / "data"
    path = path / f"beamcolumn_fixed{suffix}.tsv"
    path.write_text(header + "\n".join(rows) + "\n", encoding="utf-8")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    mp.mp.dps = 60
    date = parser.parse_args().date
    for kind in (np.float64, np.float32):
        write(kind, date)
