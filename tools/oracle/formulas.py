"""Route O and route S of the fixtures: mpmath at DPS digits.

Route O evaluates the stated formula of each function in mpmath (a root of a stated equation
by an mpmath root search). Route S is a second, independent calculation: a Rayleigh quotient
by quadrature, the matrix exponential of a beam-column equation with a shooting condition, the
determinant of the stability functions of a restrained column, the characteristic equation of
a twist equation, a search over the half-wave numbers. The generator stops when the two routes
differ by more than the stated agreement. No route calls the code of the crate.
"""

from __future__ import annotations

import mpmath as mp

DPS = 60
mp.mp.dps = DPS


def mpf(v: float) -> mp.mpf:
    """Return the exact value of a float as an mpmath number."""
    return mp.mpf(v)


def bisect(f: object, lo: mp.mpf, hi: mp.mpf, steps: int = 400) -> mp.mpf:
    """Return the root of f in [lo, hi] (f(lo) < 0 < f(hi)) by mpmath bisection."""
    flo, fhi = f(lo), f(hi)
    if not (flo < 0 < fhi):
        msg = f"no bracket: f({lo}) = {flo}, f({hi}) = {fhi}"
        raise ValueError(msg)
    for _ in range(steps):
        m = (lo + hi) / 2
        fm = f(m)
        if fm < 0:
            lo = m
        elif fm > 0:
            hi = m
        else:
            return m
    return (lo + hi) / 2


# ---- Euler ---------------------------------------------------------------------------------


def euler_load(e: mp.mpf, i: mp.mpf, span: mp.mpf) -> mp.mpf:
    """Route O: pi^2 E I / L^2."""
    return mp.pi**2 * e * i / span**2


def euler_load_s(e: mp.mpf, i: mp.mpf, span: mp.mpf) -> mp.mpf:
    """Route S: the Rayleigh quotient E I int(y''^2) / int(y'^2) of y = sin(pi x / L)."""
    k = mp.pi / span
    num = mp.quad(lambda x: (k * k * mp.sin(k * x)) ** 2, [0, span])
    den = mp.quad(lambda x: (k * mp.cos(k * x)) ** 2, [0, span])
    return e * i * num / den


def euler_slenderness(e: mp.mpf, stress: mp.mpf) -> mp.mpf:
    """Route O: pi sqrt(E / sigma)."""
    return mp.pi * mp.sqrt(e / stress)


def euler_slenderness_s(e: mp.mpf, stress: mp.mpf) -> mp.mpf:
    """Route S: the root in lambda of E * Rayleigh(lambda) - sigma (log scale bisection)."""
    def f(t: mp.mpf) -> mp.mpf:
        lam = mp.exp(t)
        return stress - euler_load_s(e, 1, lam)
    guess = mp.log(euler_slenderness(e, stress))
    return mp.exp(mp.findroot(f, guess))


# ---- secant formula ------------------------------------------------------------------------


def secant_max(sig: mp.mpf, e: mp.mpf, lam: mp.mpf, ecc: mp.mpf) -> mp.mpf:
    """Route O: sigma (1 + ecc sec(u)), u = (lambda / 2) sqrt(sigma / E)."""
    u = lam / 2 * mp.sqrt(sig / e)
    return sig * (1 + ecc * mp.sec(u))


def midspan_ratio(k: mp.mpf) -> mp.mpf:
    """Return y(1/2) / e of y'' = -k^2 (y + e), y(0) = y(1) = 0 (unit length) by expm shooting."""
    a = mp.matrix([[0, 1, 0], [-k * k, 0, -k * k], [0, 0, 0]])
    full = mp.expm(a)
    half = mp.expm(a / 2)
    # state (y, y', e) with e = 1; y(0) = 0, y'(0) = s; y(1) = full[0,1] s + full[0,2] = 0
    s = -full[0, 2] / full[0, 1]
    return half[0, 1] * s + half[0, 2]


def secant_max_s(sig: mp.mpf, e: mp.mpf, lam: mp.mpf, ecc: mp.mpf) -> mp.mpf:
    """Route S: the moment P (e + y_mid) from the beam-column equation solved by expm."""
    if sig == 0:
        return mp.mpf(0)
    k = lam * mp.sqrt(sig / e)
    return sig * (1 + ecc * (1 + midspan_ratio(k)))


def secant_yield(sy: mp.mpf, e: mp.mpf, lam: mp.mpf, ecc: mp.mpf) -> mp.mpf:
    """Route O: the root below the Euler stress of sigma (1 + ecc sec u) = sy (bisection of g)."""
    se = mp.pi**2 * e / lam**2
    hi = min(sy, se)

    def g(s: mp.mpf) -> mp.mpf:
        return (s - sy) * mp.cos(lam / 2 * mp.sqrt(s / e)) + s * ecc
    return bisect(g, mp.mpf(0), hi)


def secant_yield_s(sy: mp.mpf, e: mp.mpf, lam: mp.mpf, ecc: mp.mpf, start: mp.mpf) -> mp.mpf:
    """Route S: mpmath.findroot (secant method) of the S relation minus sy, from start."""
    return mp.findroot(lambda s: secant_max_s(s, e, lam, ecc) - sy, start)


# ---- Johnson and Rankine-Gordon ------------------------------------------------------------


def johnson_transition(sy: mp.mpf, e: mp.mpf) -> mp.mpf:
    """Route O: pi sqrt(2 E / sy)."""
    return mp.pi * mp.sqrt(2 * e / sy)


def johnson(sy: mp.mpf, e: mp.mpf, lam: mp.mpf) -> mp.mpf:
    """Route O: the Johnson parabola up to the transition, Euler above it."""
    if lam <= johnson_transition(sy, e):
        return sy - sy**2 / (4 * mp.pi**2 * e) * lam**2
    return mp.pi**2 * e / lam**2


def johnson_tangency(sy: mp.mpf, e: mp.mpf) -> tuple[mp.mpf, mp.mpf]:
    """Route S: (b, lambda_t) of the parabola sy - b lambda^2 that touches the Euler curve.

    Solved by mpmath.findroot of the two touch conditions (same value, same slope) in log
    variables; the closed form is not used.
    """
    pe = mp.pi**2 * e

    def eqs(lb: mp.mpf, ll: mp.mpf) -> list[mp.mpf]:
        b, lt = mp.exp(lb), mp.exp(ll)
        return [(sy - b * lt**2) / (pe / lt**2) - 1, (b * lt) / (pe / lt**3) - 1]
    lb, ll = mp.findroot(eqs, (mp.log(sy * sy / (40 * e)), mp.log(mp.mpf("4.4") * mp.sqrt(e / sy))))
    return mp.exp(lb), mp.exp(ll)


def johnson_s(sy: mp.mpf, e: mp.mpf, lam: mp.mpf) -> mp.mpf:
    """Route S of johnson_stress: the parabola from johnson_tangency."""
    b, lt = johnson_tangency(sy, e)
    if lam <= lt:
        return sy - b * lam**2
    return mp.pi**2 * e / lam**2


def rankine(sy: mp.mpf, e: mp.mpf, lam: mp.mpf) -> mp.mpf:
    """Route O: sy / (1 + sy lambda^2 / (pi^2 E))."""
    return sy / (1 + sy * lam**2 / (mp.pi**2 * e))


def rankine_s(sy: mp.mpf, e: mp.mpf, lam: mp.mpf) -> mp.mpf:
    """Route S: 1 / (1 / sy + 1 / sigma_euler) with sigma_euler by the Rayleigh quotient."""
    if lam == 0:
        return sy
    return 1 / (1 / sy + 1 / euler_load_s(e, 1, lam))


# ---- alignment chart -----------------------------------------------------------------------


def k_braced(ga: mp.mpf, gb: mp.mpf) -> mp.mpf:
    """Route O: pi / x, x the root in (pi, 2 pi) of the braced chart equation (pole-free form)."""
    a, b = ga * gb / 4, (ga + gb) / 2

    def f(x: mp.mpf) -> mp.mpf:
        s, c = mp.sin(x), mp.cos(x)
        return -(a * x**3 * s + b * (x * s - x * x * c) + 2 * (1 - c) - x * s)
    return mp.pi / bisect(f, mp.pi, 2 * mp.pi)


def k_sway(ga: mp.mpf, gb: mp.mpf) -> mp.mpf:
    """Route O: pi / x, x the root in (0, pi) of the sway chart equation (pole-free form)."""
    def f(x: mp.mpf) -> mp.mpf:
        sc = mp.sin(x) / x if x > 0 else mp.mpf(1)
        return (ga * gb * x * x - 36) * sc - 6 * (ga + gb) * mp.cos(x)
    return mp.pi / bisect(f, mp.mpf(0), mp.pi)


def stability_functions(x: mp.mpf) -> tuple[mp.mpf, mp.mpf]:
    """Return s and s c of a member in compression, x = k L (stiffness 4 EI/L is s = 4 at 0)."""
    phi = 2 - 2 * mp.cos(x) - x * mp.sin(x)
    return x * (mp.sin(x) - x * mp.cos(x)) / phi, x * (x - mp.sin(x)) / phi


def k_braced_s(ga: mp.mpf, gb: mp.mpf) -> mp.mpf:
    """Route S: the column with end springs r = 2 / G: (s + ra)(s + rb) - (s c)^2 = 0."""
    ra, rb = 2 / ga, 2 / gb

    def f(x: mp.mpf) -> mp.mpf:
        s, sc = stability_functions(x)
        return -((s + ra) * (s + rb) - sc * sc)
    eps = mp.mpf(10) ** (-40)
    return mp.pi / bisect(f, mp.pi * (1 + eps), 2 * mp.pi * (1 - eps))


def k_sway_s(ga: mp.mpf, gb: mp.mpf) -> mp.mpf:
    """Route S: the sway column with end springs r = 6 / G, 3 by 3 determinant (shear balance)."""
    ra, rb = 6 / ga, 6 / gb

    def det(x: mp.mpf) -> mp.mpf:
        s, sc = stability_functions(x)
        t = s + sc
        m = mp.matrix([[s + ra, sc, -t], [sc, s + rb, -t], [t, t, x * x - 2 * t]])
        return mp.det(m)
    eps = mp.mpf(10) ** (-40)
    lo, hi = mp.mpf(10) ** (-12), mp.pi * (1 - eps)
    if det(lo) > 0:
        return mp.pi / bisect(lambda x: -det(x), lo, hi)
    return mp.pi / bisect(det, lo, hi)


# ---- torsional and flexural-torsional ------------------------------------------------------


def torsional(*params: mp.mpf) -> mp.mpf:
    """Route O: (G J + pi^2 E Cw / lz^2) / r0^2; params = (E, G, J, Cw, lz, r0)."""
    e, g, j, cw, lz, r0 = params
    return (g * j + mp.pi**2 * e * cw / lz**2) / r0**2


def torsional_s(*params: mp.mpf) -> mp.mpf:
    """Route S: P with sin(k lz) = 0, k^2 = (P r0^2 - G J) / (E Cw), by findroot in P.

    params = (E, G, J, Cw, lz, r0).
    """
    e, g, j, cw, lz, r0 = params
    if cw == 0:
        return g * j / r0**2

    def f(p: mp.mpf) -> mp.mpf:
        k = mp.sqrt((p * r0**2 - g * j) / (e * cw))
        return mp.sin(k * lz) / (k * lz)
    guess = (g * j + 9 * e * cw / lz**2) / r0**2
    return mp.findroot(f, guess)


def ft_symmetric(py: mp.mpf, pz: mp.mpf, h: mp.mpf) -> mp.mpf:
    """Route O: ((Py + Pz) - sqrt((Py + Pz)^2 - 4 h Py Pz)) / (2 h)."""
    return ((py + pz) - mp.sqrt((py + pz) ** 2 - 4 * h * py * pz)) / (2 * h)


def ft_symmetric_s(py: mp.mpf, pz: mp.mpf, h: mp.mpf) -> mp.mpf:
    """Route S: the smallest root of mpmath.polyroots of h P^2 - (Py + Pz) P + Py Pz."""
    roots = mp.polyroots([h, -(py + pz), py * pz], maxsteps=200, extraprec=200)
    return min(mp.re(r) for r in roots)


def ft_cubic(p: mp.mpf, args: tuple) -> mp.mpf:
    """Return the stated cubic of flexural-torsional buckling at p."""
    px, py, pz, x0, y0, r0 = args
    return (r0**2 * (p - px) * (p - py) * (p - pz) - p**2 * x0**2 * (p - py)
            - p**2 * y0**2 * (p - px))


def ft_general(*args: mp.mpf) -> mp.mpf:
    """Route O: the smallest root of the cubic in [0, min(Px, Py, Pz)] by bisection.

    args = (Px, Py, Pz, x0, y0, r0).
    """
    px, py, pz, _x0, _y0, _r0 = args
    hi = min(px, py, pz)
    if ft_cubic(hi, args) == 0:
        return hi
    return bisect(lambda p: ft_cubic(p, args), mp.mpf(0), hi)


def ft_general_s(*params: mp.mpf) -> mp.mpf:
    """Route S: the smallest positive eigenvalue P of the 3 by 3 coupled buckling matrix.

    params = (Px, Py, Pz, x0, y0, r0).
    """
    px, py, pz, x0, y0, r0 = params

    def det(p: mp.mpf) -> mp.mpf:
        m = mp.matrix([[p - py, 0, -p * y0], [0, p - px, p * x0],
                       [-p * y0, p * x0, r0**2 * (p - pz)]])
        return mp.det(m)
    hi = min(px, py, pz)
    if det(hi) == 0:
        return hi
    sign = 1 if det(hi) > 0 else -1
    return bisect(lambda p: sign * det(p), mp.mpf(0), hi)


# ---- lateral-torsional buckling ------------------------------------------------------------


def ltb(*params: mp.mpf) -> mp.mpf:
    """Route O: (pi / (k L)) sqrt(E Iy (G J + pi^2 E Cw / (kw L)^2)).

    params = (E, G, Iy, J, Cw, span, k, kw).
    """
    e, g, iy, j, cw, span, k, kw = params
    return mp.pi / (k * span) * mp.sqrt(e * iy * (g * j + mp.pi**2 * e * cw / (kw * span) ** 2))


def ltb_s(*params: mp.mpf) -> mp.mpf:
    """Route S; params = (E, G, Iy, J, Cw, span, k, kw).

    For k = kw: the root M of sin(beta(M) k L) = 0, beta^2 the negative root in s^2 of the
    twist equation E Cw s^4 - G J s^2 - M^2 / (E Iy) = 0. Else: sqrt(Py (G J + Pw)) with the
    lateral load Py and the warping term Pw by Rayleigh quotients.
    """
    e, g, iy, j, cw, span, k, kw = params
    if k == kw and cw > 0:
        ll = k * span

        def f(m: mp.mpf) -> mp.mpf:
            disc = mp.sqrt((g * j) ** 2 + 4 * e * cw * m**2 / (e * iy))
            beta = mp.sqrt((-g * j + disc) / (2 * e * cw))
            return mp.sin(beta * ll) / (beta * ll)
        return mp.findroot(f, ltb(e, g, iy, j, cw, span, k, kw) * mp.mpf("1.01"))
    py = euler_load_s(e, iy, k * span)
    pw = euler_load_s(e, cw, kw * span)
    return mp.sqrt(py * (g * j + pw))


def ltb_length(*params: mp.mpf) -> mp.mpf:
    """Route O: the root u of E Iy E Cw u^2 + E Iy G J u - m^2 = 0, L = pi / sqrt(u).

    params = (E, G, Iy, J, Cw, m).
    """
    e, g, iy, j, cw, m = params
    a, b, c = e * iy * e * cw, e * iy * g * j, -(m**2)
    u = -c / b if a == 0 else (-b + mp.sqrt(b * b - 4 * a * c)) / (2 * a)
    return mp.pi / mp.sqrt(u)


def ltb_length_s(*params: mp.mpf) -> mp.mpf:
    """Route S: findroot in log L of ltb(L) - m; params = (E, G, Iy, J, Cw, m)."""
    e, g, iy, j, cw, m = params
    one = mp.mpf(1)
    guess = mp.log(ltb_length(e, g, iy, j, cw, m))
    return mp.exp(mp.findroot(lambda t: ltb(e, g, iy, j, cw, mp.exp(t), one, one) / m - 1,
                              guess))


# ---- plates --------------------------------------------------------------------------------


def plate_k(alpha: mp.mpf) -> tuple[mp.mpf, int]:
    """Route O: min over m near alpha of (m / alpha + alpha / m)^2 (convex in m); first m."""
    best = None
    top = int(mp.floor(alpha))
    for m in range(max(1, top - 3), top + 3):
        k = (m / alpha + alpha / m) ** 2
        if best is None or k < best[0]:
            best = (k, m)
    return best


def plate_k_s(alpha: mp.mpf) -> tuple[mp.mpf, int]:
    """Route S: m from the crossing rule sqrt((m - 1) m) <= alpha < sqrt(m (m + 1)), counted up."""
    m = max(1, int(mp.floor(alpha)) - 2)
    while alpha >= mp.sqrt(m * (m + 1)):
        m += 1
    return (m / alpha + alpha / m) ** 2, m


def plate_biaxial(alpha: mp.mpf, phi: mp.mpf) -> tuple[mp.mpf, int]:
    """Route O: min over m of (mu + 1)^2 / (mu + phi), mu = (m / alpha)^2 (n = 1)."""
    best = None
    top = int(mp.floor(alpha * mp.sqrt(max(0, 1 - 2 * phi)))) + 3
    for m in range(1, top + 1):
        mu = (m / alpha) ** 2
        if mu + phi <= 0:
            continue
        k = (mu + 1) ** 2 / (mu + phi)
        if best is None or k < best[0]:
            best = (k, m)
    return best


def plate_biaxial_s(alpha: mp.mpf, phi: mp.mpf) -> tuple[mp.mpf, int, int]:
    """Route S: search over m and n (n = 1 to 4) of the buckling condition in a and b terms.

    sigma_x (m^2 / a^2 + phi n^2 / b^2) = (pi^2 D / t) (m^2 / a^2 + n^2 / b^2)^2 with b = 1.
    """
    a = alpha
    best = None
    top = int(mp.floor(a * mp.sqrt(max(1, 1 - 2 * phi)))) + 8
    for n in range(1, 5):
        for m in range(1, top * n + 1):
            den = m * m / (a * a) + phi * n * n
            if den <= 0:
                continue
            k = (m * m / (a * a) + n * n) ** 2 / den
            if best is None or k < best[0]:
                best = (k, m, n)
    return best


def plate_stress(k: mp.mpf, e: mp.mpf, nu: mp.mpf, t: mp.mpf, b: mp.mpf) -> mp.mpf:
    """Route O: k pi^2 E / (12 (1 - nu^2)) (t / b)^2."""
    return k * mp.pi**2 * e / (12 * (1 - nu**2)) * (t / b) ** 2


def plate_stress_s(k: mp.mpf, e: mp.mpf, nu: mp.mpf, t: mp.mpf, b: mp.mpf) -> mp.mpf:
    """Route S: k pi^2 D / (t b^2) with the plate stiffness D = E t^3 / (12 (1 - nu^2))."""
    d = e * t**3 / (12 * (1 - nu) * (1 + nu))
    return k * mp.pi**2 * d / (t * b * b)


# ---- beam-columns --------------------------------------------------------------------------


def amp_uniform(p: mp.mpf) -> mp.mpf:
    """Route O: 2 (sec u - 1) / u^2, u = (pi / 2) sqrt(p); 1 at p = 0."""
    if p == 0:
        return mp.mpf(1)
    u = mp.pi / 2 * mp.sqrt(p)
    return 2 * (mp.sec(u) - 1) / u**2


def amp_point(p: mp.mpf) -> mp.mpf:
    """Route O: tan u / u; 1 at p = 0."""
    if p == 0:
        return mp.mpf(1)
    u = mp.pi / 2 * mp.sqrt(p)
    return mp.tan(u) / u


def amp_end(p: mp.mpf, beta: mp.mpf) -> mp.mpf:
    """Route O: sqrt(beta^2 - 2 beta cos 2u + 1) / sin 2u when beta > cos 2u, else 1."""
    th = mp.pi * mp.sqrt(p)
    if beta > mp.cos(th):
        return mp.sqrt(beta**2 - 2 * beta * mp.cos(th) + 1) / mp.sin(th)
    return mp.mpf(1)


def _shoot(a: mp.matrix, z0: list, z1: list, length: mp.mpf, cond: int) -> mp.matrix:
    """Return the start state z0 + s z1 that makes component cond of the state at length 0."""
    ex = mp.expm(a * length)
    v0 = ex * mp.matrix(z0)
    v1 = ex * mp.matrix(z1)
    s = -v0[cond] / (v1[cond] - v0[cond])
    return mp.matrix(z0) * (1 - s) + mp.matrix(z1) * s


def amp_uniform_s(p: mp.mpf) -> mp.mpf:
    """Route S: y'' = -k^2 y - (x - x^2) / 2 on [0, 1] by expm shooting; M(1/2) / (1/8)."""
    k2 = mp.pi**2 * p
    # state (y, y', x^2, x, 1)
    a = mp.matrix([[0, 1, 0, 0, 0], [-k2, 0, mp.mpf(1) / 2, -mp.mpf(1) / 2, 0],
                   [0, 0, 0, 2, 0], [0, 0, 0, 0, 1], [0, 0, 0, 0, 0]])
    z = _shoot(a, [0, 0, 0, 0, 1], [0, 1, 0, 0, 1], mp.mpf(1), 0)
    y_mid = (mp.expm(a / 2) * z)[0]
    return (mp.mpf(1) / 8 + k2 * y_mid) * 8


def amp_point_s(p: mp.mpf) -> mp.mpf:
    """Route S: y'' = -k^2 y - x / 2 on [0, 1/2] with y'(1/2) = 0 by expm shooting."""
    k2 = mp.pi**2 * p
    a = mp.matrix([[0, 1, 0, 0], [-k2, 0, -mp.mpf(1) / 2, 0], [0, 0, 0, 1], [0, 0, 0, 0]])
    half = mp.mpf(1) / 2
    z = _shoot(a, [0, 0, 0, 1], [0, 1, 0, 1], half, 1)
    y_mid = (mp.expm(a * half) * z)[0]
    return (mp.mpf(1) / 4 + k2 * y_mid) * 4


def amp_end_s(p: mp.mpf, beta: mp.mpf) -> mp.mpf:
    """Route S: the largest |M(x)| / M_B of y'' = -k^2 y - M0(x), M0 = beta + (1 - beta) x.

    The state is carried over 100 steps by the matrix exponential of one step; where the slope
    M' = (1 - beta) + k^2 y' changes sign, mpmath.findroot gives the stationary point.
    """
    k2 = mp.pi**2 * p
    a = mp.matrix([[0, 1, 0, 0], [-k2, 0, -(1 - beta), -beta], [0, 0, 0, 1], [0, 0, 0, 0]])
    z = _shoot(a, [0, 0, 0, 1], [0, 1, 0, 1], mp.mpf(1), 0)
    n = 100
    step = mp.expm(a / n)
    states = [z]
    for _ in range(n):
        states.append(step * states[-1])

    def moment(v: mp.matrix) -> mp.mpf:
        return beta * v[3] + (1 - beta) * v[2] + k2 * v[0]

    def slope(v: mp.matrix) -> mp.mpf:
        return (1 - beta) * v[3] + k2 * v[1]
    best = max(abs(moment(states[0])), abs(moment(states[n])))
    for i in range(n):
        s0, s1 = slope(states[i]), slope(states[i + 1])
        if s0 > 0 >= s1 or s0 < 0 <= s1:
            base = states[i]
            h = mp.findroot(lambda d, b=base: slope(mp.expm(a * d) * b), mp.mpf(1) / (2 * n))
            best = max(best, abs(moment(mp.expm(a * h) * base)))
    return best
