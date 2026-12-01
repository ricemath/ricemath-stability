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

use crate::error::{Error, check_nonnegative, check_positive, finite};
use crate::float::Float;

/// The slenderness `lambda_t = pi sqrt(2 E / sy)` where the Johnson parabola meets the Euler
/// curve.
///
/// At this slenderness both formulas give `sy / 2` and the same slope. `yield_stress` is the
/// yield stress `sy` and `e` the modulus of elasticity. The value is
/// `pi * sqrt(2 * e) / sqrt(yield_stress)`, so `2 * e / yield_stress` is not formed.
///
/// Inputs: `yield_stress` finite and > 0, then `e` finite and > 0.
///
/// # Errors
///
/// `InvalidInput` `"yield_stress"` or `"e"` when the value is not finite and > 0; `NotFinite`
/// when `lambda_t` overflows the type.
///
/// # Example
///
/// ```
/// use ricemath_stability::johnson::{johnson_stress, johnson_transition};
/// let sy = 250.0_f64;
/// let lt = johnson_transition(sy, 200_000.0).unwrap();
/// let s = johnson_stress(sy, 200_000.0, lt).unwrap();
/// assert!((s - sy / 2.0).abs() <= 8.0 * f64::EPSILON * sy);
/// ```
pub fn johnson_transition<T: Float>(yield_stress: T, e: T) -> Result<T, Error> {
    check_positive("yield_stress", yield_stress)?;
    check_positive("e", e)?;
    finite(T::PI * (T::TWO * e).sqrt() / yield_stress.sqrt())
}

/// The Johnson compressive stress: the parabola `sy (1 - (lambda / lambda_t)^2 / 2)` up to
/// `lambda_t`, and the Euler stress `pi^2 E / lambda^2` above it.
///
/// `yield_stress` is `sy`, `e` the modulus, `slenderness` the ratio `lambda = L_eff / r`.
/// At zero slenderness the stress is `yield_stress`. At `lambda_t` the stress is `sy / 2`.
///
/// Inputs, in order: `yield_stress` finite and > 0, `e` finite and > 0, `slenderness` finite
/// and >= 0.
///
/// # Errors
///
/// `InvalidInput` `"yield_stress"`, `"e"` or `"slenderness"` when the value breaks the rule
/// above; `NotFinite` when the transition slenderness or the stress overflows the type.
///
/// # Example
///
/// ```
/// use ricemath_stability::johnson::johnson_stress;
/// assert_eq!(johnson_stress(250.0_f64, 200_000.0, 0.0).unwrap(), 250.0);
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
/// # Errors
///
/// `InvalidInput` `"yield_stress"`, `"e"` or `"slenderness"` when the value breaks the rule
/// above; `NotFinite` when the stress overflows the type.
///
/// # Example
///
/// ```
/// use ricemath_stability::euler_stress;
/// use ricemath_stability::johnson::rankine_stress;
/// let s = rankine_stress(250.0_f64, 200_000.0, 100.0).unwrap();
/// let se = euler_stress(200_000.0_f64, 100.0).unwrap();
/// assert!(s < 250.0 && s < se);
/// ```
pub fn rankine_stress<T: Float>(yield_stress: T, e: T, slenderness: T) -> Result<T, Error> {
    check_positive("yield_stress", yield_stress)?;
    check_positive("e", e)?;
    check_nonnegative("slenderness", slenderness)?;
    let q = slenderness / T::PI;
    finite(yield_stress / (T::ONE + yield_stress / e * q * q))
}
