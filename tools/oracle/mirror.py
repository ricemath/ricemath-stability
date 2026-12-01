"""Float mirror of the stated methods in numpy float64 or float32.

The generator runs each method of the seed code and of the stub docs in the float type and
measures its error against route O. The tolerance factor k of a fixture row is the smallest
power of two at least 4 times that error (in units of eps * scale), and at least 16. The mirror
uses the C library of the host (through numpy) for sin, cos, tan; the crate uses libm; the
factor 4 covers the difference. The mirror is not route X and not route O. A method that gives
an error in the crate gives None here.
"""

from __future__ import annotations

import math

import numpy as np

MAX_STEPS = 2200


class Mirror:
    """The methods in one float type."""

    def __init__(self, dtype: type) -> None:
        """Bind the float type (np.float64 or np.float32)."""
        self.f = dtype
        self.pi = dtype(math.pi)
        self.half_pi = dtype(math.pi / 2)

    def fin(self, v: np.floating) -> np.floating | None:
        """Return v when it is finite, else None (the crate gives NotFinite)."""
        return v if np.isfinite(v) else None

    def bisect(self, fn: object, lo: np.floating, hi: np.floating) -> np.floating:
        """Return the root by the method of src/solve.rs."""
        a, b = lo, hi
        fa, fb = fn(a), fn(b)
        if fa == 0:
            return a
        if fb == 0:
            return b
        if not (fa < 0 < fb):
            msg = f"mirror: no bracket {a} {fa} {b} {fb}"
            raise ValueError(msg)
        half = self.f(0.5)
        for _ in range(MAX_STEPS):
            m = a + (b - a) * half
            if m <= a or m >= b:
                return a if abs(fa) <= abs(fb) else b
            fm = fn(m)
            if fm < 0:
                a, fa = m, fm
            elif fm > 0:
                b, fb = m, fm
            elif fm == 0:
                return m
            else:
                msg = "mirror: NaN"
                raise ValueError(msg)
        msg = "mirror: no convergence"
        raise ValueError(msg)

    # ---- seed: Euler and the secant formula ------------------------------------------------

    def euler_load(self, e: float, i: float, span: float) -> np.floating | None:
        """Return the Euler load by the method of src/euler.rs."""
        f = self.f
        q = self.pi / f(span)
        return self.fin(q * q * f(e) * f(i))

    def euler_stress(self, e: float, lam: float) -> np.floating | None:
        """Return the Euler stress."""
        f = self.f
        q = self.pi / f(lam)
        return self.fin(q * q * f(e))

    def euler_slenderness(self, e: float, s: float) -> np.floating | None:
        """Return pi (sqrt(e) / sqrt(s))."""
        f = self.f
        return self.fin(self.pi * (np.sqrt(f(e)) / np.sqrt(f(s))))

    def secant_max(self, sig: float, e: float, lam: float, ecc: float) -> np.floating | None:
        """Return the secant formula by the method of src/secant.rs."""
        f = self.f
        sig, e, lam, ecc = f(sig), f(e), f(lam), f(ecc)
        u = lam * f(0.5) * np.sqrt(sig / e)
        c = np.cos(u)
        if u >= self.half_pi or c <= 0:
            return None
        return self.fin(sig * (f(1) + ecc / c))

    def secant_yield(self, sy: float, e: float, lam: float, ecc: float) -> np.floating | None:
        """Return the inverse of the secant formula by the method of src/secant.rs."""
        f = self.f
        sy, e, lam, ecc = f(sy), f(e), f(lam), f(ecc)
        q = self.pi / lam
        se = q * q * e
        hi = min(se, sy)
        h = lam * f(0.5)

        def g(s: np.floating) -> np.floating:
            return (s - sy) * np.cos(h * np.sqrt(s / e)) + s * ecc
        if g(hi) <= 0:
            return hi
        return self.fin(self.bisect(g, f(0), hi))

    # ---- Johnson and Rankine-Gordon --------------------------------------------------------

    def johnson_transition(self, sy: float, e: float) -> np.floating | None:
        """Return pi sqrt(2 e) / sqrt(sy)."""
        f = self.f
        return self.fin(self.pi * np.sqrt(f(2) * f(e)) / np.sqrt(f(sy)))

    def johnson(self, sy: float, e: float, lam: float) -> np.floating | None:
        """Return the Johnson stress by the method of the stub doc of src/johnson.rs."""
        f = self.f
        sy, e, lam = f(sy), f(e), f(lam)
        lt = self.pi * np.sqrt(f(2) * e) / np.sqrt(sy)
        if not np.isfinite(lt):
            return None
        if lam <= lt:
            t = lam / lt
            return self.fin(sy * (f(1) - f(0.5) * t * t))
        q = self.pi / lam
        return self.fin(q * q * e)

    def rankine(self, sy: float, e: float, lam: float) -> np.floating | None:
        """Return the Rankine-Gordon stress."""
        f = self.f
        sy, e, lam = f(sy), f(e), f(lam)
        q = lam / self.pi
        return self.fin(sy / (f(1) + sy / e * q * q))

    # ---- alignment chart -------------------------------------------------------------------

    def k_braced(self, ga: float, gb: float) -> np.floating | None:
        """Return K (braced) by the method of the stub doc of src/alignment.rs."""
        f = self.f
        ga, gb = f(ga), f(gb)
        a = ga * gb * f(0.25)
        b = (ga + gb) * f(0.5)

        def fn(x: np.floating) -> np.floating:
            s, c = np.sin(x), np.cos(x)
            xs = x * s
            return -(a * x * x * xs + b * (xs - x * x * c) + f(2) * (f(1) - c) - xs)
        x = self.bisect(fn, self.pi, f(2) * self.pi)
        return self.fin(self.pi / x)

    def k_sway(self, ga: float, gb: float) -> np.floating | None:
        """Return K (sway) by the method of the stub doc of src/alignment.rs."""
        f = self.f
        ga, gb = f(ga), f(gb)

        def fn(x: np.floating) -> np.floating:
            sc = np.sin(x) / x if x > 0 else f(1)
            return (ga * gb * x * x - f(36)) * sc - f(6) * (ga + gb) * np.cos(x)
        x = self.bisect(fn, f(0), self.pi)
        return self.fin(self.pi / x)

    # ---- torsional and flexural-torsional --------------------------------------------------

    def torsional(self, e: float, g: float, j: float, cw: float, lz: float,
                  r0: float) -> np.floating | None:
        """Return the torsional buckling load."""
        f = self.f
        e, g, j, cw, lz, r0 = (f(v) for v in (e, g, j, cw, lz, r0))
        q = self.pi / lz
        return self.fin((g * j + q * q * e * cw) / r0 / r0)

    def ft_symmetric(self, py: float, pz: float, h: float) -> np.floating | None:
        """Return the smaller root of h P^2 - (Py + Pz) P + Py Pz (stable form)."""
        f = self.f
        py, pz, h = f(py), f(pz), f(h)
        d = np.hypot(py - pz, f(2) * np.sqrt(f(1) - h) * np.sqrt(py) * np.sqrt(pz))
        w = (py + pz) + d
        return self.fin(f(2) * (py / w) * pz)

    def ft_general(self, px: float, py: float, pz: float, x0: float, y0: float,
                   r0: float) -> np.floating | None:
        """Return the smallest root of the cubic by the method of src/torsional.rs."""
        f = self.f
        px, py, pz, x0, y0, r0 = (f(v) for v in (px, py, pz, x0, y0, r0))
        m = min(px, py, pz)
        xr, yr, zr = px / m, py / m, pz / m
        a = (x0 / r0) * (x0 / r0)
        b = (y0 / r0) * (y0 / r0)
        if a + b >= 1:
            return None

        def fn(t: np.floating) -> np.floating:
            return (t - xr) * (t - yr) * (t - zr) - t * t * (a * (t - yr) + b * (t - xr))
        return self.fin(self.bisect(fn, f(0), f(1)) * m)

    # ---- lateral-torsional buckling --------------------------------------------------------

    def ltb(self, e: float, g: float, iy: float, j: float, cw: float, span: float, k: float,
            kw: float) -> np.floating | None:
        """Return M_cr by the method of src/ltb.rs."""
        f = self.f
        e, g, iy, j, cw, span, k, kw = (f(v) for v in (e, g, iy, j, cw, span, k, kw))
        q = self.pi / (k * span)
        qw = self.pi / (kw * span)
        return self.fin(q * np.sqrt(e * iy) * np.sqrt(g * j + qw * qw * e * cw))

    def ltb_length(self, e: float, g: float, iy: float, j: float, cw: float,
                   m: float) -> np.floating | None:
        """Return the span with M_cr = m by the method of src/ltb.rs."""
        f = self.f
        e, g, iy, j, cw, m = (f(v) for v in (e, g, iy, j, cw, m))
        gj = g * j
        d = np.hypot(gj, f(2) * m * np.sqrt(cw / iy))
        return self.fin(self.pi / m * np.sqrt(e * iy) * np.sqrt((gj + d) * f(0.5)))

    # ---- plates ----------------------------------------------------------------------------

    def plate_k(self, alpha: float) -> list | None:
        """Return [k, m] by the method of src/plate.rs."""
        f = self.f
        al = f(alpha)
        m0 = max(f(1), np.floor(al))
        m1 = m0 + f(1)

        def kk(m: np.floating) -> np.floating:
            v = m / al + al / m
            return v * v
        k0, k1 = kk(m0), kk(m1)
        out = [k1, m1] if k1 < k0 else [k0, m0]
        return out if np.isfinite(out[0]) else None

    def plate_biaxial(self, alpha: float, phi: float) -> list | None:
        """Return [k, m] by the method of src/plate.rs."""
        f = self.f
        al, ph = f(alpha), f(phi)
        x = al * np.sqrt(max(f(0), f(1) - f(2) * ph))
        m0 = max(f(1), np.floor(x))
        m1 = m0 + f(1)

        def kk(m: np.floating) -> np.floating:
            mu = (m / al) * (m / al)
            den = mu + ph
            if den <= 0:
                return f(np.inf)
            return (mu + f(1)) * (mu + f(1)) / den
        k0, k1 = kk(m0), kk(m1)
        out = [k1, m1] if k1 < k0 else [k0, m0]
        return out if np.isfinite(out[0]) else None

    def plate_stress(self, k: float, e: float, nu: float, t: float,
                     b: float) -> np.floating | None:
        """Return the critical plate stress."""
        f = self.f
        k, e, nu, t, b = (f(v) for v in (k, e, nu, t, b))
        r = t / b
        return self.fin(k * (self.pi * self.pi) * e / (f(12) * ((f(1) - nu) * (f(1) + nu)))
                        * r * r)

    # ---- beam-columns ----------------------------------------------------------------------

    def amp_uniform(self, p: float) -> np.floating | None:
        """Return the uniform-load amplification by the method of src/beamcolumn.rs."""
        f = self.f
        u = self.half_pi * np.sqrt(f(p))
        h = u * f(0.5)
        s = np.sin(h) / h if h > 0 else f(1)
        return self.fin(s * s / np.cos(u))

    def amp_point(self, p: float) -> np.floating | None:
        """Return the point-load amplification."""
        f = self.f
        u = self.half_pi * np.sqrt(f(p))
        return self.fin(np.tan(u) / u if u > 0 else f(1))

    def amp_end(self, p: float, beta: float) -> np.floating | None:
        """Return the end-moment amplification."""
        f = self.f
        bt = f(beta)
        u = self.half_pi * np.sqrt(f(p))
        if bt > np.cos(f(2) * u):
            sn = np.sin(u)
            num = np.sqrt((f(1) - bt) * (f(1) - bt) + f(4) * bt * (sn * sn))
            return self.fin(num / (f(2) * sn * np.cos(u)))
        return f(1)
