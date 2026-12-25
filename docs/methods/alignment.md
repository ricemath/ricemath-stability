# Methods of src/alignment.rs

Written by hand from the code. A function with a Definition or Derivation line is complete; the others stay in the gap list until a source is read. The plain function names the method of its `_u`, `_propagate` and `_batch` forms.

## k_braced

**What it calculates.** The effective length factor K of a column in a braced frame, from the alignment chart equation.

**Equation.** With x = pi / K, a = ga*gb/4 and b = (ga+gb)/2: a x^2 + b (1 - x / tan x) + 2 tan(x/2) / x - 1 = 0, K in (1/2, 1). `ga`, `gb` are dimensionless end restraint ratios.

**Steps of the code.** Checks `ga`, `gb`. Forms f(x) = -(a x^2 (x sin x) + b (x sin x - x^2 cos x) + 2 (1 - cos x) - x sin x), the chart equation times -x sin x, so no pole. f(pi) < 0 < f(2 pi). Root search on [pi, 2 pi]. K = pi / x. Root search: bisection (`solve::bisect`): halve the bracket until no float lies between the ends (at most 2200 halvings); `NotConverged` when the ends show no sign change or `f` gives NaN.

**Range and errors.** `InvalidInput` names the first input that fails: `ga`, `gb`. `NotFinite` when the result does not fit the type. `NotConverged` from the root search.

**Source.** The chart equation is named by the spec (Julian and Lawrence); no text was read.

## k_sway

**What it calculates.** The effective length factor K of a column in a sway frame, from the alignment chart equation.

**Equation.** With x = pi / K: (ga gb x^2 - 36) / (6 (ga + gb)) - x / tan x = 0, K > 1.

**Steps of the code.** Checks `ga`, `gb`. f(x) = (ga gb x^2 - 36) (sin x / x) - 6 (ga + gb) cos x, with sin x / x = 1 at x = 0; f is the chart equation times 6 (ga+gb) sin x / x > 0. f(0) < 0 < f(pi). Root search on [0, pi]. K = pi / x. Root search: bisection (`solve::bisect`): halve the bracket until no float lies between the ends (at most 2200 halvings); `NotConverged` when the ends show no sign change or `f` gives NaN.

**Range and errors.** `InvalidInput` names the first input that fails: `ga`, `gb`. `NotFinite` when the result does not fit the type. `NotConverged` from the root search.

**Source.** The chart equation is named by the spec (Julian and Lawrence); no text was read.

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

**Source.** The stability functions of Timoshenko and Gere; the book was not read.
