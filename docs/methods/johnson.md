# Methods of src/johnson.rs

Written by hand from the code. A function with a Definition or Derivation line is complete; the others stay in the gap list until a source is read. The plain function names the method of its `_u`, `_propagate` and `_batch` forms.

## johnson_transition

**What it calculates.** The slenderness at which the parabolic (Johnson) curve meets the Euler curve.

**Equation.** lambda_t = pi sqrt(2 E / sigma_y).

**Steps of the code.** Checks inputs. direct = pi sqrt(2 e) / sqrt(sigma_y); if it is not finite, pi sqrt 2 (sqrt e / sqrt sigma_y).

**Range and errors.** `InvalidInput` `yield_stress`, `e` not finite and > 0. `NotFinite` when the result does not fit the type.

**Derivation.** Define the parabola `s = sy-C lambda^2` and require
value and slope agreement with `s_E = pi^2 E/lambda^2` at positive lambda_t.
Slope equality gives `C lambda_t^4 = pi^2 E`.
Value equality then gives `sy-C lambda_t^2 = C lambda_t^2`,
so `C lambda_t^2 = sy/2`. Eliminating C yields
`lambda_t^2 = 2 pi^2 E/sy`, hence `lambda_t = pi sqrt(2 E/sy)`.
Positive stress inputs select the positive, dimensionless root.
The fallback separates square roots to avoid intermediate overflow.

**Source.** Derived from the stated model above. Unread works in the register are see-also only.

## johnson_stress

**What it calculates.** The critical stress of a column by the Johnson parabola for short columns and the Euler curve for long ones.

**Equation.** lambda <= lambda_t: sigma = sigma_y (1 - t^2/2), t = lambda / lambda_t; else sigma = pi^2 E / lambda^2.

**Steps of the code.** Computes the direct expression lambda_t = pi sqrt(2 e) / sqrt(yield_stress), checking it for finiteness; branches on lambda <= lambda_t. There is no overflow fallback in this function.

**Range and errors.** `InvalidInput` `yield_stress`, `e` not > 0; `slenderness` not finite and >= 0. `NotFinite` when the result does not fit the type.

**Derivation.** Tangency in `johnson_transition` gives
`C = sy/(2 lambda_t^2) = sy^2/(4 pi^2 E)`.
Substitution in `s = sy-C lambda^2` gives
`s = sy[1-(lambda/lambda_t)^2/2]` through lambda_t.
At the join, value sy/2 and slope `-sy/lambda_t` agree with Euler.
Above lambda_t the code returns `pi^2 E/lambda^2`; at zero it returns sy.
This is a stipulated parabola with a tangency condition, with no design-code
strength factors. Positive finite sy and E and nonnegative finite lambda
are required. The code computes the direct transition locally, without the
fallback of `johnson_transition`, and can report `NotFinite` for that intermediate.

**Source.** Derived from the stated model above. Unread works in the register are see-also only.

## rankine_stress

**What it calculates.** The Rankine-type critical stress.

**Equation.** sigma = sigma_y / (1 + (sigma_y / E) (lambda / pi)^2).

**Steps of the code.** q = lambda / pi; result sigma_y / (1 + sigma_y / e * q * q).

**Range and errors.** `InvalidInput` as `johnson_stress`. `NotFinite` when the result does not fit the type.

**Derivation.** Stipulate `1/s = 1/sy+1/s_E`, with
`s_E = pi^2 E/lambda^2` for lambda > 0.
Substitution gives `1/s = (1/sy)[1+(sy/E)(lambda/pi)^2]`.
Inversion yields `s = sy/[1+(sy/E)(lambda/pi)^2]`, the code expression.
As lambda tends to zero, the Euler reciprocal term vanishes, giving s = sy;
this continuous extension defines the zero case. For positive lambda the
reciprocal sum exceeds either term, so s is below both limiting stresses.
Positive finite sy and E and nonnegative finite lambda are required.
The ratio sy/E and slenderness are dimensionless.

**Source.** Derived from the stated model above. Unread works in the register are see-also only.

## tangent_modulus

**What it calculates.** The tangent modulus of a Ramberg-Osgood stress-strain curve.

**Equation.** eps = sigma/E + 0.002 (sigma/sigma_02)^n; E_t = E / (1 + 0.002 n (E/sigma_02) (sigma/sigma_02)^(n-1)).

**Steps of the code.** Checks e, sigma_02 > 0, n finite and > 1, sigma >= 0. sigma = 0 returns E. Else a = 0.002 n; E / (1 + a (E/sigma_02) pow(sigma/sigma_02, n - 1)), with libm pow.

**Range and errors.** `InvalidInput` for the first bad input. `NotFinite` when the result does not fit the type.

**Derivation.** Start: eps = sigma/E + 0.002 (sigma/sigma_02)^n (the stated curve). d eps / d sigma = 1/E + 0.002 n (1/sigma_02) (sigma/sigma_02)^(n-1). E_t = 1 / (d eps / d sigma) = E / (1 + 0.002 n (E/sigma_02) (sigma/sigma_02)^(n-1)).

**Source.** Derived below from the stated curve. The works in the register are see-also only.

## tangent_modulus_stress

**What it calculates.** The tangent-modulus buckling stress of a column with a Ramberg-Osgood material.

**Equation.** sigma / E + a (sigma / sigma_02)^n = (pi / lambda)^2, a = 0.002 n.

**Steps of the code.** Checks inputs. target = (pi/lambda)^2. hi = min(target E, sigma_02 (target / a)^(1/n)). Solves f(sigma) = sigma/E + a (sigma/sigma_02)^n - target on [0, hi]. Root search: bisection (`solve::bisect`): halve the bracket until no float lies between the ends (at most 2200 halvings); `NotConverged` when the ends show no sign change or `f` gives NaN.

**Range and errors.** `InvalidInput` for the first bad input (`slenderness` > 0). `NotFinite`; `NotConverged` from the root search.

**Derivation.** Start: sigma = pi^2 E_t / lambda^2 (the Euler stress with the tangent modulus) and E_t from `tangent_modulus`. Then (pi/lambda)^2 = sigma / E_t = sigma (1/E + 0.002 n sigma^(n-1)/sigma_02^n) = sigma/E + 0.002 n (sigma/sigma_02)^n. The left side increases with sigma, so the root is unique; hi bounds it because both terms are non-negative.

**Source.** Derived below. The works in the register are see-also only.
