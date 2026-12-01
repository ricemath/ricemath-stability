"""Generate monosymmetric LTB replay data; run with --date YYYY-MM-DD."""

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

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
fo = importlib.import_module("formulas")
mi = importlib.import_module("mirror")
ROOT = pathlib.Path(__file__).resolve().parents[2]


def reference(args: list[float]) -> tuple[float, float]:
    """Return independent mpmath formula/root values and float64 textbook value."""
    e, g, iy, j, cw, beta, span = map(fo.mpf, args)
    py = mp.pi**2 * e * iy / span**2
    c = cw / iy + g * j / py
    o = py * (beta / 2 + mp.sqrt(beta**2 / 4 + c))
    scale_m = py * mp.sqrt(c)
    roots = mp.polyroots([1, -beta / mp.sqrt(c), -1], maxsteps=300)
    s = scale_m * max(roots)
    x = (
        math.pi**2
        * args[0]
        * args[2]
        / args[6] ** 2
        * (
            args[5] / 2
            + math.sqrt(
                args[5] ** 2 / 4
                + args[4] / args[2]
                + args[1] * args[3] / (math.pi**2 * args[0] * args[2] / args[6] ** 2)
            )
        )
    )
    assert abs(o - s) <= mp.mpf("1e-45") * abs(o), (args, o, s)
    return float(o), x


def mirror(args: list[float], dtype: type) -> float:
    """Evaluate the specified stable operation order in the requested numpy type."""
    f = dtype
    e, g, iy, j, cw, beta, span = map(f, args)
    q = f(math.pi) / span
    py = q * q * e * iy
    a = beta * f(0.5)
    c = cw / iy + g * j / py
    r = np.sqrt(a * a + c)
    out = py * (a + r if a >= 0 else c / (r - a))
    return float(out)


def write(dtype: type, date: str) -> None:
    """Write normal and invalid-input rows for one floating-point type."""
    rows = []
    sections = [
        (200_000.0, 80_000.0, 1e6, 1e4, 1e10, 2.0),
        (70_000.0, 27_000.0, 2e6, 2e4, 3e10, 3.0),
        (210_000.0, 81_000.0, 5e5, 5e3, 2e9, 1.0),
    ]
    for e, g, iy, j, cw, h in sections:
        for span in [1.0, 3.0, 10.0, 30.0]:
            for factor in [0, 1e-6, -1e-6, 0.1, -0.1, 1, -1, 10, -10]:
                args = [float(dtype(v)) for v in [e, g, iy, j, cw, factor * h, span]]
                o, x = reference(args)
                scale = abs(o) or 1.0
                err = abs(mirror(args, dtype) - o) / (np.finfo(dtype).eps * scale)
                k = 2.0 ** math.ceil(math.log2(max(16, 4 * err)))
                rows.append(
                    [
                        "ltb_moment_monosymmetric",
                        "-",
                        f"p{len(rows)}",
                        ",".join(map(repr, args)),
                        "0",
                        "-",
                        repr(o),
                        repr(scale),
                        repr(k),
                        repr(x),
                    ]
                )
    names = ["e", "g", "iy", "j", "cw", "beta_x", "l"]
    for i, name in enumerate(names):
        values = [math.nan, math.inf, -math.inf]
        if name in ["e", "g", "iy", "j", "l"]:
            values.extend([-1.0, 0.0])
        elif name == "cw":
            values.append(-1.0)
        for v in values:
            args = [200_000.0, 80_000.0, 1e6, 1e4, 1e10, 0.2, 3_000.0]
            args[i] = v
            rows.append(
                [
                    "ltb_moment_monosymmetric",
                    "-",
                    f"invalid{len(rows)}",
                    ",".join(map(repr, args)),
                    "0",
                    f"InvalidInput:{name}",
                    "-",
                    "-",
                    "-",
                    "-",
                ]
            )
    # Product of the extreme positive inputs overflows the result in either type.
    args = [float(np.finfo(dtype).max), 80_000.0, 1e6, 1e4, 1e10, 0.2, 1.0]
    rows.append(
        [
            "ltb_moment_monosymmetric",
            "-",
            "overflow",
            ",".join(map(repr, args)),
            "0",
            "NotFinite",
            "-",
            "-",
            "-",
            "-",
        ]
    )
    header = [
        (
            f"# generator: tools/oracle/gen_ltb_mono.py 1.0; python {platform.python_version()}; "
            f"mpmath {mp.__version__}; numpy {np.__version__}; "
            f"scipy {scipy.__version__}; date {date}"
        ),
        f"# {dtype.__name__}; inputs rounded to type; O/S precision {fo.DPS} decimal digits",
        "# O: mpmath closed form; S: mpmath polynomial root; agreement 1e-45",
        "# bound: |y-o| <= k eps scale; scale=|o|; eps of input type",
        "# k: smallest power of two >= max(16, 4 * mirror error/(eps scale))",
        "# X: numpy float64 textbook expression",
        "function\tmethod\tcase\targs\tindex\terror\to\tscale\tk\tx",
    ]
    suffix = "_f32" if dtype is np.float32 else ""
    (ROOT / "tests" / "data" / f"ltb_mono{suffix}.tsv").write_text(
        "\n".join([*header, *("\t".join(r) for r in rows)]) + "\n", encoding="utf-8"
    )


def main() -> None:
    """Generate both committed data files deterministically."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    for dtype in [np.float64, np.float32]:
        write(dtype, date)


if __name__ == "__main__":
    main()
