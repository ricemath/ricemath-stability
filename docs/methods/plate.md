# Methods of src/plate.rs

Written by hand from the code. A function with a Definition or Derivation line is complete; the others stay in the gap list until a source is read. The plain function names the method of its `_u`, `_propagate` and `_batch` forms.

## plate_k_compression

**What it calculates.** The buckling coefficient k and the half-wave number m of a simply supported plate under uniform compression, alpha = a/b.

**Equation.** k = (m/alpha + alpha/m)^2; the smaller of the values at m0 = max(floor(alpha), 1) and m0 + 1.

**Steps of the code.** Computes both values and returns [k, m] of the smaller.

**Range and errors.** `InvalidInput` `alpha` not > 0. `NotFinite` when the result does not fit the type.

**Derivation.** Model: a thin plate a by b, simply supported on all four edges, uniform compression N per unit width in x, flexural rigidity D. The plate equation is D (w_xxxx + 2 w_xxyy + w_yyyy) + N w_xx = 0 (this is the case phi = 0 of the equation in `plate_k_biaxial`). The mode w = sin(m pi x/a) sin(n pi y/b) with n = 1 half wave across the plate satisfies the four edges. Then w_xx = -(m pi/a)^2 w and the other derivatives follow, so D pi^4 ((m/a)^2 + 1/b^2)^2 = N pi^2 (m/a)^2. Hence N = D pi^2 ((m/a)^2 + 1/b^2)^2/(m/a)^2 = k pi^2 D/b^2 with k = (m b/a + a/(m b))^2 = (m/alpha + alpha/m)^2 (put alpha = a/b).
For a given n > 1 half waves across the plate the load is larger, so the code uses n = 1 only. The lowest load is the lowest k over the whole numbers m >= 1. As a function of a real m, m/alpha + alpha/m has its minimum at m = alpha and rises on both sides, so the lowest whole m is next to alpha. The values for m and m + 1 are equal when (m^2 + alpha^2)/m = ((m + 1)^2 + alpha^2)/(m + 1), which gives alpha^2 = m (m + 1), that is, alpha = sqrt(m (m + 1)), between m and m + 1. So for alpha >= 1 the lowest m is floor(alpha) or floor(alpha) + 1, and for alpha < 1 it is m = 1 (m0 = max(floor(alpha), 1)). The code evaluates both and returns the smaller k with its m.

**Source.** Derived from the stated model above. Unread works in the register are see-also only.

## plate_k_biaxial

**What it calculates.** The buckling coefficient of a simply supported plate under compression with a second load ratio phi.

**Equation.** k = (mu + 1)^2 / (mu + phi), mu = (m/alpha)^2; infinite when mu + phi <= 0.

**Steps of the code.** x = alpha sqrt(max(1 - 2 phi, 0)); m0 = max(floor(x), 1); the smaller of m0 and m0 + 1.

**Range and errors.** `InvalidInput` `alpha` not > 0; `phi` not finite or > 2. `NotFinite` when the result does not fit the type.

**Derivation.** Model: the plate of `plate_k_compression` with the load N in x and the load N phi in y (phi > 0 compression, phi < 0 tension). The plate equation is D (w_xxxx + 2 w_xxyy + w_yyyy) + N w_xx + N phi w_yy = 0. Put w = sin(m pi x/a) sin(pi y/b): D pi^4 ((m/a)^2 + 1/b^2)^2 = N pi^2 ((m/a)^2 + phi/b^2). With N = k pi^2 D/b^2 and mu = (m b/a)^2 = (m/alpha)^2, multiply by b^4/(pi^4 D): (mu + 1)^2 = k (mu + phi). So k = (mu + 1)^2/(mu + phi) when mu + phi > 0. When mu + phi <= 0 no positive N gives this mode; the code returns infinity.
For phi = 0 this is (mu + 1)^2/mu = (m/alpha + alpha/m)^2, the case of `plate_k_compression`.
Choice of m: dk/dmu = (mu + 1)(2 (mu + phi) - (mu + 1))/(mu + phi)^2 = (mu + 1)(mu - (1 - 2 phi))/(mu + phi)^2. It is negative for mu < 1 - 2 phi and positive above it, so k has one minimum, at mu = 1 - 2 phi, that is m = alpha sqrt(1 - 2 phi) = x. If 1 - 2 phi <= 0, k grows with mu on mu > 0, so the lowest m is 1 (x = 0, m0 = 1). Otherwise, as mu grows with m, k as a function of whole m falls and then rises, so the lowest is at floor(x) or floor(x) + 1; the code compares m0 = max(floor(x), 1) and m0 + 1.

**Source.** Derived from the stated model above. Unread works in the register are see-also only.

## plate_critical_stress

**What it calculates.** The elastic critical stress of a plate from its k.

**Equation.** sigma = k pi^2 E / (12 (1 - nu^2)) (t/b)^2.

**Steps of the code.** Checks inputs; r = t/b; the formula above.

**Range and errors.** `InvalidInput` `nu` not in (-1, 1/2]; others not > 0. `NotFinite` when the result does not fit the type.

**Derivation.** The critical load per unit width is N = k pi^2 D/b^2, as derived in `plate_k_biaxial`. The plate has thickness t and uniform stress, so the stress is sigma = N/t. The flexural rigidity of a plate is D = E t^3/(12 (1 - nu^2)). Then sigma = k pi^2 E t^3/(12 (1 - nu^2) b^2 t) = k pi^2 E/(12 (1 - nu^2)) (t/b)^2. This is the expression of the code, with r = t/b.

**Source.** Derived from the stated model above. Unread works in the register are see-also only.

## plate_k_compression_clamped

**What it calculates.** The k of a plate with clamped edges under compression, with m.

**Equation.** For each m: q = (pi/2) m / alpha; z is the root in [pi/2, pi] of -(z/r sin z + tanh r cos z) with r = hypot(z, sqrt 2 q); k = ((2/pi)(z^2/q + q))^2.

**Steps of the code.** Search window of m from alpha/0.7 to alpha/0.6; binary narrowing on k(m) <= k(m+1) until at most 256 values remain; then the smallest k by scan. Each k uses a bisection. Root search: bisection (`solve::bisect`): halve the bracket until no float lies between the ends (at most 2200 halvings); `NotConverged` when the ends show no sign change or `f` gives NaN.

**Range and errors.** `InvalidInput` `alpha` not > 0. `NotConverged` when the window is too large. `NotFinite` when the result does not fit the type.

**Derivation.** Model: the plate of `plate_k_compression`, with the loaded edges x = 0, a simply supported and the long edges y = +-b/2 clamped. Take w = Y(y) sin(m pi x/a). The plate equation with s^2 = N/D gives Y'''' - 2 q0^2 Y'' + (q0^4 - q0^2 s^2) Y = 0, q0 = m pi/a. Use the half width b/2 as the unit of length, y in [-1, 1]; then q = q0 b/2 = (pi/2) m/alpha and s is replaced by s b/2 = (pi/2) sqrt k (from N = k pi^2 D/b^2).
Try Y = exp(lambda y): (lambda^2 - q^2)^2 = q^2 s^2, so lambda^2 = q^2 + q s = r^2 (the roots +-r) or lambda^2 = q^2 - q s = -z^2 (the roots +-i z), with r^2 = q s + q^2, z^2 = q s - q^2 and r^2 = z^2 + 2 q^2. The buckling mode is even in y: Y = A cosh(r y) + B cos(z y). Clamped edges: Y(1) = 0 and Y'(1) = 0, so A cosh r + B cos z = 0 and A r sinh r - B z sin z = 0. A non-zero (A, B) needs the determinant -z sin z cosh r - r sinh r cos z = 0; divide by -cosh r: r tanh r cos z + z sin z = 0. The code divides it by r and changes the sign: -(z/r sin z + tanh r cos z) = 0, with r = hypot(z, sqrt 2 q) = sqrt(z^2 + 2 q^2).
The first root is in [pi/2, pi]: for z in (0, pi/2] both terms of r tanh r cos z + z sin z are positive (no root), at z = pi/2 it equals pi/2 > 0, and at z = pi it equals -r tanh r < 0. From z^2 = q s - q^2 we get s = (z^2 + q^2)/q and sqrt k = (2/pi) s = (2/pi)(z^2/q + q), so k = ((2/pi)(z^2/q + q))^2. The code then minimises k over the whole numbers m.

**Source.** Derived from the stated model above. Unread works in the register are see-also only.

## plate_k_compression_free_edge

**What it calculates.** The k of a plate with one free long edge under compression.

**Equation.** The lowest root k of F(k) = b u^2 tanh a cos b - a v^2 sin b, with q = pi/alpha, s = pi sqrt k, a = sqrt(sq + q^2), b = sqrt(sq - q^2), u = a^2 - nu q^2, v = b^2 + nu q^2.

**Steps of the code.** k is scanned on a geometric grid of 64 steps between 1/alpha^2 and (alpha + 1/alpha)^2; the first sign change is refined by bisection. F is evaluated in f64.

**Range and errors.** `InvalidInput` `alpha` not > 0, `nu` not in [0, 1/2], or no root inside the interval. `NotFinite` when the result does not fit the type.

**Derivation.** Model: the plate of `plate_k_compression`, with the loaded edges simply supported, one long edge simply supported (y = 0) and the other long edge free (y = b). Take w = Y(y) sin(m pi x/a), the width b as the unit of length (y in [0, 1]), q = m pi/alpha (m = 1 in the code, so q = pi/alpha) and s = pi sqrt k. The equation Y'''' - 2 q^2 Y'' + (q^4 - q^2 s^2) Y = 0 has the roots +-a and +-i b with a^2 = q s + q^2 and b^2 = q s - q^2, so a^2 = b^2 + 2 q^2. The simple support at y = 0 needs Y = Y'' = 0, which keeps the odd part: Y = A sinh(a y) + B sin(b y).
The free edge y = 1 has zero moment and zero effective shear: Y'' - nu q^2 Y = 0 and Y''' - (2 - nu) q^2 Y' = 0. Use u = a^2 - nu q^2 and v = b^2 + nu q^2. The first condition is A (a^2 - nu q^2) sinh a - B (b^2 + nu q^2) sin b = 0, that is A u sinh a = B v sin b. In the second, a^3 - (2 - nu) q^2 a = a (a^2 - 2 q^2 + nu q^2) = a v and b^3 + (2 - nu) q^2 b = b (b^2 + 2 q^2 - nu q^2) = b (a^2 - nu q^2) = b u, so A a v cosh a = B b u cos b.
The determinant of the two equations is -b u^2 sinh a cos b + a v^2 sin b cosh a = 0. Divide by -cosh a: b u^2 tanh a cos b - a v^2 sin b = 0. This is F(k) = 0 of the code. The code finds the first sign change of F on a grid of k, which is the lowest k, and refines it by bisection.

**Source.** Derived from the stated model above. Unread works in the register are see-also only.
