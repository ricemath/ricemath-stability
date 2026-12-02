"""Generate free-edge plate data: O bisection, S determinant, X brentq, float mirror."""

import argparse
import importlib
import math
import pathlib
import platform
import sys

import numpy as np

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
mp = importlib.import_module("mpmath")
scipy = importlib.import_module("scipy")
brentq = importlib.import_module("scipy.optimize").brentq
fo = importlib.import_module("formulas")
mi = importlib.import_module("mirror")
ROOT = pathlib.Path(__file__).resolve().parents[2]
NAME = "plate_k_compression_free_edge"
STEPS = 64


def pole_free(k: object, alpha: object, nu: object, m: int = 1) -> object:
    """B (A^2 - nu q^2)^2 tanh(A) cos(B) - A (B^2 + nu q^2)^2 sin(B)."""
    q = m*mp.pi/alpha
    s = mp.pi*mp.sqrt(k)
    a = mp.sqrt(s*q + q*q)
    b = mp.sqrt(max(s*q - q*q, mp.mpf(0)))
    return (b*(a*a - nu*q*q)**2*mp.tanh(a)*mp.cos(b)
            - a*(b*b + nu*q*q)**2*mp.sin(b))


def determinant(k: object, alpha: object, nu: object, m: int) -> object:
    """4x4 boundary determinant: Y=Y''=0 at y=0; Y''-nu q^2 Y=0, Y'''-(2-nu) q^2 Y'=0 at y=1."""
    q = m*mp.pi/alpha
    s = mp.pi*mp.sqrt(k)
    a = mp.sqrt(s*q + q*q)
    b = mp.sqrt(s*q - q*q)
    ch, sh, c, sn = mp.cosh(a), mp.sinh(a), mp.cos(b), mp.sin(b)
    n2 = nu*q*q
    t2 = (2 - nu)*q*q
    return mp.det(mp.matrix([
        [1, 0, 1, 0],
        [a*a, 0, -b*b, 0],
        [(a*a - n2)*ch, (a*a - n2)*sh, (-b*b - n2)*c, (-b*b - n2)*sn],
        [(a**3 - t2*a)*sh, (a**3 - t2*a)*ch, (b**3 + t2*b)*sn, (-b**3 - t2*b)*c]]))


def grid(lo: float, hi: float, ratio: float, dtype: type) -> list:
    """The scan points of the crate: lo*ratio, then repeated products, last point hi."""
    pts, k = [], dtype(lo)*dtype(ratio)
    pts.append(k)
    for step in range(2, STEPS + 1):
        k = dtype(hi) if step == STEPS else dtype(k*dtype(ratio))
        pts.append(k)
    return pts


def first_bracket(fun: object, pts: list) -> tuple | None:
    """First pair of neighbouring scan points with a sign change (or a zero)."""
    for p, n in zip(pts, pts[1:], strict=False):
        fp, fn = fun(p), fun(n)
        if fp == 0 or (fp < 0 < fn) or (fp > 0 > fn):
            return p, n
    return None


def reference(alpha: float, nu: float) -> tuple[float, float, float] | None:
    """Return (O, S, X) or None when the lowest root is outside the interval."""
    a, v = fo.mpf(alpha), fo.mpf(nu)
    lo, hi = 1/(a*a), (a + 1/a)**2
    ratio = mp.mpf(math.exp(math.log(float(hi/lo))/STEPS))
    pts = [lo*ratio]
    for step in range(2, STEPS + 1):
        pts.append(hi if step == STEPS else pts[-1]*ratio)
    br = first_bracket(lambda k: pole_free(k, a, v), pts)
    sbr = first_bracket(lambda k: determinant(k, a, v, 1), pts)
    if br is None or sbr is None:
        assert br is None and sbr is None, (alpha, nu, br, sbr)
        return None
    sign = 1 if pole_free(br[0], a, v) < 0 else -1
    o = fo.bisect(lambda k: sign*pole_free(k, a, v), br[0], br[1])
    s = mp.findroot(lambda k: determinant(k, a, v, 1), br, solver="anderson",
                    tol=mp.mpf("1e-50"), maxsteps=200)
    assert abs(o - s) < mp.mpf("1e-30")*o, (alpha, nu, o, s)
    for m in (2, 3, 4):
        lo_m, hi_m = (m*m)/(a*a), (a/m + m/a)**2
        ratio_m = mp.mpf(math.exp(math.log(float(hi_m/lo_m))/STEPS))
        pts_m = [lo_m*ratio_m]
        for step in range(2, STEPS + 1):
            pts_m.append(hi_m if step == STEPS else pts_m[-1]*ratio_m)
        bm = first_bracket(lambda k, m=m: determinant(k, a, v, m), pts_m)
        if bm is not None:
            sm = mp.findroot(lambda k, m=m: determinant(k, a, v, m), bm,
                             solver="anderson", tol=mp.mpf("1e-50"), maxsteps=200)
            assert sm > o*(1 - mp.mpf("1e-30")), (alpha, nu, m, sm, o)
    xf = [float(p) for p in pts]
    xbr = first_bracket(lambda k: float(pole_free(mp.mpf(k), a, v)), xf)
    x = brentq(lambda k: float(pole_free(mp.mpf(k), a, v)), *xbr,
               xtol=1e-300, rtol=4*np.finfo(float).eps)
    return float(o), float(s), float(x)


def mirror(alpha: float, nu: float, dtype: type) -> float | None:
    """Numpy float mirror of the crate: scan, orientation, bisection, operation order."""
    f, a, n, pi = dtype, dtype(alpha), dtype(nu), dtype(math.pi)
    lo = f(1)/(a*a)
    hi = (a + f(1)/a)*(a + f(1)/a)
    ratio = f(math.exp(math.log(float(hi)/float(lo))/STEPS))

    def fun(k: np.floating) -> np.floating:
        q = pi/a
        s = pi*np.sqrt(k)
        av = np.sqrt(s*q + q*q)
        bv = np.sqrt(max(s*q - q*q, f(0)))
        u = av*av - n*q*q
        w = bv*bv + n*q*q
        return bv*(u*u)*f(np.tanh(float(av)))*np.cos(bv) - av*(w*w)*np.sin(bv)

    pts = grid(float(lo), float(hi), float(ratio), f)
    pts = [lo*ratio] + pts[1:]
    k = pts[0]
    for step in range(2, STEPS + 1):
        k = hi if step == STEPS else k*ratio
        pts[step - 1] = k
    br = first_bracket(fun, pts)
    if br is None:
        return None
    sign = f(1) if fun(br[0]) < 0 else f(-1)
    if fun(br[0]) == 0:
        return float(br[0])
    return float(mi.Mirror(dtype).bisect(lambda x: sign*fun(x), br[0], br[1]))


def write(dtype: type, date: str) -> None:
    """Generate value rows and error rows."""
    rows = []
    for alpha in (0.1, 0.5, 1, 2, 5, 20, 1e3, 1e6):
        for nu in (0, 0.3, 0.5, -0.5):
            a, n = float(dtype(alpha)), float(dtype(nu))
            ref = reference(a, n)
            measured = mirror(a, n, dtype)
            args = f"{a!r},{n!r}"
            if ref is None:
                assert measured is None, (alpha, nu, measured)
                rows.append([NAME, "-", f"a{alpha}n{nu}", args, "0",
                             "InvalidInput:alpha", "-", "-", "-", "-"])
                continue
            assert measured is not None, (alpha, nu)
            o, _, x = ref
            error = abs(measured - o)/(np.finfo(dtype).eps*abs(o))
            k = 2.0**math.ceil(math.log2(max(16, 4*error)))
            rows.append([NAME, "-", f"a{alpha}n{nu}", args, "0", "-",
                         repr(o), repr(abs(o)), repr(k), repr(x)])
    errors = [(0.0, 0.3, "InvalidInput:alpha"), (math.nan, 0.3, "InvalidInput:alpha"),
              (2.0, 0.6, "InvalidInput:nu"), (2.0, -1.0, "InvalidInput:nu")]
    for a, n, error in errors:
        rows.append([NAME, "-", f"error{len(rows)}", f"{a!r},{n!r}", "0", error,
                     "-", "-", "-", "-"])
    header = [("# generator: tools/oracle/gen_plate_free.py 1.0; "
               f"python {platform.python_version()}; mpmath {mp.__version__}; "
               f"numpy {np.__version__}; scipy {scipy.__version__}; date {date}"),
              f"# {dtype.__name__}; inputs rounded to type; O/S precision {fo.DPS} decimal digits",
              "# O: scalar bisection of the pole-free equation; S: 4x4 boundary determinant, m=1..4",
              "# O/S agreement 1e-30; S shows m=1 governs; no root in the interval: error row",
              "# bound: |y-o| <= k eps scale; scale=|o|; eps of input type",
              "# k: smallest power of two >= max(16, 4 * mirror error/(eps scale))",
              "# X: scipy brentq of the pole-free equation; |y-x| <= k eps scale + |x-o|",
              "function\tmethod\tcase\targs\tindex\terror\to\tscale\tk\tx"]
    suffix = "_f32" if dtype is np.float32 else ""
    (ROOT / "tests" / "data" / f"plate_free{suffix}.tsv").write_text(
        "\n".join([*header, *("\t".join(row) for row in rows)])+"\n", encoding="utf-8")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    write(np.float64, date)
    write(np.float32, date)
