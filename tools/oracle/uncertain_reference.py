"""Generate 50-digit uncertainty references from the Euler specifications.

No Rust code is read or called. Gradients are mpmath numerical derivatives of the
equations of spec/euler.yaml, the stepped column and the foundation, not floating
differences in the library. Run explicitly; tests only replay the resulting TSV.
"""

import platform
from collections.abc import Callable, Sequence
from pathlib import Path

import mpmath as mp

ROOT = Path(__file__).resolve().parents[2]
mp.mp.dps = 50


def stepped(*args: mp.mpf) -> mp.mpf:
    """First root of the segment matching equation; args are e, i1, l1, n1, i2, l2, n2."""
    e, i1, l1, n1, i2, l2, n2 = args
    hi = min(mp.pi**2 * e * i1 / (4 * l1 * l1 * n1), mp.pi**2 * e * i2 / (4 * l2 * l2 * n2))
    ratio = mp.sqrt(n1 * i2 / (n2 * i1))

    def residual(load: mp.mpf) -> mp.mpf:
        a = mp.sqrt(load * n1 / (e * i1)) * l1
        b = mp.sqrt(load * n2 / (e * i2)) * l2
        return n1 * mp.cos(a) * mp.cos(b) - n2 * ratio * mp.sin(a) * mp.sin(b)

    return mp.findroot(residual, (mp.mpf(0), hi), solver="bisect", maxsteps=1000)


def foundation(e: mp.mpf, inertia: mp.mpf, length: mp.mpf, support: mp.mpf) -> mp.mpf:
    """Minimum over the two integer candidates of the stated mode formula."""
    root = (support * length**4 / (mp.pi**4 * e * inertia)) ** mp.mpf(".25")
    candidate = max(1, int(mp.floor(root)))
    return min(
        mp.pi**2 * e * inertia * m * m / length**2 + support * length**2 / (mp.pi**2 * m * m)
        for m in (candidate, candidate + 1)
    )


FUNCTIONS: dict[str, Callable[..., mp.mpf]] = {
    "euler_load": lambda e, i, length: mp.pi**2 * e * i / length**2,
    "euler_stress": lambda e, slenderness: mp.pi**2 * e / slenderness**2,
    "euler_slenderness": lambda e, stress: mp.pi * mp.sqrt(e / stress),
    "stepped_column_factor": stepped,
    "euler_load_foundation": foundation,
}
POINTS = {
    "euler_load": [(200000, 8, 4), (7, 3, 2), (1, 1, 10)],
    "euler_stress": [(200000, 100), (7, 3), (1, 10)],
    "euler_slenderness": [(200000, 100), (7, 3), (1, 10)],
    "stepped_column_factor": [
        (200, 3, 1, 1, 3, 2, 1),
        (71, 2, 3, 5, 7, 11, 13),
        (5, 2, 1, 3, 7, 4, 2),
    ],
    "euler_load_foundation": [(200, 3, 2, 5), (7, 3, 2, 10000), (1, 1, 10, 9)],
}


def serial(sequence: Sequence[mp.mpf]) -> str:
    """Join numbers with 50 digits, comma separated."""
    return ",".join(mp.nstr(v, 50) for v in sequence)


def main() -> None:
    """Write deterministic references with independent and linked inputs."""
    version = f"Python {platform.python_version()}; mpmath {mp.__version__}; 50 digits"
    rows = [
        f"# uncertain_reference.py v1; {version}",
        "# f64 relative tolerance 1e-9; smooth points, no seam approximations",
        "function\tvalues\tstd_dev\tcorrelation\tgradient\toutput_std_dev",
    ]
    for name, points in POINTS.items():
        for point in points:
            values = tuple(mp.mpf(v) for v in point)
            deviations = tuple(abs(v) / 10000 for v in values)
            function = FUNCTIONS[name]
            gradient = []
            for index in range(len(values)):
                orders = tuple(int(j == index) for j in range(len(values)))
                gradient.append(mp.diff(function, values, orders))
            terms = [g * u for g, u in zip(gradient, deviations, strict=True)]
            for correlated in (False, True):
                # Fully linked inputs test singular PSD matrices and cancellation.
                variance = sum(terms) ** 2 if correlated else sum(t**2 for t in terms)
                label = "linked" if correlated else "identity"
                rows.append(
                    "\t".join(
                        (
                            name,
                            serial(values),
                            serial(deviations),
                            label,
                            serial(gradient),
                            mp.nstr(mp.sqrt(variance), 50),
                        )
                    )
                )
    (ROOT / "tests/data/uncertain_reference.tsv").write_text("\n".join(rows) + "\n")


if __name__ == "__main__":
    main()
