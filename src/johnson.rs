//! The Johnson parabola for an inelastic column, tangent to the Euler curve, and the
//! Rankine-Gordon formula.
//!
//! The parabola `sigma = sy (1 - (lambda / lambda_t)^2 / 2)` meets the Euler stress
//! `pi^2 E / lambda^2` with the same value `sy / 2` and the same slope at the transition
//! slenderness `lambda_t = pi sqrt(2 E / sy)`. Rankine-Gordon is
//! `1 / sigma = 1 / sy + 1 / sigma_euler`. The functions are unit-neutral.
//!
//! Operation order (the fixtures were measured with it):
//!
//! ```text
//! johnson_transition:  pi * sqrt(2 * e) / sqrt(yield_stress)
//! johnson_stress:      lt = pi * sqrt(2 * e) / sqrt(yield_stress)
//!     slenderness <= lt:  t = slenderness / lt;  yield_stress * (1 - 0.5 * t * t)
//!     else:               q = pi / slenderness;  q * q * e
//! rankine_stress:      q = slenderness / pi;  yield_stress / (1 + yield_stress / e * q * q)
//! ```
//!
//! A transition slenderness that is not finite in the type (for example above the largest
//! `f32`) gives `NotFinite` before the Johnson branch is chosen.
//!
//! Ramberg-Osgood uses `strain = sigma / E + 0.002 (sigma / sigma_02)^n`.
//! Operation order: `a = 0.002 * n`; tangent modulus is
//! `E / (1 + a * (E / sigma_02) * pow(sigma / sigma_02, n - 1))`.
//! At zero stress return `E` before forming ratios. For buckling, `q = pi / lambda`,
//! `target = q * q`, `hi = min(target * E, sigma_02 * pow(target / a, 1 / n))`.
//! Bisect `sigma / E + a * pow(sigma / sigma_02, n) - target` on `[0, hi]`.
//! Powers use libm double precision, then round to `T`; other operations use `T`.
//! Nonfinite tangent denominators, targets or upper bounds give `NotFinite`.

use crate::error::{Error, check_finite, check_nonnegative, check_positive, finite, invalid};
use crate::float::Float;

/// Tells you the slenderness where two column rules meet. Below it the column fails by yielding. Above it the column bends sideways.
///
/// The slenderness `lambda_t = pi sqrt(2 E / sy)` where the Johnson parabola meets the Euler
/// curve.
///
/// At this slenderness both formulas give `sy / 2` and the same slope. `yield_stress` is the
/// yield stress `sy` and `e` the modulus of elasticity. The value is
/// `pi * sqrt(2 * e) / sqrt(yield_stress)`, so `2 * e / yield_stress` is not formed.
///
/// Inputs: `yield_stress` finite and > 0, then `e` finite and > 0.
///
/// # Usage
///
/// Use to locate the dimensionless slenderness where the Johnson parabola joins
/// the Euler curve; use [`johnson_stress`] for the stress itself.
/// `yield_stress` and `e` (elastic modulus) must be finite and positive, with the
/// same stress units. Do not mix Pa and `MPa` or substitute a length for the result.
/// Use `f64` if the transition calculation overflows `f32`; it returns `NotFinite`.
///
/// # Errors
///
/// `InvalidInput` `"yield_stress"` or `"e"` when the value is not finite and > 0; `NotFinite`
/// when `lambda_t` overflows the type.
///
/// # Examples
///
/// ```
/// use ricemath_stability::{johnson_stress, johnson_transition};
/// let sy = 250.0_f64;
/// let lt = johnson_transition(sy, 200_000.0).unwrap();
/// let s = johnson_stress(sy, 200_000.0, lt).unwrap();
/// assert!((s - sy / 2.0).abs() <= 8.0 * f64::EPSILON * sy);
/// ```
///
/// # How it fits
///
/// Use it with [`johnson_stress`], which switches rule at this slenderness. [`crate::euler_slenderness`] is a close relative. Method: [Johnson's parabolic formula](https://en.wikipedia.org/wiki/Johnson%27s_parabolic_formula).
///
/// # See also
///
/// - [`johnson_stress`]: stress on either side of the transition.
/// - [`crate::euler_slenderness`]: slenderness at a target Euler stress.
///
/// # Arithmetic
/// Caller-type arithmetic: every operation is evaluated in `T` (`f32` or `f64`); the returned value is the last rounded result and no wider type is used.
/// # Example in `f32`
/// ```
/// use ricemath_stability::johnson_transition;
/// assert!(johnson_transition(250.0_f32, 200_000.0).is_ok());
/// ```
pub fn johnson_transition<T: Float>(yield_stress: T, e: T) -> Result<T, Error> {
    check_positive("yield_stress", yield_stress)?;
    check_positive("e", e)?;
    let direct = T::PI * (T::TWO * e).sqrt() / yield_stress.sqrt();
    if direct.is_finite() {
        return finite(direct);
    }
    // 2 * e or the numerator overflowed: divide the square roots first.
    finite(T::PI * T::TWO.sqrt() * (e.sqrt() / yield_stress.sqrt()))
}

/// Tells you the failure stress of a column of a given slenderness, for short and long columns with one rule. Use it when a column may yield before it bends.
///
/// The Johnson compressive stress: the parabola `sy (1 - (lambda / lambda_t)^2 / 2)` up to
/// `lambda_t`, and the Euler stress `pi^2 E / lambda^2` above it.
///
/// `yield_stress` is `sy`, `e` the modulus, `slenderness` the ratio `lambda = L_eff / r`.
/// At zero slenderness the stress is `yield_stress`. At `lambda_t` the stress is `sy / 2`.
///
/// Inputs, in order: `yield_stress` finite and > 0, `e` finite and > 0, `slenderness` finite
/// and >= 0.
///
/// # Usage
///
/// Use for the Johnson parabola with its Euler continuation; use [`rankine_stress`]
/// for the Rankine-Gordon relation instead. This formula supplies no design factors.
/// `yield_stress` and `e` (elastic modulus) must be finite and positive, in the same
/// stress units; the result uses those units. `slenderness = L_eff / r` is finite,
/// dimensionless and nonnegative. Zero returns the yield stress.
/// Do not mix stress units. The transition is checked even on the Euler branch;
/// use `f64` if its calculation overflows `f32`.
///
/// # Errors
///
/// `InvalidInput` `"yield_stress"`, `"e"` or `"slenderness"` when the value breaks the rule
/// above; `NotFinite` when the transition slenderness or the stress overflows the type.
///
/// # Examples
///
/// ```
/// use ricemath_stability::johnson_stress;
/// // Yield stress and modulus in MPa; slenderness is dimensionless.
/// let stress = johnson_stress(250.0_f64, 200_000.0, 80.0).unwrap();
/// assert!(stress > 0.0 && stress < 250.0);
/// ```
///
/// # How it fits
///
/// [`johnson_transition`] gives the switch point. [`rankine_stress`] is another rule for the same task. [`crate::euler_stress`] is the rule for slim columns alone. Method: [Johnson's parabolic formula](https://en.wikipedia.org/wiki/Johnson%27s_parabolic_formula), joined to the Euler curve.
///
/// # See also
///
/// - [`johnson_transition`]: transition slenderness.
/// - [`rankine_stress`]: Rankine-Gordon combination.
/// - [`crate::euler_stress`]: purely elastic stress.
///
/// # Arithmetic
/// Caller-type arithmetic: every operation is evaluated in `T` (`f32` or `f64`); the returned value is the last rounded result and no wider type is used.
/// # Example in `f32`
/// ```
/// use ricemath_stability::johnson_stress;
/// assert!(johnson_stress(250.0_f32, 200_000.0, 50.0).is_ok());
/// ```
pub fn johnson_stress<T: Float>(yield_stress: T, e: T, slenderness: T) -> Result<T, Error> {
    check_positive("yield_stress", yield_stress)?;
    check_positive("e", e)?;
    check_nonnegative("slenderness", slenderness)?;
    let lt = finite(T::PI * (T::TWO * e).sqrt() / yield_stress.sqrt())?;
    if slenderness <= lt {
        let t = slenderness / lt;
        finite(yield_stress * (T::ONE - T::HALF * t * t))
    } else {
        let q = T::PI / slenderness;
        finite(q * q * e)
    }
}

/// Tells you the failure stress of a column by a second rule. This rule blends yielding and sideways bending in one smooth curve.
///
/// The Rankine-Gordon stress `sy / (1 + sy lambda^2 / (pi^2 E))`.
///
/// This is `1 / sy + 1 / sigma_euler` inverted, with `sigma_euler = pi^2 E / lambda^2`.
/// `yield_stress` is `sy`, `e` the modulus, `slenderness` the ratio `lambda = L_eff / r`.
/// For `lambda > 0` the value is below both `sy` and the Euler stress, and at `lambda = 0` it
/// equals `sy`.
///
/// Inputs, in order: `yield_stress` finite and > 0, `e` finite and > 0, `slenderness` finite
/// and >= 0.
///
/// # Usage
///
/// Use for the Rankine-Gordon combination of yield and Euler stresses; use
/// [`johnson_stress`] for a parabola joined to the Euler curve instead.
/// `yield_stress` and `e` (elastic modulus) must be finite and positive, in the same
/// stress units; the result uses those units. `slenderness = L_eff / r` must be
/// finite, dimensionless and nonnegative. Zero returns the yield stress.
/// Do not pass a length as slenderness or mix stress units.
///
/// # Errors
///
/// `InvalidInput` `"yield_stress"`, `"e"` or `"slenderness"` when the value breaks the rule
/// above; `NotFinite` when the stress overflows the type.
///
/// # Examples
///
/// ```
/// use ricemath_stability::euler_stress;
/// use ricemath_stability::rankine_stress;
/// let s = rankine_stress(250.0_f64, 200_000.0, 100.0).unwrap();
/// let se = euler_stress(200_000.0_f64, 100.0).unwrap();
/// assert!(s < 250.0 && s < se);
/// ```
///
/// # How it fits
///
/// Use it in place of [`johnson_stress`] when you want one smooth formula with no switch point. [`crate::euler_stress`] gives its second limit. Method: the Rankine-Gordon formula (see [buckling](https://en.wikipedia.org/wiki/Buckling)).
///
/// # See also
///
/// - [`johnson_stress`]: parabola with Euler continuation.
/// - [`crate::euler_stress`]: purely elastic stress.
///
/// # Arithmetic
/// Caller-type arithmetic: every operation is evaluated in `T` (`f32` or `f64`); the returned value is the last rounded result and no wider type is used.
/// # Example in `f32`
/// ```
/// use ricemath_stability::rankine_stress;
/// assert!(rankine_stress(250.0_f32, 200_000.0, 50.0).is_ok());
/// ```
pub fn rankine_stress<T: Float>(yield_stress: T, e: T, slenderness: T) -> Result<T, Error> {
    check_positive("yield_stress", yield_stress)?;
    check_positive("e", e)?;
    check_nonnegative("slenderness", slenderness)?;
    let q = slenderness / T::PI;
    finite(yield_stress / (T::ONE + yield_stress / e * q * q))
}

fn curve_inputs<T: Float>(e: T, sigma_02: T, n: T) -> Result<(), Error> {
    check_positive("e", e)?;
    check_positive("sigma_02", sigma_02)?;
    check_finite("n", n)?;
    if n <= T::ONE {
        return Err(invalid("n", "must be finite and greater than 1"));
    }
    Ok(())
}

fn power<T: Float>(base: T, exponent: T) -> T {
    T::from_f64(libm::pow(base.to_f64(), exponent.to_f64()))
}

/// Tangent modulus of the caller's Ramberg-Osgood curve.
///
/// `e` and `sigma_02` are finite and positive; `n` is finite and greater than one;
/// `sigma` is finite and nonnegative. Units must be consistent.
///
/// # Usage
///
/// Call it to get `E_t` at a known stress `sigma`. It equals `e` at zero stress and falls as the
/// stress rises.
///
/// # Errors
///
/// Returns `InvalidInput` naming the first invalid argument, or `NotFinite`
/// when the denominator is not representable in the input type.
///
/// # Examples
///
/// ```
/// use ricemath_stability::johnson::tangent_modulus;
/// assert_eq!(tangent_modulus(200_000.0_f64, 250.0, 5.0, 0.0).unwrap(), 200_000.0);
/// ```
///
/// # See also
///
/// - [`tangent_modulus_stress`]: the buckling stress that uses this modulus.
///
/// # Arithmetic
/// Mixed evaluation: ordinary operations are evaluated in `T`; the power step uses f64 evaluation through `libm` and is converted to `T`, so the returned value is the last rounded result in `T`.
/// # Example in `f32`
/// ```
/// use ricemath_stability::johnson::tangent_modulus;
/// assert!(tangent_modulus(200_000.0_f32, 250.0, 10.0, 100.0).is_ok());
/// ```
pub fn tangent_modulus<T: Float>(e: T, sigma_02: T, n: T, sigma: T) -> Result<T, Error> {
    curve_inputs(e, sigma_02, n)?;
    check_nonnegative("sigma", sigma)?;
    if sigma == T::ZERO {
        return Ok(e);
    }
    let a = T::from_f64(0.002) * n;
    let denominator = finite(T::ONE + a * (e / sigma_02) * power(sigma / sigma_02, n - T::ONE))?;
    finite(e / denominator)
}

/// Unique tangent modulus buckling stress `sigma = pi^2 E_t(sigma) / lambda^2`.
///
/// `e` and `sigma_02` are finite and positive; `n` is finite and greater than one;
/// `slenderness` is finite and positive. The increasing root equation has one root.
///
/// # Usage
///
/// Call it for the inelastic buckling stress of a column with a Ramberg-Osgood material curve.
///
/// # Errors
///
/// Returns `InvalidInput` naming the first invalid argument, `NotFinite` for a
/// nonfinite target or upper bound, and `NotConverged` if bisection fails.
///
/// # Examples
///
/// ```
/// use ricemath_stability::johnson::tangent_modulus_stress;
/// let s = tangent_modulus_stress(200_000.0_f64, 250.0, 5.0, 100.0).unwrap();
/// assert!(s > 0.0 && s < ricemath_stability::euler_stress(200_000.0, 100.0).unwrap());
/// ```
///
/// # See also
///
/// - [`tangent_modulus`]: the modulus at a given stress.
/// - [`crate::euler_stress`]: the elastic limit of this stress.
///
/// # Arithmetic
/// Mixed evaluation: ordinary operations are evaluated in `T`; the power step uses f64 evaluation through `libm` and is converted to `T`, so the returned value is the last rounded result in `T`.
/// # Example in `f32`
/// ```
/// use ricemath_stability::johnson::tangent_modulus_stress;
/// assert!(tangent_modulus_stress(200_000.0_f32, 250.0, 10.0, 50.0).is_ok());
/// ```
pub fn tangent_modulus_stress<T: Float>(
    e: T,
    sigma_02: T,
    n: T,
    slenderness: T,
) -> Result<T, Error> {
    curve_inputs(e, sigma_02, n)?;
    check_positive("slenderness", slenderness)?;
    let a = T::from_f64(0.002) * n;
    let q = T::PI / slenderness;
    let target = finite(q * q)?;
    let hi = finite((target * e).min(sigma_02 * power(target / a, T::ONE / n)))?;
    crate::solve::bisect(
        |sigma| sigma / e + a * power(sigma / sigma_02, n) - target,
        T::ZERO,
        hi,
    )
}
