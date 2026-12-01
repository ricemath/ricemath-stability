"""Generate standalone foundation fixtures from mpmath, numpy, and scipy."""

from __future__ import annotations

import argparse
import datetime as dt
import importlib
import math
import pathlib
import sys

import mpmath as mp
import numpy as np
import scipy

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
fo = importlib.import_module("formulas")
mi = importlib.import_module("mirror")

ROOT = pathlib.Path(__file__).resolve().parents[2]
CASES = [
    (2e5, 1e7, 10.0, 0.0), (2e5, 1e7, 10.0, 1e2),
    (2e5, 1e7, 10.0, 1e4), (2e5, 1e7, 10.0, 1e6),
    (2e5, 1e7, 10.0, 1e8), (2e5, 1e7, 10.0, 1e10),
]


def generate(dtype: type, filename: str, date: str) -> None:
    """Write oracle rows and expected input-error rows for one float type."""
    mirror = mi.Mirror(dtype)
    eps = float(np.finfo(dtype).eps)
    versions = (f"# generator: tools/oracle/gen_foundation.py 1.0; "
                f"python {sys.version.split()[0]}; "
                f"mpmath {mp.__version__}; numpy {np.__version__}; scipy {scipy.__version__}; "
                f"date {date}")
    lines = [versions,
             f"# bound: |y-o| <= k eps scale; eps of {dtype.__name__}; k from float mirror",
             "function\tmethod\tcase\targs\tindex\terror\to\tscale\tk\tx"]
    for case, raw in enumerate(CASES):
        args = [float(dtype(value)) for value in raw]
        e, inertia, length, foundation = [mp.mpf(value) for value in args]
        candidates = [(
            mp.pi**2 * e * inertia * m**2 / length**2
            + foundation * length**2 / (m**2 * mp.pi**2), m
        ) for m in range(1, 201)]
        oracle, wave = min(candidates)
        if foundation == 0:
            oracle, wave = mp.pi**2 * e * inertia / length**2, 1
        x = min((
            math.pi**2 * args[0] * args[1] * m * m / args[2] ** 2
            + args[3] * args[2] ** 2 / (m * m * math.pi**2), m
        ) for m in range(1, 201))
        for index, expected in ((0, float(oracle)), (1, float(wave))):
            got = (mirror.euler_load(args[0], args[1], args[2]) if index == 0 and foundation == 0
                   else _mirror(mirror, args, index))
            if got is None:
                msg = f"mirror returned nonfinite: {args}"
                raise ValueError(msg)
            scale = abs(expected) if expected else 1.0
            err = abs(float(got) - expected) / (eps * scale)
            k = max(16.0, 2.0 ** math.ceil(math.log2(4.0 * err))) if err else 16.0
            xv = x[index]
            row = (f"euler_load_foundation\t-\tc{case}\t{','.join(map(repr, args))}\t{index}"
                   f"\t-\t{expected!r}\t{scale!r}\t{k!r}\t{xv!r}")
            lines.append(row)
    bad = [(0.0, 1.0, 1.0, 0.0, "e"), (1.0, math.nan, 1.0, 0.0, "i"),
           (1.0, 1.0, -1.0, 0.0, "l"), (1.0, 1.0, 1.0, -1.0, "k_f"),
           (1.0, 1.0, 1.0, math.nan, "k_f")]
    for n, (e, inertia, length, foundation, name) in enumerate(bad):
        args = [float(dtype(value)) for value in (e, inertia, length, foundation)]
        row = (f"euler_load_foundation\t-\tbad{n}_{name}\t{','.join(map(repr, args))}"
               f"\t0\tInvalidInput:{name}\tnan\tnan\tnan\t-")
        lines.append(row)
    (ROOT / "tests" / "data" / filename).write_text("\n".join(lines) + "\n", encoding="utf-8")


def _mirror(mirror: object, args: list[float], index: int) -> float | None:
    """Mirror selected mode and return load or half-wave count."""
    f = mirror.f
    e, inertia, length, foundation = [f(value) for value in args]
    pi = mirror.pi
    base = pi / length
    root = (length / pi) * np.sqrt(np.sqrt(foundation) / np.sqrt(e * inertia))
    m0 = max(f(1), np.floor(root))
    m1 = m0 + f(1)
    p0 = base * base * e * inertia * m0 * m0 + foundation * length * length / (m0 * m0 * pi * pi)
    p1 = base * base * e * inertia * m1 * m1 + foundation * length * length / (m1 * m1 * pi * pi)
    m = m1 if p1 < p0 else m0
    result = min(p0, p1)
    value = result if index == 0 else m
    return float(value) if np.isfinite(value) else None


def main() -> None:
    """Generate f64 and f32 fixture data."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--date", required=True)
    args = parser.parse_args()
    dt.date.fromisoformat(args.date)
    mp.mp.dps = 60
    generate(np.float64, "foundation.tsv", args.date)
    generate(np.float32, "foundation_f32.tsv", args.date)


if __name__ == "__main__":
    main()
