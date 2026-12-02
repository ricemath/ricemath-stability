"""Generate unequal-end secant O/S/X values and numpy mirror bounds."""

import argparse
import importlib
import math
import pathlib
import platform
import sys
from typing import SupportsFloat

import numpy as np

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
mp = importlib.import_module("mpmath")
scipy = importlib.import_module("scipy")
brentq = importlib.import_module("scipy.optimize").brentq
fo = importlib.import_module("formulas")
mi = importlib.import_module("mirror")
ROOT = pathlib.Path(__file__).resolve().parents[2]


def maximum(args: list, route: str) -> SupportsFloat:
    """O closed form; S exact moment field with stationary point from M'=0; X numpy."""
    s, e, length, a, b = args
    m = np if route == "X" else mp
    u = length/2*m.sqrt(s/e)
    if 0 in (s, b):
        return s
    beta = a/b
    if route == "S":
        k = 2*u
        d = (b-a*mp.cos(k))/mp.sin(k)
        peak = b
        if d*k > 0 and k*(-a*mp.sin(k)+d*mp.cos(k)) < 0:
            t = mp.findroot(lambda t: -a*mp.sin(k*t)+d*mp.cos(k*t),
                            (0, 1), solver="bisect", maxsteps=220)
            peak = max(peak, abs(a*mp.cos(k*t)+d*mp.sin(k*t)))
        return s*(1+peak)
    amp = 1
    if beta > m.cos(2*u):
        amp = m.sqrt((1-beta)**2+4*beta*m.sin(u)**2)/(2*m.sin(u)*m.cos(u))
    return s*(1+b*amp)


def reference(args: list[float], *, inverse: bool) -> tuple[float, float]:
    """High precision O/S agreement and independent scipy inverse."""
    p = list(map(fo.mpf, args))
    if inverse:
        sy, e, length, a, b = p
        hi = min(sy, mp.pi**2*e/length**2)
        # The endpoint-limited root also covers the antisymmetric Euler limit.
        end = sy/(1+b)
        if a == -b or mp.mpf(maximum([min(end, hi*(1-mp.mpf("1e-50"))), *p[1:]], "O")) <= sy:
            o = min(end, hi)
        else:
            o = fo.bisect(lambda s: mp.mpf(maximum([s, *p[1:]], "O"))-sy,
                          mp.mpf(0), hi*(1-mp.mpf("1e-50")))
        if o < hi or hi == sy:
            check = mp.mpf(maximum([o, *p[1:]], "S"))
            assert abs(check-sy) <= mp.mpf("1e-30")*sy, (args, o, check)
        top = min(args[0], math.pi**2*args[1]/args[2]**2)
        if a == -b:
            x = min(args[0]/(1+args[4]), top)
        else:
            x = brentq(lambda s: float(maximum([s, *args[1:]], "X"))-args[0],
                       0, top*(1-1e-12), xtol=1e-13, rtol=4*np.finfo(float).eps)
    else:
        o = mp.mpf(maximum(p, "O"))
        check = mp.mpf(maximum(p, "S"))
        assert abs(o-check) <= mp.mpf("1e-30")*abs(o), (args, o, check)
        x = maximum(args, "X")
    return float(o), float(x)


def mirror(args: list[float], dtype: type, *, inverse: bool) -> float:
    """Float operations, stable hypot amplitude and pole-free inverse residual."""
    f = dtype
    s, e, length, a, b = map(f, args)
    base = mi.Mirror(dtype)
    if a == b and b > 0:
        return float(base.secant_yield(s,e,length,b) if inverse else base.secant_max(s,e,length,b))
    beta = a/b if b else f(0)
    def parts(v: np.floating) -> tuple:
        u = length*f(0.5)*np.sqrt(v/e)
        sn, cs = np.sin(u), np.cos(u)
        return sn, cs, beta > cs*cs-sn*sn
    if not inverse:
        sn, cs, interior = parts(s)
        amp = np.hypot((f(1)+beta)*sn, (f(1)-beta)*cs)/(f(2)*sn*cs) if interior else f(1)
        return float(s*(f(1)+b*amp))
    q = f(math.pi)/length
    hi = min(s, q*q*e)
    if not b or a == -b:
        return float(min(hi, s/(f(1)+b)))
    def residual(v: np.floating) -> np.floating:
        sn, cs, interior = parts(v)
        if interior:
            return (v-s)*(f(2)*sn*cs)+v*b*np.hypot((f(1)+beta)*sn,(f(1)-beta)*cs)
        return (v-s)+v*b
    return float(hi if residual(hi) <= 0 else base.bisect(residual, f(0), hi))


def write(dtype: type, date: str) -> None:
    """Write rounded inputs, all load/beta/eccentricity combinations and invalid inputs."""
    rows = []
    for length in (20, 80, 200):
        for beta in (-1, -0.5, 0, 0.5, 1):
            for b in (1e-6, 0.3, 2):
                for ratio in (0, 0.3, 0.9, 0.9999, None):
                    inverse = ratio is None
                    s = 250 if ratio is None else ratio*math.pi**2*200000/length**2
                    args = [float(dtype(v)) for v in (s, 200000, length, beta*b, b)]
                    o, x = reference(args, inverse=inverse)
                    error = (abs(mirror(args, dtype, inverse=inverse)-o)
                             / (np.finfo(dtype).eps*abs(o))) if o else 0
                    k = 2.0**math.ceil(math.log2(max(16, 4*error)))
                    name = "secant_yield_stress_unequal" if inverse else "secant_max_stress_unequal"
                    rows.append([name, "-", str(len(rows)), ",".join(map(repr,args)), "0", "-",
                                 repr(o), repr(abs(o)), repr(k), repr(x)])
    for inverse in (False, True):
        name = "secant_yield_stress_unequal" if inverse else "secant_max_stress_unequal"
        errors = [(i, v, key) for i, key in enumerate(("yield_stress" if inverse else "sigma",
                  "e", "slenderness", "ecc_a", "ecc_b")) for v in (math.nan, math.inf)]
        errors += [(3, 0.4, "ecc_a"), (3, -0.4, "ecc_a"), (4, -0.1, "ecc_b"),
                   (0, -1, "yield_stress" if inverse else "sigma"),
                   (1, 0, "e"), (2, 0, "slenderness")]
        if not inverse:
            errors.append((0, float(dtype(math.pi))**2*200000/80**2, "sigma"))
        for index, value, key in errors:
            args = [100.0, 200000.0, 80.0, 0.1, 0.3]
            args[index] = float(dtype(value))
            rows.append([name, "-", str(len(rows)), ",".join(map(repr,args)), "0",
                         f"InvalidInput:{key}", "-", "-", "-", "-"])
    header = [("# generator: tools/oracle/gen_secant_unequal.py 1.0; "
               f"python {platform.python_version()}; mpmath {mp.__version__}; "
               f"numpy {np.__version__}; scipy {scipy.__version__}; date {date}"),
              f"# {dtype.__name__}; rounded inputs; O/S 60 digits; agreement 1e-30 relative",
              "# O closed form/bisection; S exact moment field, findroot M'; X numpy/scipy brentq",
              "# |y-o| <= k eps |o|; k smallest power of two >= max(16, 4*mirror error/(eps |o|))",
              "# X: |y-x| <= k eps |o| + |x-o|; zero oracle has exact zero bound",
              "function\tmethod\tcase\targs\tindex\terror\to\tscale\tk\tx"]
    suffix = "_f32" if dtype is np.float32 else ""
    (ROOT/"tests"/"data"/f"secant_unequal{suffix}.tsv").write_text(
        "\n".join([*header, *("\t".join(row) for row in rows)])+"\n", encoding="utf-8")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    write(np.float64, date)
    write(np.float32, date)
