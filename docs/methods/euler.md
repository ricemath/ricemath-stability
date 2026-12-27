# Methods of src/euler.rs

Written by hand from the code. A function with a Definition or Derivation line is complete; the others stay in the gap list until a source is read. The plain function names the method of its `_u`, `_propagate` and `_batch` forms.

## euler_load

**What it calculates.** The Euler critical load of an ideal pinned elastic column.

**Equation.** P = pi^2 E I / L_eff^2 (E in stress units, I in length^4, L_eff in length).

**Steps of the code.** Checks e, i, l_eff. q = pi / l_eff; result q*q*e*i.

**Range and errors.** `InvalidInput` `e`, `i`, `l_eff` not finite and > 0. `NotFinite` when the result does not fit the type.

**Derivation.** Start: E I y'' + P y = 0 on 0 <= x <= L, y(0) = y(L) = 0 (small deflection of a straight, pinned, elastic column). With k^2 = P/(E I) the solution is y = A sin(kx) + B cos(kx). y(0) = 0 gives B = 0; y(L) = 0 gives A sin(kL) = 0. A nonzero deflection needs sin(kL) = 0, so kL = n pi. The smallest load is n = 1: P/(E I) = pi^2/L^2, so P = pi^2 E I / L^2. With the effective length L_eff in place of L this is the formula of the code.

**Source.** Derived below from the beam equation. The works in the register are see-also only.

## stepped_column_factor

**What it calculates.** The smallest load factor of a two-segment fixed-free column.

**Equation.** n1 cos(k1 l1) cos(k2 l2) - n2 r sin(k1 l1) sin(k2 l2) = 0 with k_j = sqrt(lambda n_j / (E I_j)), r = sqrt(n1 I2 / (n2 I1)).

**Steps of the code.** Checks 7 inputs. hi = min of (pi/2/l1)^2 E I1 / n1 and (pi/2/l2)^2 E I2 / n2. Bisection of n2 r sin a sin b - n1 cos a cos b on [0, hi] with a = k1 l1, b = k2 l2. Root search: bisection (`solve::bisect`): halve the bracket until no float lies between the ends (at most 2200 halvings); `NotConverged` when the ends show no sign change or `f` gives NaN.

**Range and errors.** `InvalidInput` for the first input not finite and > 0. `NotFinite` when the result does not fit the type. `NotConverged` from the root search.

**Derivation.** Physical forces are `lambda n1` in the base segment and
`lambda n2` in the tip segment. Measure x from the tip toward the step.
Relative tip displacement y gives `M = lambda n2 y`; combining with
`M = -E I2 y''` yields `y''+k2^2 y = 0`,
`k_j = sqrt(lambda n_j/(E I_j))`. Zero tip moment gives `y = A sin(k2 x)`.
At the step the slope is `d = A k2 cos(k2 l2)` and the moment is
`lambda n2 A sin(k2 l2)`. In segment 1 define `M = lambda n1 z`.
Moment continuity gives `zs = (n2/n1)A sin(k2 l2)`; slope continuity gives
`z'(0) = d`. Measured from the step toward the base,
`z = zs cos(k1 s)+(d/k1)sin(k1 s)` solves the base segment equation.
Zero base rotation requires `-k1 zs sin(k1 l1)+d cos(k1 l1) = 0`.
Cancel A, substitute zs and d, and multiply by n1/k2 to obtain
`n1 cos(k1 l1)cos(k2 l2)-n2 r sin(k1 l1)sin(k2 l2) = 0`,
`r = k1/k2 = sqrt(n1 I2/(n2 I1))`. The code residual is its negative.
At lambda = 0 that residual is -n1. Up to the first quarter-wave of either
segment, the equivalent `tan(k1 l1)tan(k2 l2) = n1/(n2 r)` increases
strictly from zero to infinity. Thus the first positive root is unique below
`min((pi/(2l1))^2 E I1/n1, (pi/(2l2))^2 E I2/n2)`.
For equal n and I, the equation becomes `cos(k(l1+l2)) = 0`, giving
`lambda = pi^2 E I1/[4 n1(l1+l2)^2]`, the uniform cantilever limit.
All seven inputs must be positive finite values.

**Source.** Derived from the stated model above. Unread works in the register are see-also only.

## euler_load_foundation

**What it calculates.** The smallest buckling load of a pinned column on an elastic foundation, with the half-wave number m.

**Equation.** P_m = (pi^2 E I / L^2) m^2 + k_f L^2 / (m^2 pi^2); the result is the smaller of P_m at the two whole numbers around m* = (L/pi) (k_f / (E I))^(1/4), with m >= 1.

**Steps of the code.** k_f = 0 returns [pi^2 E I / L^2, 1]. Else m0 = max(floor(m*), 1), m1 = m0 + 1; compares P at m0 and m1; returns [P, m].

**Range and errors.** `InvalidInput` `e`, `i`, `l` not > 0, `k_f` not >= 0. `NotFinite` when the result does not fit the type.

**Derivation.** Start with `E I v''''+P v''+k_f v = 0`,
with pinned conditions `v = v'' = 0` at x = 0 and L.
Sine modes `v = a sin(m pi x/L)` satisfy both ends for positive integer m.
Writing `q_m = m pi/L`, their derivatives are `v'' = -q_m^2 v`
and `v'''' = q_m^4 v`. Substitution gives
`E I q_m^4-P q_m^2+k_f = 0`, hence
`P_m = E I (m pi/L)^2+k_f (L/(m pi))^2`.
Foundation k_f has units force/length^2, so both terms have force units.
Let `t = m^2`, `a = pi^2 E I/L^2`, `b = k_f L^2/pi^2`.
Then `P(t) = a t+b/t`, `P'(t) = a-b/t^2`, `P''(t) = 2b/t^3 >= 0`.
For k_f > 0 the minimum satisfies `m*^4 = b/a = k_f L^4/(pi^4 E I)`.
The function decreases before m* and increases after it. Only
`m0 = max(1, floor(m*))` and m0+1 can minimize over positive integers.
The code chooses m0 on a tie. At k_f = 0 it returns the first Euler mode.
The other inputs must be positive and finite.

**Source.** Derived from the stated model above. Unread works in the register are see-also only.

## euler_stress

**What it calculates.** The Euler critical stress for a slenderness ratio.

**Equation.** sigma = pi^2 E / lambda^2, lambda = L_eff / r, r the radius of gyration.

**Steps of the code.** Checks e, slenderness. q = pi / slenderness; result q*q*e.

**Range and errors.** `InvalidInput` `e`, `slenderness` not finite and > 0. `NotFinite` when the result does not fit the type.

**Derivation.** Start: P = pi^2 E I / L^2 (see `euler_load`), sigma = P / A, I = A r^2, lambda = L / r. Then sigma = pi^2 E A r^2 / (L^2 A) = pi^2 E r^2 / L^2 = pi^2 E / lambda^2.

**Source.** Derived below from the Euler load. The works in the register are see-also only.

## euler_slenderness

**What it calculates.** The slenderness ratio at which the Euler stress equals a given stress.

**Equation.** lambda = pi sqrt(E / sigma).

**Steps of the code.** Checks e, stress. Result pi * (sqrt e / sqrt stress).

**Range and errors.** `InvalidInput` `e`, `stress` not finite and > 0. `NotFinite` when the result does not fit the type.

**Derivation.** Start: sigma = pi^2 E / lambda^2. Then lambda^2 = pi^2 E / sigma, and lambda = pi sqrt(E / sigma) for lambda > 0. The code takes the two square roots first so that E / sigma does not overflow.

**Source.** Derived below from `euler_stress`. The works in the register are see-also only.
