# Methods of src/alignment.rs

Written by hand from the code. A function with a Definition or Derivation line is complete; the others stay in the gap list until a source is read. The plain function names the method of its `_u`, `_propagate` and `_batch` forms.

## k_braced

**What it calculates.** The effective length factor K of a column in a braced frame, from the alignment chart equation.

**Equation.** With x = pi / K, a = ga*gb/4 and b = (ga+gb)/2: a x^2 + b (1 - x / tan x) + 2 tan(x/2) / x - 1 = 0, K in (1/2, 1). `ga`, `gb` are dimensionless end restraint ratios.

**Steps of the code.** Checks `ga`, `gb`. Forms f(x) = -(a x^2 (x sin x) + b (x sin x - x^2 cos x) + 2 (1 - cos x) - x sin x), the chart equation times -x sin x, so no pole. f(pi) < 0 < f(2 pi). Root search on [pi, 2 pi]. K = pi / x. Root search: bisection (`solve::bisect`): halve the bracket until no float lies between the ends (at most 2200 halvings); `NotConverged` when the ends show no sign change or `f` gives NaN.

**Range and errors.** `InvalidInput` names the first input that fails: `ga`, `gb`. `NotFinite` when the result does not fit the type. `NotConverged` from the root search.

**Derivation.** Use the end moments of `stability_functions`: M_a = (EI/L)(s a + t b), M_b = (EI/L)(t a + s b), with w = pi/K = k L, for a column with no chord rotation (braced). Assume all columns at a joint have the same w, beams bend in single curvature (ends rotate by a and -a, so a beam gives the restoring moment 2 E I_b a / L_b), and the joint is in moment equilibrium. At joint a: sum(E I_c/L_c)(s a + t b) + sum(2 E I_b/L_b) a = 0. Divide by sum(E I_c/L_c) and put ga = sum(I_c/L_c)/sum(I_b/L_b): (s + 2/ga) a + t b = 0. In the same way at joint b: t a + (s + 2/gb) b = 0.
A non-zero (a, b) needs a zero determinant: (s + 2/ga)(s + 2/gb) - t^2 = 0, that is (s^2 - t^2) + 2 s (1/ga + 1/gb) + 4/(ga gb) = 0. Multiply by ga gb/4: (ga gb/4)(s^2 - t^2) + ((ga + gb)/2) s + 1 = 0.
Identity: s - t = w (2 sin w - w cos w - w)/Dn and s + t = w^2 (1 - cos w)/Dn; their product is w^3 (1 - cos w)(2 sin w - w - w cos w)/Dn^2 = w^3 (2 sin w (1 - cos w) - w sin^2 w)/Dn^2 = w^3 sin w (2 - 2 cos w - w sin w)/Dn^2 = w^3 sin w/Dn. So s^2 - t^2 = w^3 sin w / Dn.
Multiply the determinant equation by Dn/(w sin w): (ga gb/4) w^2 + ((ga + gb)/2)(sin w - w cos w)/sin w + Dn/(w sin w) = 0. Here (sin w - w cos w)/sin w = 1 - w/tan w, and Dn/(w sin w) = 2 (1 - cos w)/(w sin w) - 1 = 2 tan(w/2)/w - 1. The result is the chart equation of the Equation line. The code multiplies it by -w sin w so that it has no pole, and K = pi/w is searched on w in [pi, 2 pi] (K in (1/2, 1)).

**Source.** Derived from the stated model above. Unread works in the register are see-also only.

## k_sway

**What it calculates.** The effective length factor K of a column in a sway frame, from the alignment chart equation.

**Equation.** With x = pi / K: (ga gb x^2 - 36) / (6 (ga + gb)) - x / tan x = 0, K > 1.

**Steps of the code.** Checks `ga`, `gb`. f(x) = (ga gb x^2 - 36) (sin x / x) - 6 (ga + gb) cos x, with sin x / x = 1 at x = 0; f is the chart equation times 6 (ga+gb) sin x / x > 0. f(0) < 0 < f(pi). Root search on [0, pi]. K = pi / x. Root search: bisection (`solve::bisect`): halve the bracket until no float lies between the ends (at most 2200 halvings); `NotConverged` when the ends show no sign change or `f` gives NaN.

**Range and errors.** `InvalidInput` names the first input that fails: `ga`, `gb`. `NotFinite` when the result does not fit the type. `NotConverged` from the root search.

**Derivation.** Model: a column with a relative end displacement (sway) and no transverse force at its ends. With k^2 = P/(EI), v = A + B x + C sin(kx) + D cos(kx). The end shear is H = EI v''' + P v' = EI (v''' + k^2 v'). Here v''' + k^2 v' = k^2 B, so no shear means B = 0. The end rotations are then a = v'(0) = C k and b = v'(L) = C k cos w - D k sin w, w = kL. The end moment is M_a = -EI v''(0) = EI k^2 D, and D = (a cos w - b)/(k sin w), so M_a = (EI/L) w (a cot w - b/sin w); by symmetry M_b = (EI/L) w (b cot w - a/sin w).
Beams bend in double curvature (both ends rotate by the same angle), so a beam gives the restoring moment 6 E I_b a / L_b. Joint equilibrium, divided by sum(E I_c/L_c), with ga, gb as for `k_braced`: (w cot w + 6/ga) a - (w/sin w) b = 0 and -(w/sin w) a + (w cot w + 6/gb) b = 0.
The determinant is (w cot w + 6/ga)(w cot w + 6/gb) - w^2/sin^2 w = 0. Since w^2 cot^2 w - w^2/sin^2 w = -w^2, this is -w^2 + 6 w cot w (1/ga + 1/gb) + 36/(ga gb) = 0. Multiply by ga gb: -ga gb w^2 + 6 (ga + gb) w cot w + 36 = 0, so (ga gb w^2 - 36)/(6 (ga + gb)) = w/tan w, with w = pi/K. The code multiplies this by 6 (ga + gb) sin(w)/w, which has no pole, and searches w in [0, pi] (K > 1).

**Source.** Derived from the stated model above. Unread works in the register are see-also only.

## g_for_k_braced

**What it calculates.** The end restraint ratio ga that gives a stated K in a braced frame, for a known gb.

**Equation.** ga = (1 - 2 tan(x/2)/x - gb w/2) / (gb x^2/4 + w/2), with x = pi / K, w = 1 - x / tan x.

**Steps of the code.** Needs K finite in (1/2, 1) and gb > 0. Computes x = pi / K, ct = x cos x / sin x, w = 1 - ct, the numerator and the denominator above, and the quotient. No iteration.

**Range and errors.** `InvalidInput` for `k` outside (1/2, 1) or not finite, for `gb` not finite and > 0, and for `k` when the quotient is not finite and > 0 (no positive restraint gives this K).

**Derivation.** Start: (ga gb/4) x^2 + ((ga+gb)/2) w + 2 tan(x/2)/x - 1 = 0 with w = 1 - x/tan x. Collect the terms in ga: ga (gb x^2/4 + w/2) + gb w/2 + 2 tan(x/2)/x - 1 = 0. Solve: ga = (1 - 2 tan(x/2)/x - gb w/2) / (gb x^2/4 + w/2). This is the expression of the code.

**Source.** The starting equation is the braced chart equation of `k_braced`. The works in the register are see-also only.

## g_for_k_sway

**What it calculates.** The end restraint ratio ga that gives a stated K in a sway frame, for a known gb.

**Equation.** ga = (36 + 6 gb ct) / (gb x^2 - 6 ct), with x = pi / K, ct = x / tan x.

**Steps of the code.** Needs K finite and > 1, gb > 0. Computes x = pi / K, ct = x cos x / sin x, then the quotient. No iteration.

**Range and errors.** `InvalidInput` for `k` not finite or <= 1, for `gb` not finite and > 0, and for `k` when the quotient is not finite and > 0.

**Derivation.** Start: (ga gb x^2 - 36) / (6 (ga + gb)) = ct. Multiply: ga gb x^2 - 36 = 6 ct ga + 6 ct gb. Collect ga: ga (gb x^2 - 6 ct) = 36 + 6 ct gb. Solve for ga. This is the expression of the code.

**Source.** The starting equation is the sway chart equation of `k_sway`. The works in the register are see-also only.

## stability_functions

**What it calculates.** The two stability functions of a beam-column member under axial compression, as functions of p = P / P_e.

**Equation.** w = pi sqrt(p), h = w/2, den = 4 sin(h) F(h); results w F(w) / den and w G(w) / den, with F(v) = sin v - v cos v and G(w) = w - sin w.

**Steps of the code.** Checks p finite in [0, 4). p = 0 returns [4, 2]. F and G use the series v^3/6 times a 14-term alternating sum when |argument| <= 1 (weights 2k for F, 1 for G), else the closed form. No iteration.

**Range and errors.** `InvalidInput` `p` outside [0, 4) or not finite. `NotFinite` when the result does not fit the type.

**Derivation.** Model: a prismatic member of length L, flexural rigidity EI, axial compression P, no transverse load, no chord rotation, end rotations a (at x = 0) and b (at x = L), both in the sense of the end moments. With k^2 = P/(EI) and w = kL the deflection obeys v'''' + k^2 v'' = 0 (the moment M = EI v'' obeys M'' + k^2 M = 0), with v(0) = v(L) = 0. In the variable xi = x/L the general solution is v = A + B xi + C sin(w xi) + D cos(w xi).
The conditions are: v(0) = 0 gives A = -D. v(1) = 0 gives B = D (1 - cos w) - C sin w. The slopes are L a = B + w C and L b = B + w (C cos w - D sin w). Substituting B: L a = D (1 - cos w) + C (w - sin w) and L b = D (1 - cos w - w sin w) + C (w cos w - sin w).
The determinant of this pair for (D, C) is (1 - cos w)(w cos w - sin w) - (w - sin w)(1 - cos w - w sin w) = -w (2 - 2 cos w - w sin w) = -w Dn, with Dn = 2 - 2 cos w - w sin w. Cramer's rule gives D = [a L (sin w - w cos w) + b L (w - sin w)] / (w Dn).
The end moment is M_a = -EI v''(0) = EI w^2 D / L^2, so M_a = (EI/L)(s a + t b) with s = w (sin w - w cos w) / Dn and t = w (w - sin w) / Dn. For w -> 0 this gives s -> 4, t -> 2.
Code form: with h = w/2, 2 - 2 cos w = 4 sin^2 h and w sin w = 4 h sin h cos h, so Dn = 4 sin h (sin h - h cos h) = 4 sin(h) F(h), where F(v) = sin v - v cos v. Then s = w F(w)/Dn and t = w G(w)/Dn with G(w) = w - sin w, and w = pi sqrt(p) because k^2 L^2 = P L^2/(EI) = pi^2 P/P_e. This is the expression of the code; the half-angle form avoids the cancellation of 2 - 2 cos w for small w.

**Source.** Derived from the stated model above. Unread works in the register are see-also only.
