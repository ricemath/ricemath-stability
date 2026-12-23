"""Generate 50-digit uncertainty references from the Euler specifications.

No Rust code is read or called. Gradients are mpmath numerical derivatives of the
equations of spec/euler.yaml, the stepped column and the foundation, not floating
differences in the library. Run explicitly; tests only replay the resulting TSV.
"""

import platform
from collections.abc import Callable, Sequence
from pathlib import Path
from typing import Any, TypeAlias

import mpmath as mp

Num: TypeAlias = Any
ROOT = Path(__file__).resolve().parents[2]
mp.mp.dps = 50


def stepped(*args: Num) -> Num:
    """First root of the segment matching equation; args are e, i1, l1, n1, i2, l2, n2."""
    e, i1, l1, n1, i2, l2, n2 = args
    hi = min(
        mp.pi**2 * e * i1 / (4 * l1 * l1 * n1), mp.pi**2 * e * i2 / (4 * l2 * l2 * n2)
    )
    ratio = mp.sqrt(n1 * i2 / (n2 * i1))

    def residual(load: Num) -> Num:
        a = mp.sqrt(load * n1 / (e * i1)) * l1
        b = mp.sqrt(load * n2 / (e * i2)) * l2
        return n1 * mp.cos(a) * mp.cos(b) - n2 * ratio * mp.sin(a) * mp.sin(b)

    return mp.findroot(residual, (mp.mpf(0), hi), solver="bisect", maxsteps=1000)


def foundation(e: Num, inertia: Num, length: Num, support: Num) -> Num:
    """Minimum over the two integer candidates of the stated mode formula."""
    root = (support * length**4 / (mp.pi**4 * e * inertia)) ** mp.mpf(".25")
    candidate = max(1, int(mp.floor(root)))
    return min(
        mp.pi**2 * e * inertia * m * m / length**2
        + support * length**2 / (mp.pi**2 * m * m)
        for m in (candidate, candidate + 1)
    )


FUNCTIONS: dict[str, Callable[..., Num]] = {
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


def _u(p: Num, scale: Num) -> Num:
    """Return u = scale * (pi / 2) sqrt(p), the argument of the closed forms."""
    return scale * mp.pi / 2 * mp.sqrt(p)


def end_moments(p: Num, beta: Num) -> Num:
    """Return the closed form of the branch where the largest moment is in the span."""
    u = _u(p, ONE)
    return mp.sqrt(beta**2 - 2 * beta * mp.cos(2 * u) + 1) / mp.sin(2 * u)


def johnson(sy: Num, e: Num, lam: Num) -> Num:
    """Return the parabola up to the transition slenderness, Euler above it."""
    lt = mp.pi * mp.sqrt(2 * e / sy)
    return sy * (1 - (lam / lt) ** 2 / 2) if lam <= lt else mp.pi**2 * e / lam**2


def tangent(e: Num, s02: Num, n: Num, sigma: Num) -> Num:
    """Return the tangent modulus of the Ramberg-Osgood curve."""
    return e / (1 + mp.mpf("0.002") * n * (e / s02) * (sigma / s02) ** (n - 1))


def fixed_end(p: Num) -> Num:
    """Return the fixed-end moment amplification at the end, uniform load."""
    u = _u(p, ONE)
    return 3 * (mp.sin(u) - u * mp.cos(u)) / (u**2 * mp.sin(u))


def fixed_mid(p: Num) -> Num:
    """Return the fixed-end moment amplification at mid-span, uniform load."""
    u = _u(p, ONE)
    return 6 * (u - mp.sin(u)) / (u**2 * mp.sin(u))


def tan_ratio(p: Num, scale: Num) -> Num:
    """Return the deflection ratio 3 (tan u - u) / u^3."""
    u = _u(p, scale)
    return 3 * (mp.tan(u) - u) / u**3


ONE = mp.mpf(1)
HALF = mp.mpf(1) / 2
BEAM = {
    "amplification_uniform_load": lambda p: (
        2 * (mp.sec(_u(p, ONE)) - 1) / _u(p, ONE) ** 2
    ),
    "amplification_point_load": lambda p: mp.tan(_u(p, ONE)) / _u(p, ONE),
    "amplification_end_moments": end_moments,
    "amplification_fixed_uniform_end": fixed_end,
    "amplification_fixed_uniform_mid": fixed_mid,
    "amplification_fixed_point_load": lambda p: mp.tan(_u(p, HALF)) / _u(p, HALF),
    "deflection_amplification_uniform_load": lambda p: (
        24 * (mp.sec(_u(p, ONE)) - 1 - _u(p, ONE) ** 2 / 2) / (5 * _u(p, ONE) ** 4)
    ),
    "deflection_amplification_point_load": lambda p: tan_ratio(p, ONE),
    "deflection_amplification_fixed_uniform_load": lambda p: tan_ratio(p, HALF),
    "deflection_amplification_fixed_point_load": lambda p: tan_ratio(p, HALF),
}
FUNCTIONS.update(BEAM)
FUNCTIONS.update(
    {
        "johnson_transition": lambda sy, e: mp.pi * mp.sqrt(2 * e / sy),
        "johnson_stress": johnson,
        "rankine_stress": lambda sy, e, lam: sy / (1 + sy * lam**2 / (mp.pi**2 * e)),
        "tangent_modulus": tangent,
    }
)
POINTS.update(
    {
        name: [(0.05,), (0.3,), (0.9,)]
        for name in BEAM
        if "fixed" not in name and name != "amplification_end_moments"
    }
)
POINTS.update({name: [(0.2,), (2.5,), (3.5,)] for name in BEAM if "fixed" in name})
POINTS["amplification_end_moments"] = [(0.3, 0.5), (0.6, 0.2), (0.7, -0.5)]
POINTS.update(
    {
        "johnson_transition": [(250, 200000), (7, 3)],
        "johnson_stress": [
            (250, 200000, 50),
            (250, 200000, 200),
            (1, 1, 2),
            (1, 1, 10),
        ],
        "rankine_stress": [(250, 200000, 50), (7, 3, 2)],
        "tangent_modulus": [
            (200000, 250, 5, 100),
            (7, 3, 2, 1),
            (200000, 250, 10, 200),
        ],
    }
)


def ltb_moment(*args: Num) -> Num:
    """Return the elastic critical moment; args e, g, iy, j, cw, l, k, kw."""
    e, g, iy, j, cw, span, k, kw = args
    warping = mp.pi**2 * e * cw / (kw * span) ** 2
    return mp.pi / (k * span) * mp.sqrt(e * iy * (g * j + warping))


def ltb_length(*args: Num) -> Num:
    """Return the span of a given moment: the root of a quadratic in u = pi^2/l^2."""
    e, g, iy, j, cw, m = args
    a, b, c = e * iy * e * cw, e * iy * g * j, -(m**2)
    u = (-b + mp.sqrt(b * b - 4 * a * c)) / (2 * a)
    return mp.pi / mp.sqrt(u)


def ltb_mono(*args: Num) -> Num:
    """Return the monosymmetric critical moment; args e, g, iy, j, cw, beta, l."""
    e, g, iy, j, cw, beta, span = args
    py = mp.pi**2 * e * iy / span**2
    a = beta / 2
    return py * (a + mp.sqrt(a * a + cw / iy + g * j / py))


def plate_stress(k: Num, e: Num, nu: Num, t: Num, b: Num) -> Num:
    """Return the elastic critical plate stress."""
    return k * mp.pi**2 * e / (12 * (1 - nu**2)) * (t / b) ** 2


FUNCTIONS.update(
    {
        "ltb_moment": ltb_moment,
        "ltb_length": ltb_length,
        "ltb_moment_monosymmetric": ltb_mono,
        "torsional_load": lambda e, g, j, cw, lz, r0: (
            (g * j + mp.pi**2 * e * cw / lz**2) / r0**2
        ),
        "plate_critical_stress": plate_stress,
    }
)
POINTS.update(
    {
        "ltb_moment": [
            (200000, 80000, 1e6, 1e4, 1e10, 3000, 1, 1),
            (7, 3, 2, 1, 5, 4, 0.7, 0.5),
        ],
        "ltb_length": [(200000, 80000, 1e6, 1e4, 1e10, 1e8), (7, 3, 2, 1, 5, 2)],
        "ltb_moment_monosymmetric": [
            (200000, 80000, 1e6, 1e4, 1e10, 50, 3000),
            (200000, 80000, 1e6, 1e4, 1e10, -50, 3000),
            (7, 3, 2, 1, 5, 0.5, 4),
        ],
        "torsional_load": [(200000, 80000, 1e4, 1e10, 3000, 50), (7, 3, 2, 5, 4, 1.5)],
        "plate_critical_stress": [(4, 200000, 0.3, 10, 200), (6.97, 7, -0.2, 3, 5)],
    }
)


def _root(function: Callable[[Num], Num], low: Num, high: Num) -> Num:
    """Return the root of `function` between two bracketing points."""
    return mp.findroot(function, (low, high), solver="illinois", verify=False)


def tangent_stress(e: Num, s02: Num, n: Num, lam: Num) -> Num:
    """Return the tangent modulus buckling stress: the root of s/e + a (s/s02)^n = (pi/lam)^2."""
    target = (mp.pi / lam) ** 2
    a = mp.mpf("0.002") * n
    upper = min(target * e, s02 * (target / a) ** (1 / n))
    return _root(lambda s: s / e + a * (s / s02) ** n - target, 0, upper)


def plate_comp(alpha: Num) -> Num:
    """Return the simply supported coefficient: the smaller of the two neighbouring modes."""
    m0 = max(int(mp.floor(alpha)), 1)
    return min((m / alpha + alpha / m) ** 2 for m in (m0, m0 + 1))


def plate_biax(alpha: Num, phi: Num) -> Num:
    """Return the coefficient under a cross stress `phi`: the smaller of two neighbouring modes."""
    x = alpha * mp.sqrt(max(1 - 2 * phi, 0))
    m0 = max(int(mp.floor(x)), 1)

    def mode(m: int) -> Num:
        mu = (m / alpha) ** 2
        return (mu + 1) ** 2 / (mu + phi) if mu + phi > 0 else mp.inf

    return min(mode(m0), mode(m0 + 1))


def clamped_mode(alpha: Num, m: int) -> Num:
    """Return the clamped unloaded edge coefficient of mode `m`."""
    q = mp.pi * m / (2 * alpha)

    def residual(z: Num) -> Num:
        r = mp.sqrt(z * z + 2 * q * q)
        return -(z / r * mp.sin(z) + mp.tanh(r) * mp.cos(z))

    z = _root(residual, mp.pi / 2, mp.pi)
    return (2 / mp.pi * (z * z / q + q)) ** 2


def plate_clamped(alpha: Num) -> Num:
    """Return the smallest clamped coefficient over the modes near alpha/m = 0.66."""
    centre = max(int(mp.floor(alpha / mp.mpf("0.66"))), 1)
    return min(clamped_mode(alpha, m) for m in range(max(centre - 3, 1), centre + 4))


def plate_free(alpha: Num, nu: Num) -> Num:
    """Return the free edge coefficient: the lowest root on the 64 step search."""
    q = mp.pi / alpha

    def residual(k: Num) -> Num:
        s = mp.pi * mp.sqrt(k)
        a = mp.sqrt(s * q + q * q)
        b = mp.sqrt(max(s * q - q * q, 0))
        u = a * a - nu * q * q
        v = b * b + nu * q * q
        return b * u * u * mp.tanh(a) * mp.cos(b) - a * v * v * mp.sin(b)

    low = 1 / alpha**2
    high = (alpha + 1 / alpha) ** 2
    ratio = (high / low) ** (mp.mpf(1) / 64)
    previous = low * ratio
    for step in range(2, 65):
        current = high if step == 64 else previous * ratio
        if residual(previous) * residual(current) < 0:
            return _root(residual, previous, current)
        previous = current
    message = "no root in the search interval"
    raise ValueError(message)


def flex_sym(py: Num, pz: Num, h: Num) -> Num:
    """Return the symmetric flexural torsional load."""
    d = mp.sqrt((py - pz) ** 2 + 4 * (1 - h) * py * pz)
    return 2 * py * pz / (py + pz + d)


def flex_load(*args: Num) -> Num:
    """Return the lowest root of the coupled flexural torsional cubic."""
    px, py, pz, x0, y0, r0 = args
    a = (x0 / r0) ** 2
    b = (y0 / r0) ** 2

    def cubic(p: Num) -> Num:
        return (p - px) * (p - py) * (p - pz) - p * p * (a * (p - py) + b * (p - px))

    return _root(cubic, 0, min(px, py, pz))


FUNCTIONS.update(
    {
        "tangent_modulus_stress": tangent_stress,
        "plate_k_compression": plate_comp,
        "plate_k_biaxial": plate_biax,
        "plate_k_compression_clamped": plate_clamped,
        "plate_k_compression_free_edge": plate_free,
        "flexural_torsional_symmetric": flex_sym,
        "flexural_torsional_load": flex_load,
    }
)
POINTS.update(
    {
        "tangent_modulus_stress": [(200000, 250, 10, 50), (7, 3, 2, 4)],
        "plate_k_compression": [(1.3,), (3.7,)],
        "plate_k_biaxial": [(1.3, 0.3), (3.7, -0.5)],
        "plate_k_compression_clamped": [(2.0,), (5.3,)],
        "plate_k_compression_free_edge": [(20, 0.3), (2.5, 0.2)],
        "flexural_torsional_symmetric": [(100, 150, 0.8), (7, 3, 0.5)],
        "flexural_torsional_load": [
            (100, 150, 200, 10, 5, 50),
            (7, 3, 5, 0.5, 0.3, 4),
        ],
    }
)


def serial(sequence: Sequence[Num]) -> str:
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
