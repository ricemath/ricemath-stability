"""Generate two-segment column factors; O is checked by independent shooting S."""

from __future__ import annotations

import argparse
import datetime as dt
import importlib
import math
import pathlib
import sys
from functools import partial
from typing import Any

import numpy as np

# Oracle packages are optional at gate time and loaded only by this generator.
mp = importlib.import_module("mpmath")
scipy = importlib.import_module("scipy")
optimize = importlib.import_module("scipy.optimize")
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
fo = importlib.import_module("formulas")
# mpmath has no bundled typing interface for its arbitrary-precision scalars.
MPFloat = Any

ROOT = pathlib.Path(__file__).resolve().parents[2]


def references(args: list[float]) -> tuple[float, float]:
    """Compute O, independent state-transfer shooting S, and scipy route X."""
    e, i1, l1, n1, i2, l2, n2 = map(mp.mpf, args)
    hi = min((mp.pi / (2 * length)) ** 2 * e * inertia / force
             for inertia, length, force in ((i1, l1, n1), (i2, l2, n2)))

    def equation(value: MPFloat, *, coarse: bool = False) -> MPFloat:
        backend = math if coarse else mp
        modulus, j1, h1, p1, j2, h2, p2 = args if coarse else (e, i1, l1, n1, i2, l2, n2)
        a = backend.sqrt(value * p1 / (modulus * j1)) * h1
        b = backend.sqrt(value * p2 / (modulus * j2)) * h2
        return (backend.sqrt(p1 * p2 * j2 / j1) * backend.sin(a) * backend.sin(b)
                - p1 * backend.cos(a) * backend.cos(b))

    def shoot(value: MPFloat) -> MPFloat:
        # State is [rotation, moment]; rotation'=M/EI, M'=-lambda*n*rotation.
        state = mp.matrix([0, 1])
        for inertia, length, force in ((i1, l1, n1), (i2, l2, n2)):
            state = mp.expm(mp.matrix([[0, length / (e * inertia)],
                                      [-value * force * length, 0]])) * state
        return -state[1]

    oracle = fo.bisect(equation, mp.mpf(0), hi, steps=180)
    shooting = fo.bisect(shoot, mp.mpf(0), hi, steps=180)
    if abs(oracle - shooting) > mp.mpf("1e-30") * abs(oracle):
        msg = f"O/S disagreement for {args}"
        raise ValueError(msg)
    return float(oracle), optimize.brentq(
        partial(equation, coarse=True), 0, float(hi), xtol=1e-300, rtol=1e-14)


def mirror(args: list[float], dtype: type[np.float32 | np.float64]) -> float:
    """Measure roundoff of the specified bisection method in each float type."""
    e, i1, l1, n1, i2, l2, n2 = map(dtype, args)
    pi2 = dtype(math.pi / 2)
    q1, q2 = pi2 / l1, pi2 / l2
    hi = min(q1 * q1 * e * i1 / n1, q2 * q2 * e * i2 / n2)
    ratio = np.sqrt((n1 * i2) / (n2 * i1))

    def equation(value: np.floating) -> np.floating:
        a, b = np.sqrt(value * n1 / (e * i1)) * l1, np.sqrt(value * n2 / (e * i2)) * l2
        return n2 * ratio * np.sin(a) * np.sin(b) - n1 * np.cos(a) * np.cos(b)

    lo, flo, fhi = dtype(0), -n1, equation(hi)
    for _ in range(2200):
        mid = lo + (hi - lo) * dtype(0.5)
        if mid <= lo or mid >= hi:
            return float(lo if abs(flo) <= abs(fhi) else hi)
        fm = equation(mid)
        if fm == 0:
            return float(mid)
        if fm < 0:
            lo, flo = mid, fm
        else:
            hi, fhi = mid, fm
    msg = "mirror did not converge"
    raise ValueError(msg)


def generate(dtype: type[np.float32 | np.float64], date: str) -> None:
    """Write 18 numerical cases and eight error rows, with measured bounds."""
    info = np.finfo(np.float32) if dtype == np.float32 else np.finfo(np.float64)
    lines = [(f"# generator: tools/oracle/gen_stepped_column.py 1.0; date {date}; "
              f"precision 60 dps; python {sys.version.split()[0]}; mpmath {mp.__version__}; "
              f"numpy {np.__version__}; scipy {scipy.__version__}"),
             (f"# bound: |y-o| <= k eps scale; eps of {dtype.__name__}; "
              "k is power of two >= max(16, four times mirror error/eps/scale); "
              "X bound 1e-12 relative"),
             "function\tmethod\tcase\targs\tindex\terror\to\tscale\tk\tx"]
    for ratio in (0.1, 1.0, 10.0):
        for length in (0.25, 1.0, 4.0):
            for load in (0.2, 1.0):
                args = [float(dtype(v)) for v in (200.0, 1.0, 1.0, 1.0, ratio, length, load)]
                oracle, x = references(args)
                err = abs(mirror(args, dtype) - oracle) / (float(info.eps) * oracle)
                k = 2 ** math.ceil(math.log2(max(16, 4 * err)))
                encoded = ",".join(map(repr, args))
                lines.append(f"stepped_column_factor\t-\tc{len(lines)-3}\t{encoded}"
                             f"\t0\t-\t{oracle!r}\t{oracle!r}\t{k}\t{x!r}")
    for index, name in enumerate(("e", "i1", "l1", "n1", "i2", "l2", "n2", "overflow")):
        args = [1.0] * 7
        if name == "overflow":
            args[0] = args[1] = args[4] = float(info.max)
            error = "NotFinite"
        else:
            args[index] = (0.0, -1.0, math.nan, math.inf)[index % 4]
            error = f"InvalidInput:{name}"
        lines.append(f"stepped_column_factor\t-\t{name}\t{','.join(map(repr, args))}"
                     f"\t0\t{error}\tnan\tnan\tnan\t-")
    suffix = "_f32" if dtype == np.float32 else ""
    (ROOT / "tests" / "data" / f"stepped_column{suffix}.tsv").write_text(
        "\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    dt.date.fromisoformat(date)
    with mp.workdps(60):
        for dtype in (np.float64, np.float32):
            generate(dtype, date)
