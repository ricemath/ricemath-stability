# Methods of src/plate.rs

Written by hand from the code. A function with a Definition or Derivation line is complete; the others stay in the gap list until a source is read. The plain function names the method of its `_u`, `_propagate` and `_batch` forms.

## plate_k_compression

**What it calculates.** The buckling coefficient k and the half-wave number m of a simply supported plate under uniform compression, alpha = a/b.

**Equation.** k = (m/alpha + alpha/m)^2; the smaller of the values at m0 = max(floor(alpha), 1) and m0 + 1.

**Steps of the code.** Computes both values and returns [k, m] of the smaller.

**Range and errors.** `InvalidInput` `alpha` not > 0. `NotFinite` when the result does not fit the type.

**Source.** Timoshenko and Woinowsky-Krieger; the book was not read.

## plate_k_biaxial

**What it calculates.** The buckling coefficient of a simply supported plate under compression with a second load ratio phi.

**Equation.** k = (mu + 1)^2 / (mu + phi), mu = (m/alpha)^2; infinite when mu + phi <= 0.

**Steps of the code.** x = alpha sqrt(max(1 - 2 phi, 0)); m0 = max(floor(x), 1); the smaller of m0 and m0 + 1.

**Range and errors.** `InvalidInput` `alpha` not > 0; `phi` not finite or > 2. `NotFinite` when the result does not fit the type.

**Source.** Timoshenko and Woinowsky-Krieger; the book was not read.

## plate_critical_stress

**What it calculates.** The elastic critical stress of a plate from its k.

**Equation.** sigma = k pi^2 E / (12 (1 - nu^2)) (t/b)^2.

**Steps of the code.** Checks inputs; r = t/b; the formula above.

**Range and errors.** `InvalidInput` `nu` not in (-1, 1/2]; others not > 0. `NotFinite` when the result does not fit the type.

**Source.** Timoshenko and Woinowsky-Krieger; the book was not read.

## plate_k_compression_clamped

**What it calculates.** The k of a plate with clamped edges under compression, with m.

**Equation.** For each m: q = (pi/2) m / alpha; z is the root in [pi/2, pi] of -(z/r sin z + tanh r cos z) with r = hypot(z, sqrt 2 q); k = ((2/pi)(z^2/q + q))^2.

**Steps of the code.** Search window of m from alpha/0.7 to alpha/0.6; binary narrowing on k(m) <= k(m+1) until at most 256 values remain; then the smallest k by scan. Each k uses a bisection. Root search: bisection (`solve::bisect`): halve the bracket until no float lies between the ends (at most 2200 halvings); `NotConverged` when the ends show no sign change or `f` gives NaN.

**Range and errors.** `InvalidInput` `alpha` not > 0. `NotConverged` when the window is too large. `NotFinite` when the result does not fit the type.

**Source.** Timoshenko and Woinowsky-Krieger (spec: task mathematics only); the book was not read.

## plate_k_compression_free_edge

**What it calculates.** The k of a plate with one free long edge under compression.

**Equation.** The lowest root k of F(k) = b u^2 tanh a cos b - a v^2 sin b, with q = pi/alpha, s = pi sqrt k, a = sqrt(sq + q^2), b = sqrt(sq - q^2), u = a^2 - nu q^2, v = b^2 + nu q^2.

**Steps of the code.** k is scanned on a geometric grid of 64 steps between 1/alpha^2 and (alpha + 1/alpha)^2; the first sign change is refined by bisection. F is evaluated in f64.

**Range and errors.** `InvalidInput` `alpha` not > 0, `nu` not in [0, 1/2], or no root inside the interval. `NotFinite` when the result does not fit the type.

**Source.** Timoshenko and Woinowsky-Krieger (spec: task mathematics only); the book was not read.
