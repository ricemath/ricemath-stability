//! The secant formula of an eccentrically loaded elastic column, and its inverse: the average
//! stress at which the largest stress reaches the yield stress.
//!
//! Design point D7 (`PLAN.md`). A pinned column of effective length `L_eff` carries the load
//! `P` at the eccentricity `e_load` at both ends (single curvature). The largest compressive
//! stress, at mid-length, is
//!
//! ```text
//! sigma_max = sigma (1 + ecc sec(u)),  u = (lambda / 2) sqrt(sigma / E)
//! ```
//!
//! with `sigma = P / A`, `lambda = L_eff / r`, and the eccentricity ratio `ecc = e_load c / r^2`
//! (`c` the distance from the centroid to the extreme compressive fibre). `u = pi / 2` is the
//! Euler stress. The functions are unit-neutral.
//!
//! Operation order (the fixtures were measured with it):
//!
//! ```text
//! secant_max_stress:  u = slenderness * 0.5 * sqrt(sigma / e); c = cos(u)
//!     u >= pi / 2 or c <= 0: Err(InvalidInput "sigma")
//!     sigma * (1 + ecc / c)
//! secant_yield_stress:  q = pi / slenderness; se = q * q * e; hi = min(yield_stress, se)
//!     g(s) = (s - yield_stress) * cos(slenderness * 0.5 * sqrt(s / e)) + s * ecc
//!     g(hi) <= 0: hi;  else the root of g in [0, hi] by crate::solve::bisect
//! ```
//!
//! `g` is the secant relation multiplied by `cos(u) > 0`: it has no pole at the Euler stress.

use crate::error::{Error, check_nonnegative, check_positive, finite, invalid};
use crate::float::Float;
use crate::solve::bisect;

/// Tells you the largest stress in a column when the load does not push exactly on the centre line. Use it to see how much a small offset adds to the stress.
///
/// The largest compressive stress `sigma (1 + ecc sec(u))` of an eccentrically loaded pinned
/// column, `u = (lambda / 2) sqrt(sigma / E)`.
///
/// `sigma` is the average stress `P / A`, `e` the modulus of elasticity, `slenderness` the
/// ratio `L_eff / r`, and `ecc` the eccentricity ratio `e_load c / r^2`.
///
/// # Usage
///
/// Use for the largest compressive stress in an eccentrically loaded pinned column;
/// use [`secant_yield_stress`] to find the average stress that first reaches yield.
/// `sigma = P / A` is finite and nonnegative, strictly below the Euler stress;
/// `e` is the finite positive modulus, in the same stress units. The result uses those units.
/// `slenderness = L_eff / r` is finite and positive; `ecc = e_load c / r^2` is finite
/// and nonnegative. Both ratios are dimensionless; `ecc` is not a length.
/// Zero eccentricity is allowed, but does not remove the subcritical-load restriction.
/// Tested: load ratios through 0.9999, slenderness 10 to 400, and `ecc` from 0 to 2.
///
/// # Errors
///
/// `InvalidInput` `"sigma"` when `sigma` is not finite and >= 0, or when `sigma` is at or above
/// the Euler stress (`u >= pi / 2`); `"e"` or `"slenderness"` when the value is not finite
/// and > 0; `"ecc"` when `ecc` is not finite and >= 0; `NotFinite` when the result overflows.
///
/// # Examples
///
/// ```
/// use ricemath_stability::{euler_stress, secant_max_stress};
/// // With no eccentricity the largest stress is the average stress.
/// assert_eq!(secant_max_stress(100.0_f64, 200_000.0, 80.0, 0.0).unwrap(), 100.0);
/// // Near the Euler stress a small eccentricity gives a large stress.
/// let se = euler_stress(200_000.0_f64, 80.0).unwrap();
/// let s = secant_max_stress(0.99 * se, 200_000.0, 80.0, 0.01).unwrap();
/// assert!(s > 2.0 * se);
/// ```
///
/// # How it fits
///
/// The average stress must stay below the Euler stress of [`crate::euler_stress`]. [`secant_yield_stress`] is the reverse: it finds the average stress that brings the largest stress to the yield stress. Method: the secant formula for an [eccentric load](https://en.wikipedia.org/wiki/Buckling) on a pinned column.
///
/// # See also
///
/// - [`secant_yield_stress`]: inverse at first yield.
/// - [`crate::euler_stress`]: elastic upper load limit expressed as stress.
///
/// # Arithmetic
/// Caller-type arithmetic: every operation is evaluated in `T` (`f32` or `f64`); the returned value is the last rounded result and no wider type is used.
/// # Example in `f32`
/// ```
/// use ricemath_stability::secant_max_stress;
/// assert!(secant_max_stress(100.0_f32, 200_000.0, 50.0, 0.1).is_ok());
/// ```
pub fn secant_max_stress<T: Float>(sigma: T, e: T, slenderness: T, ecc: T) -> Result<T, Error> {
    check_nonnegative("sigma", sigma)?;
    check_positive("e", e)?;
    check_positive("slenderness", slenderness)?;
    check_nonnegative("ecc", ecc)?;
    let u = slenderness * T::HALF * (sigma / e).sqrt();
    let c = u.cos();
    if u >= T::FRAC_PI_2 || c <= T::ZERO {
        return Err(invalid("sigma", "must be less than the Euler stress"));
    }
    finite(sigma * (T::ONE + ecc / c))
}

/// Tells you the average stress at which an offset column first starts to yield (the material starts to deform for good). It is the reverse of `secant_max_stress`.
///
/// The average stress `sigma` at which the largest stress of the secant formula equals
/// `yield_stress`: the root of `sigma (1 + ecc sec(u)) = yield_stress` below the Euler stress.
///
/// # Usage
///
/// Use to find the average stress at which an eccentric pinned column first reaches
/// `yield_stress`; use [`secant_max_stress`] for the forward maximum-stress calculation.
/// `yield_stress` and `e` (modulus) must be finite and positive, in the same stress units;
/// the result uses those units. `slenderness = L_eff / r` and `ecc = e_load c / r^2`
/// are dimensionless, finite and strictly positive. Do not pass eccentricity as a length.
/// Unlike the forward function, this inverse excludes `ecc = 0`; its closed answer is
/// `min(yield_stress, Euler stress)`.
/// Tested: slenderness 10 to 400 and `ecc` from `1e-6` to 2.
///
/// # Errors
///
/// `InvalidInput` `"yield_stress"`, `"e"`, `"slenderness"` or `"ecc"` when the value is not
/// finite and > 0 (`ecc = 0` has the closed answer `min(yield_stress, Euler stress)`);
/// `NotConverged` when the root search has no bracket, encounters NaN, or exhausts
/// its steps; `NotFinite` when the computed root is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_stability::{secant_max_stress, secant_yield_stress};
/// let s = secant_yield_stress(250.0_f64, 200_000.0, 100.0, 0.25).unwrap();
/// let back = secant_max_stress(s, 200_000.0, 100.0, 0.25).unwrap();
/// assert!((back - 250.0).abs() < 1e-12);
/// ```
///
/// # How it fits
///
/// This is the reverse of [`secant_max_stress`]. Compare it with [`crate::johnson_stress`] and [`crate::rankine_stress`], which give a failure stress with no offset. Method: [bisection](https://en.wikipedia.org/wiki/Bisection_method) on the secant relation.
///
/// # See also
///
/// - [`secant_max_stress`]: forward maximum stress.
/// - [`crate::euler_stress`]: elastic upper load limit expressed as stress.
///
/// # Arithmetic
/// Caller-type arithmetic: every operation is evaluated in `T` (`f32` or `f64`); the returned value is the last rounded result and no wider type is used.
/// # Example in `f32`
/// ```
/// use ricemath_stability::secant_yield_stress;
/// assert!(secant_yield_stress(250.0_f32, 200_000.0, 50.0, 0.1).is_ok());
/// ```
pub fn secant_yield_stress<T: Float>(
    yield_stress: T,
    e: T,
    slenderness: T,
    ecc: T,
) -> Result<T, Error> {
    check_positive("yield_stress", yield_stress)?;
    check_positive("e", e)?;
    check_positive("slenderness", slenderness)?;
    check_positive("ecc", ecc)?;
    let q = T::PI / slenderness;
    let se = q * q * e;
    let hi = yield_stress.min(se);
    let h = slenderness * T::HALF;
    let g = |s: T| (s - yield_stress) * (h * (s / e).sqrt()).cos() + s * ecc;
    if g(hi) <= T::ZERO {
        return Ok(hi);
    }
    finite(bisect(g, T::ZERO, hi)?)
}

/// Largest compressive stress with unequal dimensionless end eccentricities.
///
/// # Usage
///
/// Pass finite `sigma >= 0` below Euler, positive modulus `e` and slenderness `L_eff/r`.
/// Dimensionless end ratios are eccentricity times extreme-fibre distance over radius squared,
/// with `|ecc_a| <= ecc_b`; negative `ecc_a` gives double curvature. Stress units agree.
/// Zero ends return `sigma`; equal ends preserve [`secant_max_stress`] bits.
///
/// # Errors
///
/// `InvalidInput` names any nonfinite or out-of-range argument (including `sigma` at Euler).
/// `NotFinite` means overflow.
///
/// # Examples
///
/// ```
/// use ricemath_stability::secant::secant_max_stress_unequal;
/// let s = secant_max_stress_unequal(100.0_f64, 200_000.0, 80.0, -0.3, 0.3).unwrap();
/// assert!((s - 130.0).abs() < 1e-12);
/// ```
///
/// # See also
///
/// [`secant_yield_stress_unequal`] inverts this relation at first yield.
///
/// # Arithmetic
/// Caller-type arithmetic: every operation is evaluated in `T` (`f32` or `f64`); the returned value is the last rounded result and no wider type is used.
/// # Example in `f32`
/// ```
/// use ricemath_stability::secant::secant_max_stress_unequal;
/// assert!(secant_max_stress_unequal(100.0_f32, 200_000.0, 80.0, -0.3, 0.3).is_ok());
/// ```
pub fn secant_max_stress_unequal<T: Float>(
    sigma: T,
    e: T,
    slenderness: T,
    ecc_a: T,
    ecc_b: T,
) -> Result<T, Error> {
    check_nonnegative("sigma", sigma)?;
    check_positive("e", e)?;
    check_positive("slenderness", slenderness)?;
    check_ends(ecc_a, ecc_b)?;
    if ecc_a == ecc_b {
        return secant_max_stress(sigma, e, slenderness, ecc_b);
    }
    let u = slenderness * T::HALF * (sigma / e).sqrt();
    let c = u.cos();
    if u >= T::FRAC_PI_2 || c <= T::ZERO {
        return Err(invalid("sigma", "must be less than the Euler stress"));
    }
    let sn = u.sin();
    let beta = ecc_a / ecc_b;
    let amp = if beta > c * c - sn * sn {
        // This hypot is the closed-form radicand without cancellation near beta=-1.
        ((T::ONE + beta) * sn).hypot((T::ONE - beta) * c) / (T::TWO * sn * c)
    } else {
        T::ONE
    };
    finite(sigma * (T::ONE + ecc_b * amp))
}

fn check_ends<T: Float>(a: T, b: T) -> Result<(), Error> {
    check_nonnegative("ecc_b", b)?;
    crate::error::check_finite("ecc_a", a)?;
    if a.abs() > b {
        return Err(invalid("ecc_a", "absolute value must not exceed ecc_b"));
    }
    Ok(())
}

/// Average stress at first yield for unequal end eccentricities, bounded by Euler.
///
/// # Usage
///
/// Pass finite positive `yield_stress`, modulus `e` and slenderness; stress units agree.
/// Finite dimensionless end ratios obey `|ecc_a| <= ecc_b`, with `ecc_b >= 0`.
/// Returns `[0, min(yield_stress, Euler stress)]`; zero or opposite ends can reach Euler first.
/// Equal positive ends preserve [`secant_yield_stress`] bits. The interior-maximum residual
/// is multiplied by `2 sin(u) cos(u)` for pole-free bisection.
///
/// # Errors
///
/// `InvalidInput` names any nonfinite input or an input outside the ranges above.
/// `NotConverged` means bisection failed; `NotFinite` means the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_stability::secant::secant_yield_stress_unequal;
/// let s = secant_yield_stress_unequal(250.0_f64, 200_000.0, 80.0, -1.0, 1.0).unwrap();
/// assert!((s - 125.0).abs() < 1e-12);
/// ```
///
/// # See also
///
/// [`secant_max_stress_unequal`] computes the forward largest stress.
///
/// # Arithmetic
/// Caller-type arithmetic: every operation is evaluated in `T` (`f32` or `f64`); the returned value is the last rounded result and no wider type is used.
/// # Example in `f32`
/// ```
/// use ricemath_stability::secant::secant_yield_stress_unequal;
/// assert!(secant_yield_stress_unequal(250.0_f32, 200_000.0, 80.0, -1.0, 1.0).is_ok());
/// ```
pub fn secant_yield_stress_unequal<T: Float>(
    yield_stress: T,
    e: T,
    slenderness: T,
    ecc_a: T,
    ecc_b: T,
) -> Result<T, Error> {
    check_positive("yield_stress", yield_stress)?;
    check_positive("e", e)?;
    check_positive("slenderness", slenderness)?;
    check_ends(ecc_a, ecc_b)?;
    if ecc_a == ecc_b && ecc_b > T::ZERO {
        return secant_yield_stress(yield_stress, e, slenderness, ecc_b);
    }
    let q = T::PI / slenderness;
    let hi = yield_stress.min(q * q * e);
    if ecc_b == T::ZERO || ecc_a == -ecc_b {
        return finite(hi.min(yield_stress / (T::ONE + ecc_b)));
    }
    let beta = ecc_a / ecc_b;
    let g = |s: T| {
        let u = slenderness * T::HALF * (s / e).sqrt();
        let sn = u.sin();
        let c = u.cos();
        if beta > c * c - sn * sn {
            (s - yield_stress) * (T::TWO * sn * c)
                + s * ecc_b * ((T::ONE + beta) * sn).hypot((T::ONE - beta) * c)
        } else {
            (s - yield_stress) + s * ecc_b
        }
    };
    if g(hi) <= T::ZERO {
        return finite(hi);
    }
    finite(bisect(g, T::ZERO, hi)?)
}

#[cfg(test)]
mod tests {
    use super::{secant_max_stress, secant_yield_stress};
    use crate::error::Error;

    #[test]
    fn inputs_are_checked() {
        assert!(matches!(
            secant_max_stress(-1.0_f64, 1.0, 1.0, 0.0),
            Err(Error::InvalidInput { name: "sigma", .. })
        ));
        assert!(matches!(
            secant_max_stress(1.0_f64, 1.0, 4.0, 0.1),
            Err(Error::InvalidInput { name: "sigma", .. })
        ));
        assert!(matches!(
            secant_max_stress(1.0_f32, 1.0, 1.0, f32::NAN),
            Err(Error::InvalidInput { name: "ecc", .. })
        ));
        assert!(matches!(
            secant_yield_stress(1.0_f64, 1.0, 1.0, 0.0),
            Err(Error::InvalidInput { name: "ecc", .. })
        ));
        assert!(matches!(
            secant_yield_stress(1.0_f64, 0.0, 1.0, 0.1),
            Err(Error::InvalidInput { name: "e", .. })
        ));
    }

    #[test]
    fn yield_stress_is_below_both_limits() {
        // Slender: the Euler stress (19.74) is below the yield stress.
        let s = secant_yield_stress(250.0_f64, 200_000.0, 316.0, 0.1).unwrap();
        assert!(s > 0.0 && s < 19.8);
        let s = secant_yield_stress(250.0_f32, 200_000.0, 20.0, 0.1).unwrap();
        assert!(s > 200.0 && s < 250.0);
    }
}
