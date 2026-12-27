# Methods of src/beamcolumn.rs

Written by hand from the code. A function with a Definition or Derivation line is complete; the others stay in the gap list until a source is read. The plain function names the method of its `_u`, `_propagate` and `_batch` forms.

## amplification_uniform_load

**What it calculates.** Mid-span moment amplification of a pinned beam-column under axial load (uniform lateral load).

**Equation.** 2 (sec u - 1) / u^2 = (sin(u/2)/(u/2))^2 / cos u, u = (pi/2) sqrt(p), p = P / P_e (pinned Euler load).

**Steps of the code.** u from p; h = u/2; s = sin h / h (1 at h = 0); result s*s / cos u.

**Range and errors.** `InvalidInput` for `p` finite, >= 0 and < 1 (`p`). `NotFinite` when the result does not fit the type.

**Derivation.** Set `k^2 = P/(E I)`, `P_e = pi^2 E I/L^2`,
`p = P/P_e`, and `u = kL/2 = (pi/2)sqrt(p)`.
Slice equilibrium and curvature give `M'' + k^2 M = -q`, `M = -E I v''`.
With x from the centre, symmetry gives `M = A cos(kx) - q/k^2`.
Zero support moment gives `A = q/(k^2 cos u)`, hence
`M_mid = (q/k^2)(sec u - 1)`. Its zero-compression reference is
`q L^2/8 = q u^2/(2k^2)`, so the ratio is `2(sec u - 1)/u^2`.
Using `1-cos u = 2 sin^2(u/2)` gives the code's stable expression
`(sin(u/2)/(u/2))^2 / cos u`. Sine over its argument and cosine tend to 1
at zero, justifying the zero case. The ratio is dimensionless;
`0 <= p < 1` excludes the first pinned eigenvalue.

**Source.** Derived from the stated model above. Unread works in the register are see-also only.

## amplification_point_load

**What it calculates.** Mid-span moment amplification of a pinned beam-column under axial load (mid-span point load).

**Equation.** tan u / u, u = (pi/2) sqrt(p).

**Steps of the code.** u from p; tan u / u for u > 0, else 1.

**Range and errors.** `InvalidInput` for `p` finite, >= 0 and < 1 (`p`). `NotFinite` when the result does not fit the type.

**Derivation.** On the left half measured from the support,
`M'' + k^2 M = 0`, `M(0) = 0`, so `M = C sin(kx)`.
Here `k^2 = P/(E I)` and `u = kL/2 = (pi/2)sqrt(p)`.
Reflection at the central force Q makes the derivative jump by -Q,
so `C k cos u = Q/2`. The middle moment is `Q tan u/(2k)`.
Dividing by its unloaded reference `Q L/4 = Q u/(2k)` gives `tan u/u`.
Since `tan u = u + u^3/3 + O(u^5)`, the zero-load return is 1.
The pinned subcritical range `0 <= p < 1` keeps cos u positive.

**Source.** Derived from the stated model above. Unread works in the register are see-also only.

## amplification_end_moments

**What it calculates.** Amplification of the largest moment of a pinned beam-column with end moments M_A = beta M_B.

**Equation.** sqrt((1-beta)^2 + 4 beta sin^2 u) / (2 sin u cos u) when beta > cos 2u, else 1; u = (pi/2) sqrt(p).

**Steps of the code.** Checks p, beta. u from p. If beta > cos(2u): sn = sin u; sqrt((1-beta)^2 + 4 beta sn^2) / (2 sn cos u); else 1.

**Range and errors.** `InvalidInput` `p` not in [0, 1), `beta` not in [-1, 1] or not finite. `NotFinite` when the result does not fit the type.

**Derivation.** Put `k^2 = P/(E I)`, `u = kL/2`. Measured from the
end with moment beta M, the solution of `M'' + k^2 M = 0` is
`M(x) = M[beta cos(kx) + b sin(kx)]`.
The other end has moment M, giving `b = (1-beta cos(2u))/sin(2u)`.
For `0 < u < pi/2` and `-1 <= beta <= 1`, b is nonnegative.
The derivative at L divided by kM is `(cos(2u)-beta)/sin(2u)`.
An interior positive maximum therefore occurs exactly when `beta > cos(2u)`;
otherwise the largest absolute moment is the end value M.
On the interior branch the amplitude ratio is `sqrt(beta^2+b^2)`.
Squaring and collecting terms gives numerator `1+beta^2-2 beta cos(2u)`.
The identities `cos(2u) = 1-2 sin^2 u`, `sin(2u) = 2 sin u cos u`
give `sqrt((1-beta)^2+4 beta sin^2 u)/(2 sin u cos u)`.
At p = 0 the moment is linear, and its endpoint maximum is 1;
the strict branch condition avoids the zero denominator there.

**Source.** Derived from the stated model above. Unread works in the register are see-also only.

## amplification_fixed_uniform_end

**What it calculates.** End moment of a fixed-ended beam-column under uniform load.

**Equation.** 3 (sin u - u cos u) / (u^2 sin u), u = (pi/2) sqrt(p); 1 at p = 0.

**Steps of the code.** p = 0 gives 1. u <= 1: an alternating series (up to 16 terms, stop when a term no longer changes the sum) times 3 divided by sin u / u. u > 1: the closed form.

**Range and errors.** `InvalidInput` `p` not finite, < 0 or >= 4. `NotFinite` when the result does not fit the type.

**Derivation.** The zero-rotation integration in
`amplification_fixed_uniform_mid` gives
`M(x) = (q/k^2)[u cos(kx)/sin u - 1]`.
Thus `M_end = (q/k^2)(u cot u-1)`.
Since `sin u-u cos u = u^3/3+O(u^5)`, the unloaded end moment is
`-q u^2/(3k^2) = -q L^2/12`. Keeping both signs when dividing gives
`3(sin u-u cos u)/(u^2 sin u)`.
The small-u numerator divided by u^3 has coefficients
`(-1)^n(2n+2)/(2n+3)!`, n starting at 0; the first is 1/3.
Its next-term ratio is `-u^2(n+1)/(n(2n+2)(2n+3))` for n >= 1,
matching the extra factor in the code recurrence.
The limit is 1 at p = 0; sin u stays positive for `0 < p < 4`.

**Source.** Derived from the stated model above. Unread works in the register are see-also only.

## amplification_fixed_uniform_mid

**What it calculates.** Mid-span moment of a fixed-ended beam-column under uniform load.

**Equation.** 6 (u - sin u) / (u^2 sin u), u = (pi/2) sqrt(p); 1 at p = 0.

**Steps of the code.** As the end moment, with factor 6 and the numerator u - sin u (series terms scaled by -z/((2n+2)(2n+3))).

**Range and errors.** `InvalidInput` `p` not finite, < 0 or >= 4. `NotFinite` when the result does not fit the type.

**Derivation.** With x from the centre, `k^2 = P/(E I)`, `u = kL/2`,
equilibrium and symmetry give `M = A cos(kx) - q/k^2`.
Since `v'' = -M/(E I)` and both centre and end rotations are zero,
`integral_0^(L/2) M dx = 0`. Thus `A sin u/k = q u/k^3`,
so `A = q u/(k^2 sin u)` and `M_mid = (q/k^2)(u/sin u-1)`.
Expansion `u/sin u = 1+u^2/6+O(u^4)` gives unloaded reference
`q u^2/(6k^2) = q L^2/24`. Dividing yields `6(u-sin u)/(u^2 sin u)`.
For small u the code expands `(u-sin u)/u^3` with first term 1/6
and consecutive term ratio `-u^2/((2n+2)(2n+3))`, n starting at 1,
from the sine series. Multiplying the sum by 6 and dividing by sin(u)/u
recovers the ratio. At zero it is 1; `0 <= p < 4` is the fixed subcritical range.

**Source.** Derived from the stated model above. Unread works in the register are see-also only.

## amplification_fixed_point_load

**What it calculates.** End moment of a fixed-ended beam-column under a mid-span point load.

**Equation.** tan h / h, h = (pi/4) sqrt(p); 1 at p = 0.

**Steps of the code.** Checks p in [0, 4). h = u/2 with u = (pi/2) sqrt(p). tan h / h for h > 0, else 1.

**Range and errors.** `InvalidInput` `p` not finite, < 0 or >= 4. `NotFinite` when the result does not fit the type.

**Derivation.** Set `k^2 = P/(E I)`, `u = kL/2`, `h = u/2`.
On the left half, measured from the fixed end, `M''+k^2 M = 0`.
Writing `M = A cos(kx)+B sin(kx)`, zero rotation at both ends of
this half means `A sin u+B(1-cos u) = 0`, or `A = -B tan(u/2)`.
Hence `M = C sin(k(x-L/4))`, with zero moment at L/4.
The central force jump gives `C k cos h = Q/2`.
The equal end and centre magnitudes are `Q tan h/(2k)`.
Their unloaded magnitude is `Q L/8 = Q h/(2k)`, so the ratio is
`tan h/h`, with limit 1 at zero. The code uses h = (pi/4)sqrt(p);
`0 <= p < 4` keeps h below pi/2.

**Source.** Derived from the stated model above. Unread works in the register are see-also only.

## deflection_amplification_uniform_load

**What it calculates.** Mid-span deflection amplification of a pinned beam-column (uniform load).

**Equation.** The ratio of the deflection with axial load to the one without. Pinned, uniform load: 24 (sec u - 1 - u^2/2) / (5 u^4); pinned, point load: 3 (tan u - u) / u^3, with u = (pi/2) sqrt(p). Fixed cases use u = (pi/4) sqrt(p) and the point-load form.

**Steps of the code.** u from p. u <= 1: a power series in z = u^2 (up to 16 terms, stop when the sum does not change) divided by cos u. u > 1: the closed form above. The fixed point-load function calls the fixed uniform-load function.

**Range and errors.** `InvalidInput` `p` not in [0, 1). `NotFinite` when the result does not fit the type.

**Derivation.** For pinned ends, central section equilibrium is
`M_mid = q L^2/8 + P v_mid`. The solution of `M''+k^2 M = -q`
with zero support moments is `M_mid = (q/k^2)(sec u-1)`,
where `P = E I k^2`, `u = kL/2`. Subtract the first-order moment:
`v_mid = q/(E I k^4)(sec u-1-u^2/2)`.
Inverting the cosine series gives `sec u = 1+u^2/2+5u^4/24+O(u^6)`.
Thus the unloaded reference is `5q L^4/(384 E I) = 5q u^4/(24 E I k^4)`,
and division yields `24(sec u-1-u^2/2)/(5u^4)`.
For small u, expand its product with cos u:
`24[1-(1+u^2/2)cos u]/(5u^4)` has coefficient at u^(2n)
`(24/5)(-1)^n[(2n+4)(2n+3)/2-1]/(2n+4)!`.
The constant term is 1. For n >= 1, put m = 2n+2, b = (m+2)(m+1);
the consecutive ratio is `-u^2(b-2)/((m(m-1)-2)b)`, as in the code.
Dividing the sum by cos u avoids cancellation. The limit is 1 at zero;
the pinned range is `0 <= p < 1`.

**Source.** Derived from the stated model above. Unread works in the register are see-also only.

## deflection_amplification_point_load

**What it calculates.** Mid-span deflection amplification of a pinned beam-column (point load).

**Equation.** The ratio of the deflection with axial load to the one without. Pinned, uniform load: 24 (sec u - 1 - u^2/2) / (5 u^4); pinned, point load: 3 (tan u - u) / u^3, with u = (pi/2) sqrt(p). Fixed cases use u = (pi/4) sqrt(p) and the point-load form.

**Steps of the code.** u from p. u <= 1: a power series in z = u^2 (up to 16 terms, stop when the sum does not change) divided by cos u. u > 1: the closed form above. The fixed point-load function calls the fixed uniform-load function.

**Range and errors.** `InvalidInput` `p` not in [0, 1). `NotFinite` when the result does not fit the type.

**Derivation.** Pinned central section equilibrium gives
`M_mid = Q L/4+P v_mid`. The homogeneous half-span moment solution
and derivative jump give `M_mid = Q tan u/(2k)`,
where `P = E I k^2`, `u = kL/2`.
Thus `v_mid = Q/(2 E I k^3)(tan u-u)`.
Expansion `tan u-u = u^3/3+O(u^5)` gives unloaded reference
`Q L^3/(48 E I) = Q u^3/(6 E I k^3)`.
Division yields `3(tan u-u)/u^3`, with zero limit 1.
Its product with cos u is `3(sin u-u cos u)/u^3`, whose coefficient
at u^(2n) is `3(-1)^n(2n+2)/(2n+3)!`.
The consecutive ratio `-u^2(n+1)/(n(2n+2)(2n+3))` is the code's
nonuniform recurrence. Dividing the sum by cos u recovers the ratio.
The pinned subcritical range is `0 <= p < 1`.

**Source.** Derived from the stated model above. Unread works in the register are see-also only.

## deflection_amplification_fixed_uniform_load

**What it calculates.** Mid-span deflection amplification of a fixed-ended beam-column (fixed uniform load).

**Equation.** The ratio of the deflection with axial load to the one without. Pinned, uniform load: 24 (sec u - 1 - u^2/2) / (5 u^4); pinned, point load: 3 (tan u - u) / u^3, with u = (pi/2) sqrt(p). Fixed cases use u = (pi/4) sqrt(p) and the point-load form.

**Steps of the code.** u from p. u <= 1: a power series in z = u^2 (up to 16 terms, stop when the sum does not change) divided by cos u. u > 1: the closed form above. The fixed point-load function calls the fixed uniform-load function.

**Range and errors.** `InvalidInput` `p` not in [0, 4). `NotFinite` when the result does not fit the type.

**Derivation.** Fixed-end half-span equilibrium gives
`P v_mid = M_mid-M_end-q L^2/8`. From the zero-rotation moments,
`M_mid-M_end = (q/k^2)u(1-cos u)/sin u`.
Use `(1-cos u)/sin u = tan(u/2)`, `P = E I k^2`:
`v_mid = q/(E I k^4)[u tan(u/2)-u^2/2]`.
For `h = u/2` the bracket is `2h(tan h-h)` with leading term
`2h^4/3 = u^4/24`. Therefore the unloaded reference is
`q L^4/(384 E I) = q u^4/(24 E I k^4)`.
Division gives `3(tan h-h)/h^3`, evaluated by the point-load series
proved in `deflection_amplification_point_load`, with h as its argument.
The code uses `h = (pi/4)sqrt(p)`, with limit 1 at zero and range `0 <= p < 4`.

**Source.** Derived from the stated model above. Unread works in the register are see-also only.

## deflection_amplification_fixed_point_load

**What it calculates.** Mid-span deflection amplification of a fixed-ended beam-column (fixed point load).

**Equation.** The ratio of the deflection with axial load to the one without. Pinned, uniform load: 24 (sec u - 1 - u^2/2) / (5 u^4); pinned, point load: 3 (tan u - u) / u^3, with u = (pi/2) sqrt(p). Fixed cases use u = (pi/4) sqrt(p) and the point-load form.

**Steps of the code.** u from p. u <= 1: a power series in z = u^2 (up to 16 terms, stop when the sum does not change) divided by cos u. u > 1: the closed form above. The fixed point-load function calls the fixed uniform-load function.

**Range and errors.** `InvalidInput` `p` not in [0, 4). `NotFinite` when the result does not fit the type.

**Derivation.** The fixed-point-load moment proof gives, on the left half,
`M(x) = C sin(k(x-L/4))`, `C = Q/(2k cos h)`, `h = kL/4`.
Integrate `v'' = -M/(E I)` with `v'(0) = 0`:
`v'(x) = C/(E I k)[cos(k(x-L/4))-cos h]`.
Integrating from 0 to L/2 gives
`v_mid = C/(E I k^2)[2 sin h-2h cos h]`
`= Q/(E I k^3)(tan h-h)`.
Its unloaded limit is `Q h^3/(3 E I k^3) = Q L^3/(192 E I)`.
Dividing gives `3(tan h-h)/h^3`, exactly the fixed uniform-load ratio.
This proves the code delegation, including zero limit 1 and range `0 <= p < 4`.

**Source.** Derived from the stated model above. Unread works in the register are see-also only.
