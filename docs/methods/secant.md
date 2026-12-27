# Methods of src/secant.rs

Written by hand from the code. A function with a Definition or Derivation line is complete; the others stay in the gap list until a source is read. The plain function names the method of its `_u`, `_propagate` and `_batch` forms.

## secant_max_stress

**What it calculates.** The maximum stress of a pinned column with load eccentricity.

**Equation.** sigma_max = sigma (1 + e_c sec(u)), u = (lambda/2) sqrt(sigma/E); e_c is the eccentricity ratio.

**Steps of the code.** Checks inputs; u; fails when u >= pi/2; result sigma (1 + ecc / cos u).

**Range and errors.** `InvalidInput` for `sigma` at or above the Euler stress, and for any other bad input. `NotFinite` when the result does not fit the type.

**Derivation.** Take pinned ends with eccentricity e_load, area A,
extreme-fibre distance c and `I = A r^2`. End moments are `P e_load`.
With `k^2 = P/(E I)`, `u = kL/2`, the symmetric solution of
`M''+k^2 M = 0` is `M(x) = P e_load cos(kx)/cos u`, x from the centre.
Thus `M_max = P e_load sec u`. Combining direct and bending stresses,
`sigma_max = P/A+M_max c/I = sigma[1+ecc sec u]`,
where `sigma = P/A`, `ecc = e_load c/r^2`, `slenderness = L/r`, `e = E`.
Substitution gives `u = (slenderness/2)sqrt(sigma/e)`.
The ratios ecc and slenderness are dimensionless; sigma and e share stress units.
The forward function permits sigma = 0 and ecc = 0, requires positive e and
slenderness, and excludes the Euler pole `u >= pi/2`.

**Source.** Derived from the stated model above. Unread works in the register are see-also only.

## secant_yield_stress

**What it calculates.** The mean stress at which the secant maximum stress reaches yield.

**Equation.** g(s) = (s - sigma_y) cos((lambda/2) sqrt(s/E)) + s e_c = 0.

**Steps of the code.** hi = min(sigma_y, Euler stress). If g(hi) <= 0 return hi. Else bisection on [0, hi]. Root search: bisection (`solve::bisect`): halve the bracket until no float lies between the ends (at most 2200 halvings); `NotConverged` when the ends show no sign change or `f` gives NaN.

**Range and errors.** `InvalidInput` for any input not > 0. `NotFinite` when the result does not fit the type.

**Derivation.** Set the maximum stress in `secant_max_stress` equal to
`yield_stress = sy`: `s(1+ecc/cos u) = sy`,
`u = (slenderness/2)sqrt(s/e)`. For u below pi/2, cos u is positive;
multiplication yields `g(s) = (s-sy)cos u+s ecc = 0`, the code residual.
For positive ecc the original maximum stress increases strictly from 0 to
infinity as s approaches Euler, since s and sec u both increase.
The unique first-yield root lies below `hi = min(sy, pi^2 e/slenderness^2)`.
At zero g = -sy, and at hi g is nonnegative in exact arithmetic.
Bisection therefore brackets the first root without a pole.
A nonpositive rounded endpoint residual returns hi directly.
The inverse requires positive sy, e, slenderness and ecc; unlike the forward
function it excludes zero ecc, whose yield-or-Euler bound is the closed minimum.

**Source.** Derived from the stated model above. Unread works in the register are see-also only.

## secant_max_stress_unequal

**What it calculates.** The maximum stress with unequal end eccentricities ecc_a, ecc_b.

**Equation.** sigma (1 + ecc_b A), A = hypot((1+beta) sin u, (1-beta) cos u) / (2 sin u cos u) when beta = ecc_a/ecc_b > cos 2u, else 1.

**Steps of the code.** Equal ends call `secant_max_stress`. Else u, check u < pi/2, A as above.

**Range and errors.** `InvalidInput` for `ecc_b` < 0, |ecc_a| > ecc_b, or `sigma` at or above the Euler stress. `NotFinite` when the result does not fit the type.

**Derivation.** For `ecc_b >= |ecc_a|`, put `beta = ecc_a/ecc_b`
when ecc_b > 0, `u = (slenderness/2)sqrt(sigma/e)`.
The moment equation is the end-moment problem derived in
`amplification_end_moments`. Its largest absolute moment is `P e_b A`,
where A = 1 on the endpoint branch, and otherwise
`A = sqrt((1-beta)^2+4 beta sin^2 u)/(2 sin u cos u)`.
Expanding `((1+beta)sin u)^2+((1-beta)cos u)^2` gives
`(1-beta)^2+4 beta sin^2 u`. Its square root is therefore the code's hypot,
which avoids cancellation. Adding direct and bending stress gives
`sigma(1+ecc_b A)`. The interior branch is active when `beta > cos(2u)`;
at the boundary A = 1. Equal ends reduce to sec u and delegate to the
ordinary secant function. This also covers both ends zero without division
by ecc_b. Zero sigma uses the endpoint branch and returns zero.
Stress units agree; the Euler pole is excluded.

**Source.** Derived from the stated model above. Unread works in the register are see-also only.

## secant_yield_stress_unequal

**What it calculates.** The mean stress at which the unequal-eccentricity maximum stress reaches yield.

**Equation.** g(s) = (s - sigma_y) 2 sin u cos u + s ecc_b hypot((1+beta) sin u, (1-beta) cos u) = 0 on the branch beta > cos 2u, else (s - sigma_y) + s ecc_b = 0.

**Steps of the code.** Equal ends call `secant_yield_stress`. ecc_b = 0 or ecc_a = -ecc_b: min(hi, sigma_y/(1+ecc_b)). Else bisection on [0, hi] as in `secant_yield_stress`. Root search: bisection (`solve::bisect`): halve the bracket until no float lies between the ends (at most 2200 halvings); `NotConverged` when the ends show no sign change or `f` gives NaN.

**Range and errors.** `InvalidInput` for the first bad input. `NotFinite` when the result does not fit the type. `NotConverged`.

**Derivation.** Set `s(1+ecc_b A) = sy` with A from the unequal-end
forward derivation. In the interior branch define
`H = hypot((1+beta)sin u, (1-beta)cos u)`.
Multiplying by positive `2 sin u cos u` gives
`(s-sy)2 sin u cos u+s ecc_b H = 0`.
In the endpoint branch A = 1, giving `(s-sy)+s ecc_b = 0`.
The residuals agree at the branch boundary. At s = 0 the endpoint branch
gives -sy, avoiding a spurious zero from the interior multiplier.
For monotonicity put t = cos(2u). Then
`A^2 = (1+beta^2-2 beta t)/(1-t^2)` has derivative
`-2(beta-t)(1-beta t)/(1-t^2)^2 <= 0` on the interior branch beta > t.
As s increases, t decreases; A and the maximum stress therefore increase.
The first root is unique below `hi = min(sy, pi^2 e/slenderness^2)`.
If the endpoint residual remains nonpositive, hi is the yield-or-Euler bound.
Equal positive ends delegate to the ordinary inverse. Zero ends or opposite
ends beta = -1 never need an interior maximum, so their closed bound is
`min(hi, sy/(1+ecc_b))`, including Euler reached before yield.
Finite end ratios must satisfy `|ecc_a| <= ecc_b`.

**Source.** Derived from the stated model above. Unread works in the register are see-also only.
