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
/// # References
///
/// - Kind: textbook. Method: `docs/methods/secant.md#secant_max_stress`.
/// - Timoshenko and Gere (1961), Theory of Elastic Stability: formula; locator missing; not read.
/// - Young and Budynas (missing), Roark's Formulas for Stress and Strain: formula; locator missing; not read.
/// - Status: open gap, see docs/missing-citations.txt.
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
/// # References
///
/// - Kind: textbook. Method: `docs/methods/secant.md#secant_yield_stress`.
/// - Timoshenko and Gere (1961), Theory of Elastic Stability: formula; locator missing; not read.
/// - Young and Budynas (missing), Roark's Formulas for Stress and Strain: formula; locator missing; not read.
/// - Status: open gap, see docs/missing-citations.txt.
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
/// # References
///
/// - Kind: textbook. Method: `docs/methods/secant.md#secant_max_stress_unequal`.
/// - Timoshenko and Gere (1961), Theory of Elastic Stability: formula; locator missing; not read.
/// - Status: open gap, see docs/missing-citations.txt.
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
/// # References
///
/// - Kind: textbook. Method: `docs/methods/secant.md#secant_yield_stress_unequal`.
/// - Timoshenko and Gere (1961), Theory of Elastic Stability: formula; locator missing; not read.
/// - Status: open gap, see docs/missing-citations.txt.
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

use crate::uncertain::{
    Covariance, Measured, Propagated, Unavailable, Uncertain, UncertainError, Warning, warning,
};

fn no_slope() -> UncertainError {
    UncertainError::Unavailable(Unavailable {
        reason: "the root has no finite single slope",
    })
}

/// Names the first input whose two-standard-deviation interval reaches its lower limit.
/// `low` is 1 for "must be positive", 2 for "must not be negative" and 0 for no lower limit.
fn range_warning<const N: usize>(
    values: [f64; N],
    deviations: [f64; N],
    names: [&'static str; N],
    low: [u8; N],
) -> Option<Warning> {
    values
        .iter()
        .zip(deviations)
        .zip(names)
        .zip(low)
        .find_map(|(((&v, u), input), kind)| {
            let edge = v - 2.0 * u;
            let hit = match kind {
                1 => edge <= 0.0,
                2 => edge < 0.0,
                _ => false,
            };
            (u > 0.0 && hit).then(|| warning(input))
        })
}

/// The Euler-stress limit of `sigma`: its upper interval end reaches `u = pi / 2`.
fn sigma_upper_warning(sigma: f64, e: f64, slenderness: f64, sd: f64) -> Option<Warning> {
    let top = slenderness * 0.5 * Float::sqrt((sigma + 2.0 * sd) / e);
    (sd > 0.0 && top >= <f64 as Float>::FRAC_PI_2).then(|| warning("sigma"))
}

/// The ends-eccentricity limits: `|ecc_a| <= ecc_b`.
fn ends_warning(a: f64, b: f64, ua: f64, ub: f64) -> Option<Warning> {
    if ua > 0.0 && a.abs() + 2.0 * ua > b {
        Some(warning("ecc_a"))
    } else if ub > 0.0 && b - 2.0 * ub < a.abs() {
        Some(warning("ecc_b"))
    } else {
        None
    }
}

fn secant_max_stress_uncertainty<T: Float>(
    values: [T; 4],
    deviations: [T; 4],
    correlation: Option<[[T; 4]; 4]>,
    full_gradient: bool,
) -> Result<Propagated<T, 4>, UncertainError> {
    let names = ["sigma", "e", "slenderness", "ecc"];
    let covariance = Covariance::new(deviations, correlation, names)?;
    let [sigma, e, slenderness, ecc] = values;
    let value = secant_max_stress(sigma, e, slenderness, ecc)?;
    let v = values.map(Float::to_f64);
    let d = deviations.map(Float::to_f64);
    let [sg, ev, l, ec] = v;
    let u = l * 0.5 * Float::sqrt(sg / ev);
    let c = Float::cos(u);
    let k = ec * Float::sin(u) * u / (c * c);
    let gradient = [
        1.0 + ec / c + 0.5 * k,
        -0.5 * sg * k / ev,
        sg * k / l,
        sg / c,
    ];
    let warn =
        sigma_upper_warning(sg, ev, l, d[0]).or_else(|| range_warning(v, d, names, [2, 1, 1, 2]));
    covariance.finish(value, gradient, warn, full_gradient)
}

/// First-order uncertainty for [`secant_max_stress`].
///
/// # Usage
/// Inputs follow the plain argument order and use the same units and nominal domain.
/// A two-standard-deviation interval reaching a limit of an input warns with the input name.
/// # Errors
/// Plain input errors, invalid standard deviations/correlations, or a nonfinite derivative.
/// # References
///
/// Same method as `secant_max_stress`; see its References.
///
/// # Arithmetic
/// Nominal caller-type arithmetic preserves the plain bits; derivatives and covariance
/// use f64 evaluation and return the final rounded result in `T`.
/// # See also
/// - [`secant_max_stress`]: the plain call.
/// # Examples
/// ```
/// use ricemath_stability::{secant::secant_max_stress_u, uncertain::Measured};
/// assert!(secant_max_stress_u(Measured::exact(0.5_f32), Measured::exact(200.0_f32), Measured::exact(2.0_f32), Measured::exact(0.1_f32)).is_ok());
/// ```
pub fn secant_max_stress_u<T: Float>(
    sigma: Measured<T>,
    e: Measured<T>,
    slenderness: Measured<T>,
    ecc: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    secant_max_stress_uncertainty(
        [sigma.value(), e.value(), slenderness.value(), ecc.value()],
        [
            sigma.std_dev(),
            e.std_dev(),
            slenderness.std_dev(),
            ecc.std_dev(),
        ],
        None,
        false,
    )
    .map(|p| p.output)
}

/// First-order uncertainty for [`secant_max_stress`] with the full gradient.
///
/// # Usage
/// Inputs follow the plain argument order and use the same units and nominal domain.
/// A two-standard-deviation interval reaching a limit of an input warns with the input name.
/// # Errors
/// Plain input errors, invalid standard deviations/correlations, or a nonfinite derivative.
/// # References
///
/// Same method as `secant_max_stress`; see its References.
///
/// # Arithmetic
/// Nominal caller-type arithmetic preserves the plain bits; derivatives and covariance
/// use f64 evaluation and return the final rounded result in `T`.
/// # See also
/// - [`secant_max_stress`]: the plain call.
/// # Examples
/// ```
/// use ricemath_stability::secant::secant_max_stress_propagate;
/// assert!(secant_max_stress_propagate([0.5_f32, 200.0_f32, 2.0_f32, 0.1_f32], [0.0_f32; 4], None).is_ok());
/// ```
pub fn secant_max_stress_propagate<T: Float>(
    values: [T; 4],
    deviations: [T; 4],
    correlation: Option<[[T; 4]; 4]>,
) -> Result<Propagated<T, 4>, UncertainError> {
    secant_max_stress_uncertainty(values, deviations, correlation, true)
}
fn secant_yield_stress_uncertainty<T: Float>(
    values: [T; 4],
    deviations: [T; 4],
    correlation: Option<[[T; 4]; 4]>,
    full_gradient: bool,
) -> Result<Propagated<T, 4>, UncertainError> {
    let names = ["yield_stress", "e", "slenderness", "ecc"];
    let covariance = Covariance::new(deviations, correlation, names)?;
    let [y, e, slenderness, ecc] = values;
    let value = secant_yield_stress(y, e, slenderness, ecc)?;
    let v = values.map(Float::to_f64);
    let d = deviations.map(Float::to_f64);
    let [yv, ev, l, ec] = v;
    // The solution s of g(s) = (s - y) cos(u) + s ecc = 0 has the implicit slope -g_p / g_s.
    let s = secant_yield_stress(yv, ev, l, ec)?;
    let u = l * 0.5 * Float::sqrt(s / ev);
    let (c, sn) = (Float::cos(u), Float::sin(u));
    let gs = c + (yv - s) * sn * u / (2.0 * s) + ec;
    if !(gs > 0.0 && gs.is_finite()) {
        return Err(no_slope());
    }
    let common = (s - yv) * sn * u;
    let gradient = [c / gs, -common / (2.0 * ev) / gs, common / l / gs, -s / gs];
    let warn = range_warning(v, d, names, [1, 1, 1, 1]);
    covariance.finish(value, gradient, warn, full_gradient)
}

/// First-order uncertainty for [`secant_yield_stress`].
///
/// # Usage
/// Inputs follow the plain argument order and use the same units and nominal domain.
/// A two-standard-deviation interval reaching a limit of an input warns with the input name.
/// # Errors
/// Plain input errors, invalid standard deviations/correlations, or a nonfinite derivative.
/// # References
///
/// Same method as `secant_yield_stress`; see its References.
///
/// # Arithmetic
/// Nominal caller-type arithmetic preserves the plain bits; derivatives and covariance
/// use f64 evaluation and return the final rounded result in `T`.
/// # See also
/// - [`secant_yield_stress`]: the plain call.
/// # Examples
/// ```
/// use ricemath_stability::{secant::secant_yield_stress_u, uncertain::Measured};
/// assert!(secant_yield_stress_u(Measured::exact(250.0_f32), Measured::exact(200000.0_f32), Measured::exact(100.0_f32), Measured::exact(0.1_f32)).is_ok());
/// ```
pub fn secant_yield_stress_u<T: Float>(
    yield_stress: Measured<T>,
    e: Measured<T>,
    slenderness: Measured<T>,
    ecc: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    secant_yield_stress_uncertainty(
        [
            yield_stress.value(),
            e.value(),
            slenderness.value(),
            ecc.value(),
        ],
        [
            yield_stress.std_dev(),
            e.std_dev(),
            slenderness.std_dev(),
            ecc.std_dev(),
        ],
        None,
        false,
    )
    .map(|p| p.output)
}

/// First-order uncertainty for [`secant_yield_stress`] with the full gradient.
///
/// # Usage
/// Inputs follow the plain argument order and use the same units and nominal domain.
/// A two-standard-deviation interval reaching a limit of an input warns with the input name.
/// # Errors
/// Plain input errors, invalid standard deviations/correlations, or a nonfinite derivative.
/// # References
///
/// Same method as `secant_yield_stress`; see its References.
///
/// # Arithmetic
/// Nominal caller-type arithmetic preserves the plain bits; derivatives and covariance
/// use f64 evaluation and return the final rounded result in `T`.
/// # See also
/// - [`secant_yield_stress`]: the plain call.
/// # Examples
/// ```
/// use ricemath_stability::secant::secant_yield_stress_propagate;
/// assert!(secant_yield_stress_propagate([250.0_f32, 200000.0_f32, 100.0_f32, 0.1_f32], [0.0_f32; 4], None).is_ok());
/// ```
pub fn secant_yield_stress_propagate<T: Float>(
    values: [T; 4],
    deviations: [T; 4],
    correlation: Option<[[T; 4]; 4]>,
) -> Result<Propagated<T, 4>, UncertainError> {
    secant_yield_stress_uncertainty(values, deviations, correlation, true)
}
/// Amplification `A(u, beta)` of the unequal-ends secant formula and its slopes in `u` and `beta`.
/// The two branches meet with the same value and zero slope at `beta = cos(2u)`.
fn amplification(u: f64, beta: f64) -> (f64, f64, f64) {
    let (c, sn) = (Float::cos(u), Float::sin(u));
    let cc = c * c - sn * sn;
    if beta > cc {
        let d = 2.0 * sn * c;
        let h = Float::hypot((1.0 + beta) * sn, (1.0 - beta) * c);
        let h_u = 2.0 * beta * d / h;
        (
            h / d,
            h_u / d - 2.0 * h * cc / (d * d),
            (beta - cc) / (h * d),
        )
    } else {
        (1.0, 0.0, 0.0)
    }
}

fn secant_max_stress_unequal_uncertainty<T: Float>(
    values: [T; 5],
    deviations: [T; 5],
    correlation: Option<[[T; 5]; 5]>,
    full_gradient: bool,
) -> Result<Propagated<T, 5>, UncertainError> {
    let names = ["sigma", "e", "slenderness", "ecc_a", "ecc_b"];
    let covariance = Covariance::new(deviations, correlation, names)?;
    let [sigma, e, slenderness, ecc_a, ecc_b] = values;
    let value = secant_max_stress_unequal(sigma, e, slenderness, ecc_a, ecc_b)?;
    let v = values.map(Float::to_f64);
    let d = deviations.map(Float::to_f64);
    let [sg, ev, l, a, b] = v;
    let u = l * 0.5 * Float::sqrt(sg / ev);
    let beta = if b > 0.0 { a / b } else { 0.0 };
    let (amp, amp_u, amp_b) = amplification(u, beta);
    let gradient = [
        1.0 + b * amp + 0.5 * b * amp_u * u,
        -0.5 * sg * b * amp_u * u / ev,
        sg * b * amp_u * u / l,
        if b > 0.0 { sg * amp_b } else { 0.0 },
        sg * (amp - beta * amp_b),
    ];
    let warn = sigma_upper_warning(sg, ev, l, d[0])
        .or_else(|| range_warning(v, d, names, [2, 1, 1, 0, 0]))
        .or_else(|| ends_warning(a, b, d[3], d[4]));
    covariance.finish(value, gradient, warn, full_gradient)
}

/// First-order uncertainty for [`secant_max_stress_unequal`].
///
/// # Usage
/// Inputs follow the plain argument order and use the same units and nominal domain.
/// A two-standard-deviation interval reaching a limit of an input warns with the input name. The ends limit `|ecc_a| <= ecc_b` also warns.
/// # Errors
/// Plain input errors, invalid standard deviations/correlations, or a nonfinite derivative.
/// # References
///
/// Same method as `secant_max_stress_unequal`; see its References.
///
/// # Arithmetic
/// Nominal caller-type arithmetic preserves the plain bits; derivatives and covariance
/// use f64 evaluation and return the final rounded result in `T`.
/// # See also
/// - [`secant_max_stress_unequal`]: the plain call.
/// # Examples
/// ```
/// use ricemath_stability::{secant::secant_max_stress_unequal_u, uncertain::Measured};
/// assert!(secant_max_stress_unequal_u(Measured::exact(100.0_f32), Measured::exact(200000.0_f32), Measured::exact(50.0_f32), Measured::exact(0.1_f32), Measured::exact(0.2_f32)).is_ok());
/// ```
pub fn secant_max_stress_unequal_u<T: Float>(
    sigma: Measured<T>,
    e: Measured<T>,
    slenderness: Measured<T>,
    ecc_a: Measured<T>,
    ecc_b: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    secant_max_stress_unequal_uncertainty(
        [
            sigma.value(),
            e.value(),
            slenderness.value(),
            ecc_a.value(),
            ecc_b.value(),
        ],
        [
            sigma.std_dev(),
            e.std_dev(),
            slenderness.std_dev(),
            ecc_a.std_dev(),
            ecc_b.std_dev(),
        ],
        None,
        false,
    )
    .map(|p| p.output)
}

/// First-order uncertainty for [`secant_max_stress_unequal`] with the full gradient.
///
/// # Usage
/// Inputs follow the plain argument order and use the same units and nominal domain.
/// A two-standard-deviation interval reaching a limit of an input warns with the input name. The ends limit `|ecc_a| <= ecc_b` also warns.
/// # Errors
/// Plain input errors, invalid standard deviations/correlations, or a nonfinite derivative.
/// # References
///
/// Same method as `secant_max_stress_unequal`; see its References.
///
/// # Arithmetic
/// Nominal caller-type arithmetic preserves the plain bits; derivatives and covariance
/// use f64 evaluation and return the final rounded result in `T`.
/// # See also
/// - [`secant_max_stress_unequal`]: the plain call.
/// # Examples
/// ```
/// use ricemath_stability::secant::secant_max_stress_unequal_propagate;
/// assert!(secant_max_stress_unequal_propagate([100.0_f32, 200000.0_f32, 50.0_f32, 0.1_f32, 0.2_f32], [0.0_f32; 5], None).is_ok());
/// ```
pub fn secant_max_stress_unequal_propagate<T: Float>(
    values: [T; 5],
    deviations: [T; 5],
    correlation: Option<[[T; 5]; 5]>,
) -> Result<Propagated<T, 5>, UncertainError> {
    secant_max_stress_unequal_uncertainty(values, deviations, correlation, true)
}
fn secant_yield_stress_unequal_uncertainty<T: Float>(
    values: [T; 5],
    deviations: [T; 5],
    correlation: Option<[[T; 5]; 5]>,
    full_gradient: bool,
) -> Result<Propagated<T, 5>, UncertainError> {
    let names = ["yield_stress", "e", "slenderness", "ecc_a", "ecc_b"];
    let covariance = Covariance::new(deviations, correlation, names)?;
    let [y, e, slenderness, ecc_a, ecc_b] = values;
    let value = secant_yield_stress_unequal(y, e, slenderness, ecc_a, ecc_b)?;
    let v = values.map(Float::to_f64);
    let d = deviations.map(Float::to_f64);
    let [yv, ev, l, a, b] = v;
    let mut warn =
        range_warning(v, d, names, [1, 1, 1, 0, 0]).or_else(|| ends_warning(a, b, d[3], d[4]));
    let pi2 = <f64 as Float>::PI * <f64 as Float>::PI;
    if b == 0.0 || a + b == 0.0 {
        // The plain call returns min(Euler stress, y / (1 + b)): a corner where they meet.
        // The value is continuous there, so the step is 0 and the larger side gives std_dev.
        let (va, vb) = (yv / (1.0 + b), pi2 * ev / (l * l));
        let ga = [
            1.0 / (1.0 + b),
            0.0,
            0.0,
            0.0,
            -yv / ((1.0 + b) * (1.0 + b)),
        ];
        let gb = [0.0, pi2 / (l * l), -2.0 * vb / l, 0.0, 0.0];
        let gq = [-ga[0], gb[1], gb[2], 0.0, -ga[4]];
        let gap = vb - va;
        let sdq = covariance.deviation(gq);
        let mut gradient = if gap < 0.0 { gb } else { ga };
        if sdq > 0.0 && gap.abs() <= 2.0 * sdq {
            gradient = if covariance.deviation(gb) > covariance.deviation(ga) {
                gb
            } else {
                ga
            };
            let mut top = (0.0, names[0]);
            for ((g, u), name) in gq.iter().zip(d).zip(names) {
                if (g * u).abs() > top.0 {
                    top = ((g * u).abs(), name);
                }
            }
            warn = Some(warning(top.1));
        }
        return covariance.finish(value, gradient, warn, full_gradient);
    }
    // Implicit slope of the root s of g(s) = (s - y) F + s ecc_b H = 0.
    let s = secant_yield_stress_unequal(yv, ev, l, a, b)?;
    let u = l * 0.5 * Float::sqrt(s / ev);
    let beta = a / b;
    let (c, sn) = (Float::cos(u), Float::sin(u));
    let cc = c * c - sn * sn;
    let (f, f_u, h, h_u, h_b) = if beta > cc {
        let h = Float::hypot((1.0 + beta) * sn, (1.0 - beta) * c);
        let dd = 2.0 * sn * c;
        (dd, 2.0 * cc, h, 2.0 * beta * dd / h, (beta - cc) / h)
    } else {
        (1.0, 0.0, 1.0, 0.0, 0.0)
    };
    let u_s = u / (2.0 * s);
    let bracket = (s - yv) * f_u + s * b * h_u;
    let gs = f + (s - yv) * f_u * u_s + b * h + s * b * h_u * u_s;
    if !(gs > 0.0 && gs.is_finite()) {
        return Err(no_slope());
    }
    let gradient = [
        f / gs,
        bracket * u / (2.0 * ev) / gs,
        -bracket * u / l / gs,
        -s * h_b / gs,
        -s * (h - beta * h_b) / gs,
    ];
    covariance.finish(value, gradient, warn, full_gradient)
}

/// First-order uncertainty for [`secant_yield_stress_unequal`].
///
/// # Usage
/// Inputs follow the plain argument order and use the same units and nominal domain.
/// A two-standard-deviation interval reaching a limit of an input warns with the input name. The ends limit `|ecc_a| <= ecc_b` also warns, and a corner of the Euler-stress limit warns.
/// # Errors
/// Plain input errors, invalid standard deviations/correlations, or a nonfinite derivative.
/// # References
///
/// Same method as `secant_yield_stress_unequal`; see its References.
///
/// # Arithmetic
/// Nominal caller-type arithmetic preserves the plain bits; derivatives and covariance
/// use f64 evaluation and return the final rounded result in `T`.
/// # See also
/// - [`secant_yield_stress_unequal`]: the plain call.
/// # Examples
/// ```
/// use ricemath_stability::{secant::secant_yield_stress_unequal_u, uncertain::Measured};
/// assert!(secant_yield_stress_unequal_u(Measured::exact(250.0_f32), Measured::exact(200000.0_f32), Measured::exact(50.0_f32), Measured::exact(0.1_f32), Measured::exact(0.2_f32)).is_ok());
/// ```
pub fn secant_yield_stress_unequal_u<T: Float>(
    yield_stress: Measured<T>,
    e: Measured<T>,
    slenderness: Measured<T>,
    ecc_a: Measured<T>,
    ecc_b: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    secant_yield_stress_unequal_uncertainty(
        [
            yield_stress.value(),
            e.value(),
            slenderness.value(),
            ecc_a.value(),
            ecc_b.value(),
        ],
        [
            yield_stress.std_dev(),
            e.std_dev(),
            slenderness.std_dev(),
            ecc_a.std_dev(),
            ecc_b.std_dev(),
        ],
        None,
        false,
    )
    .map(|p| p.output)
}

/// First-order uncertainty for [`secant_yield_stress_unequal`] with the full gradient.
///
/// # Usage
/// Inputs follow the plain argument order and use the same units and nominal domain.
/// A two-standard-deviation interval reaching a limit of an input warns with the input name. The ends limit `|ecc_a| <= ecc_b` also warns, and a corner of the Euler-stress limit warns.
/// # Errors
/// Plain input errors, invalid standard deviations/correlations, or a nonfinite derivative.
/// # References
///
/// Same method as `secant_yield_stress_unequal`; see its References.
///
/// # Arithmetic
/// Nominal caller-type arithmetic preserves the plain bits; derivatives and covariance
/// use f64 evaluation and return the final rounded result in `T`.
/// # See also
/// - [`secant_yield_stress_unequal`]: the plain call.
/// # Examples
/// ```
/// use ricemath_stability::secant::secant_yield_stress_unequal_propagate;
/// assert!(secant_yield_stress_unequal_propagate([250.0_f32, 200000.0_f32, 50.0_f32, 0.1_f32, 0.2_f32], [0.0_f32; 5], None).is_ok());
/// ```
pub fn secant_yield_stress_unequal_propagate<T: Float>(
    values: [T; 5],
    deviations: [T; 5],
    correlation: Option<[[T; 5]; 5]>,
) -> Result<Propagated<T, 5>, UncertainError> {
    secant_yield_stress_unequal_uncertainty(values, deviations, correlation, true)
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
