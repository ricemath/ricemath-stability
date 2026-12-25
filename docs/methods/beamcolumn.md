# Methods of src/beamcolumn.rs

Written by hand from the code. A function with a Definition or Derivation line is complete; the others stay in the gap list until a source is read. The plain function names the method of its `_u`, `_propagate` and `_batch` forms.

## amplification_uniform_load

**What it calculates.** Mid-span moment amplification of a pinned beam-column under axial load (uniform lateral load).

**Equation.** 2 (sec u - 1) / u^2 = (sin(u/2)/(u/2))^2 / cos u, u = (pi/2) sqrt(p), p = P / P_e (pinned Euler load).

**Steps of the code.** u from p; h = u/2; s = sin h / h (1 at h = 0); result s*s / cos u.

**Range and errors.** `InvalidInput` for `p` finite, >= 0 and < 1 (`p`). `NotFinite` when the result does not fit the type.

**Source.** The formula is beam-column theory named in the spec (Timoshenko and Gere); the book was not read.

## amplification_point_load

**What it calculates.** Mid-span moment amplification of a pinned beam-column under axial load (mid-span point load).

**Equation.** tan u / u, u = (pi/2) sqrt(p).

**Steps of the code.** u from p; tan u / u for u > 0, else 1.

**Range and errors.** `InvalidInput` for `p` finite, >= 0 and < 1 (`p`). `NotFinite` when the result does not fit the type.

**Source.** The formula is beam-column theory named in the spec (Timoshenko and Gere); the book was not read.

## amplification_end_moments

**What it calculates.** Amplification of the largest moment of a pinned beam-column with end moments M_A = beta M_B.

**Equation.** sqrt((1-beta)^2 + 4 beta sin^2 u) / (2 sin u cos u) when beta > cos 2u, else 1; u = (pi/2) sqrt(p).

**Steps of the code.** Checks p, beta. u from p. If beta > cos(2u): sn = sin u; sqrt((1-beta)^2 + 4 beta sn^2) / (2 sn cos u); else 1.

**Range and errors.** `InvalidInput` `p` not in [0, 1), `beta` not in [-1, 1] or not finite. `NotFinite` when the result does not fit the type.

**Source.** Timoshenko and Gere; the book was not read.

## amplification_fixed_uniform_end

**What it calculates.** End moment of a fixed-ended beam-column under uniform load.

**Equation.** 3 (sin u - u cos u) / (u^2 sin u), u = (pi/2) sqrt(p); 1 at p = 0.

**Steps of the code.** p = 0 gives 1. u <= 1: an alternating series (up to 16 terms, stop when a term no longer changes the sum) times 3 divided by sin u / u. u > 1: the closed form.

**Range and errors.** `InvalidInput` `p` not finite, < 0 or >= 4. `NotFinite` when the result does not fit the type.

**Source.** Timoshenko and Gere (spec: task mathematics only); the book was not read.

## amplification_fixed_uniform_mid

**What it calculates.** Mid-span moment of a fixed-ended beam-column under uniform load.

**Equation.** 6 (u - sin u) / (u^2 sin u), u = (pi/2) sqrt(p); 1 at p = 0.

**Steps of the code.** As the end moment, with factor 6 and the numerator u - sin u (series terms scaled by -z/((2n+2)(2n+3))).

**Range and errors.** `InvalidInput` `p` not finite, < 0 or >= 4. `NotFinite` when the result does not fit the type.

**Source.** Timoshenko and Gere (spec: task mathematics only); the book was not read.

## amplification_fixed_point_load

**What it calculates.** End moment of a fixed-ended beam-column under a mid-span point load.

**Equation.** tan h / h, h = (pi/4) sqrt(p); 1 at p = 0.

**Steps of the code.** Checks p in [0, 4). h = u/2 with u = (pi/2) sqrt(p). tan h / h for h > 0, else 1.

**Range and errors.** `InvalidInput` `p` not finite, < 0 or >= 4. `NotFinite` when the result does not fit the type.

**Source.** Timoshenko and Gere; the book was not read.

## deflection_amplification_uniform_load

**What it calculates.** Mid-span deflection amplification of a pinned beam-column (uniform load).

**Equation.** The ratio of the deflection with axial load to the one without. Pinned, uniform load: 24 (sec u - 1 - u^2/2) / (5 u^4); pinned, point load: 3 (tan u - u) / u^3, with u = (pi/2) sqrt(p). Fixed cases use u = (pi/4) sqrt(p) and the point-load form.

**Steps of the code.** u from p. u <= 1: a power series in z = u^2 (up to 16 terms, stop when the sum does not change) divided by cos u. u > 1: the closed form above. The fixed point-load function calls the fixed uniform-load function.

**Range and errors.** `InvalidInput` `p` not in [0, 1). `NotFinite` when the result does not fit the type.

**Source.** Timoshenko and Gere (spec: task mathematics only); the book was not read.

## deflection_amplification_point_load

**What it calculates.** Mid-span deflection amplification of a pinned beam-column (point load).

**Equation.** The ratio of the deflection with axial load to the one without. Pinned, uniform load: 24 (sec u - 1 - u^2/2) / (5 u^4); pinned, point load: 3 (tan u - u) / u^3, with u = (pi/2) sqrt(p). Fixed cases use u = (pi/4) sqrt(p) and the point-load form.

**Steps of the code.** u from p. u <= 1: a power series in z = u^2 (up to 16 terms, stop when the sum does not change) divided by cos u. u > 1: the closed form above. The fixed point-load function calls the fixed uniform-load function.

**Range and errors.** `InvalidInput` `p` not in [0, 1). `NotFinite` when the result does not fit the type.

**Source.** Timoshenko and Gere (spec: task mathematics only); the book was not read.

## deflection_amplification_fixed_uniform_load

**What it calculates.** Mid-span deflection amplification of a fixed-ended beam-column (fixed uniform load).

**Equation.** The ratio of the deflection with axial load to the one without. Pinned, uniform load: 24 (sec u - 1 - u^2/2) / (5 u^4); pinned, point load: 3 (tan u - u) / u^3, with u = (pi/2) sqrt(p). Fixed cases use u = (pi/4) sqrt(p) and the point-load form.

**Steps of the code.** u from p. u <= 1: a power series in z = u^2 (up to 16 terms, stop when the sum does not change) divided by cos u. u > 1: the closed form above. The fixed point-load function calls the fixed uniform-load function.

**Range and errors.** `InvalidInput` `p` not in [0, 4). `NotFinite` when the result does not fit the type.

**Source.** Timoshenko and Gere (spec: task mathematics only); the book was not read.

## deflection_amplification_fixed_point_load

**What it calculates.** Mid-span deflection amplification of a fixed-ended beam-column (fixed point load).

**Equation.** The ratio of the deflection with axial load to the one without. Pinned, uniform load: 24 (sec u - 1 - u^2/2) / (5 u^4); pinned, point load: 3 (tan u - u) / u^3, with u = (pi/2) sqrt(p). Fixed cases use u = (pi/4) sqrt(p) and the point-load form.

**Steps of the code.** u from p. u <= 1: a power series in z = u^2 (up to 16 terms, stop when the sum does not change) divided by cos u. u > 1: the closed form above. The fixed point-load function calls the fixed uniform-load function.

**Range and errors.** `InvalidInput` `p` not in [0, 4). `NotFinite` when the result does not fit the type.

**Source.** Timoshenko and Gere (spec: task mathematics only); the book was not read.
