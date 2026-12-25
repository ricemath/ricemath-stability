# Methods of src/secant.rs

Written by hand from the code. A function with a Definition or Derivation line is complete; the others stay in the gap list until a source is read. The plain function names the method of its `_u`, `_propagate` and `_batch` forms.

## secant_max_stress

**What it calculates.** The maximum stress of a pinned column with load eccentricity.

**Equation.** sigma_max = sigma (1 + e_c sec(u)), u = (lambda/2) sqrt(sigma/E); e_c is the eccentricity ratio.

**Steps of the code.** Checks inputs; u; fails when u >= pi/2; result sigma (1 + ecc / cos u).

**Range and errors.** `InvalidInput` for `sigma` at or above the Euler stress, and for any other bad input. `NotFinite` when the result does not fit the type.

**Source.** Timoshenko and Gere; Roark; neither was read.

## secant_yield_stress

**What it calculates.** The mean stress at which the secant maximum stress reaches yield.

**Equation.** g(s) = (s - sigma_y) cos((lambda/2) sqrt(s/E)) + s e_c = 0.

**Steps of the code.** hi = min(sigma_y, Euler stress). If g(hi) <= 0 return hi. Else bisection on [0, hi]. Root search: bisection (`solve::bisect`): halve the bracket until no float lies between the ends (at most 2200 halvings); `NotConverged` when the ends show no sign change or `f` gives NaN.

**Range and errors.** `InvalidInput` for any input not > 0. `NotFinite` when the result does not fit the type.

**Source.** Timoshenko and Gere; Roark; neither was read.

## secant_max_stress_unequal

**What it calculates.** The maximum stress with unequal end eccentricities ecc_a, ecc_b.

**Equation.** sigma (1 + ecc_b A), A = hypot((1+beta) sin u, (1-beta) cos u) / (2 sin u cos u) when beta = ecc_a/ecc_b > cos 2u, else 1.

**Steps of the code.** Equal ends call `secant_max_stress`. Else u, check u < pi/2, A as above.

**Range and errors.** `InvalidInput` for `ecc_b` < 0, |ecc_a| > ecc_b, or `sigma` at or above the Euler stress. `NotFinite` when the result does not fit the type.

**Source.** Timoshenko and Gere (spec: task mathematics only); not read.

## secant_yield_stress_unequal

**What it calculates.** The mean stress at which the unequal-eccentricity maximum stress reaches yield.

**Equation.** g(s) = (s - sigma_y) 2 sin u cos u + s ecc_b hypot((1+beta) sin u, (1-beta) cos u) = 0 on the branch beta > cos 2u, else (s - sigma_y) + s ecc_b = 0.

**Steps of the code.** Equal ends call `secant_yield_stress`. ecc_b = 0 or ecc_a = -ecc_b: min(hi, sigma_y/(1+ecc_b)). Else bisection on [0, hi] as in `secant_yield_stress`. Root search: bisection (`solve::bisect`): halve the bracket until no float lies between the ends (at most 2200 halvings); `NotConverged` when the ends show no sign change or `f` gives NaN.

**Range and errors.** `InvalidInput` for the first bad input. `NotFinite` when the result does not fit the type. `NotConverged`.

**Source.** Timoshenko and Gere (spec: task mathematics only); not read.
