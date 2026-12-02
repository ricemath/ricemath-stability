"""Generate deflection references: O closed forms, S displacement shooting, X numpy."""
import argparse
import importlib
import math
import pathlib
import platform
from collections.abc import Callable

import numpy as np
from mpmath import mpf

mp = importlib.import_module("mpmath")
scipy = importlib.import_module("scipy")
NAMES = tuple("deflection_amplification_" + s for s in
              ("uniform_load", "point_load", "fixed_uniform_load", "fixed_point_load"))


def shooting(p: float, kind: int) -> object:
    """Route S: fourth-order displacement ODE; symmetric midpoint, pinned or clamped start."""
    point, fixed = kind % 2 == 1, kind >= 2
    a = mp.zeros(5)
    a[0, 1], a[1, 2], a[2, 3] = 1, 1, 1
    a[3, 2], a[3, 4] = -mp.mpf(p) * mp.pi**2, 0 if point else 1
    h = mp.expm(a / 2)
    j = 2 if fixed else 1
    system = mp.matrix([[h[1, j], h[1, 3]], [h[3, j], h[3, 3]]])
    rhs = mp.matrix([-h[1, 4], (-mp.mpf(1)/2 if point else 0) - h[3, 4]])
    first, shear = mp.lu_solve(system, rhs)
    state = mp.matrix([0, 0, 0, shear, 1])
    state[j] = first
    baseline = (mp.mpf(5)/384, mp.mpf(1)/48, mp.mpf(1)/384, mp.mpf(1)/192)[kind]
    return (h * state)[0] / baseline


def ratio(u: mpf | np.floating, cos: Callable, tan: Callable, *, uniform: bool) -> mpf | np.floating | int:
    """Evaluate closed forms for O and independently rounded float64 X."""
    if u == 0:
        return 1
    return 24*(1/cos(u)-1-u*u/2)/(5*u**4) if uniform else 3*(tan(u)-u)/u**3


def mirror(p: float, dtype: type[np.float32 | np.float64], kind: int) -> np.floating:
    """Type-rounded stable mirror; recurrence coefficients checked against Taylor below."""
    f = dtype
    u = f(np.pi/2)*np.sqrt(f(p))
    if kind >= 2:
        u = u*f(0.5)
    z, term, total = u*u, f(1), f(1)
    if u > 1:
        return (f(24)*(f(1)/np.cos(u)-f(1)-z*f(0.5))/(f(5)*z*z) if kind == 0
                else f(3)*(np.tan(u)-u)/(u*z))
    for n in range(1, 17):
        m = 2*n+2
        b = (m+2)*(m+1)
        num, den = (b-2, (m*(m-1)-2)*b) if kind == 0 else (n+1, n*(2*n+2)*(2*n+3))
        term = -term*z*f(num)/f(den)
        following = total+term
        if following == total:
            break
        total = following
    return total/np.cos(u)


def write(dtype: type[np.float32 | np.float64], date: str) -> None:
    """Generate data only after O/S agreement; derive bounds from the float mirror."""
    rows, eps = [], float(np.finfo(dtype(0)).eps)
    for kind, name in enumerate(NAMES):
        limit = 1 if kind < 2 else 4
        for raw in (0, 0.406, limit-0.001):
            p = float(dtype(raw))
            u = mp.pi/2*mp.sqrt(mp.mpf(p))/(2 if kind >= 2 else 1)
            o = mp.mpf(ratio(u, mp.cos, mp.tan, uniform=kind == 0))
            if abs(o-shooting(p, kind)) > mp.mpf("1e-30")*abs(o):
                msg = f"O/S disagree: {name}, {p}"
                raise ValueError(msg)
            v = np.pi/2*np.sqrt(p)/(2 if kind >= 2 else 1)
            x = float(ratio(v, np.cos, np.tan, uniform=kind == 0))
            value = float(o)
            error = abs(float(mirror(p, dtype, kind))-value)/(eps*abs(value))
            k = 2**math.ceil(math.log2(max(16, 4*error)))
            rows.append(f"{name}\t-\tp{raw}\t{p!r}\t0\t-\t{value!r}\t{abs(value)!r}\t{k}\t{x!r}")
        rows.extend(f"{name}\t-\tinvalid\t{float(dtype(p))!r}\t0\tInvalidInput:p\tnan\tnan\tnan\t-"
                    for p in (-0.001, float(limit), math.nan, math.inf))
    header = ("# generator: tools/oracle/gen_beamcolumn_deflection.py 1.0; "
              f"python {platform.python_version()}; "
              f"mpmath {mp.__version__}; numpy {np.__version__}; "
              f"scipy {scipy.__version__}; date {date}; "
              f"{dtype.__name__}; inputs rounded to type; O/S precision 60 decimal digits\n"
              "# O: closed forms; S: expm displacement and linear solve, agreement 1e-30; "
              "X: numpy float64; "
              "bound: |y-o| <= k eps scale; scale=|o|; k=smallest power of two "
              ">= max(16,4*mirror_error/(eps*scale)); "
              "|y-x| <= k eps scale + |x-o|\n"
              "function\tmethod\tcase\targs\tindex\terror\to\tscale\tk\tx\n")
    suffix = "_f32" if dtype == np.float32 else ""
    path = (pathlib.Path(__file__).resolve().parents[2]
            / f"tests/data/beamcolumn_deflection{suffix}.tsv")
    path.write_text(header+"\n".join(rows)+"\n", encoding="utf-8")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    with mp.workdps(60):
        for uniform in (False, True):
            coeff = mp.taylor((lambda u: (1-mp.cos(u)-u*u*mp.cos(u)/2)*24/5) if uniform
                              else (lambda u: 3*(mp.sin(u)-u*mp.cos(u))), 0, 36)
            term = mp.mpf(1)
            for n in range(17):
                if abs(coeff[2*n+(4 if uniform else 3)]-term) > mp.mpf("1e-50"):
                    msg = "Taylor coefficient mismatch"
                    raise ValueError(msg)
                m, b = 2*n+4, (2*n+6)*(2*n+5)
                term *= (-mp.mpf(b-2)/((m*(m-1)-2)*b) if uniform
                         else -mp.mpf(n+2)/((n+1)*(2*n+4)*(2*n+5)))
        write(np.float64, date)
        write(np.float32, date)
