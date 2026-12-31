//! Moment and mid-span deflection amplification of elastic pinned and fixed-ended beam-columns:
//! ratios of responses with the axial load to their values without it.
//!
//! The spec file holds the formulas, input rules, citations and validation routes.
//! Public signatures:
//!
//! ```text
//! pub fn amplification_uniform_load<T: Float>(p: T) -> Result<T, Error>
//! pub fn amplification_point_load<T: Float>(p: T) -> Result<T, Error>
//! pub fn amplification_end_moments<T: Float>(p: T, beta: T) -> Result<T, Error>
//! ```
//!
//! `p = P / P_e` is the axial load over the Euler load of the pinned member, and
//! `u = (pi / 2) sqrt(p)` (`k L = 2 u`). The exact amplifications are: a uniform load,
//! `2 (sec u - 1) / u^2`; a point load at mid-span, `tan u / u`; end moments `M_A = beta M_B`
//! (`|M_B|` the larger), `sqrt(beta^2 - 2 beta cos 2u + 1) / sin 2u` when the largest moment is
//! inside the span (`beta > cos 2u`), else 1. Stable forms (no cancellation near `p = 0`):
//! `2 (sec u - 1) / u^2 = (sin(u/2) / (u/2))^2 / cos u` and
//! `beta^2 - 2 beta cos 2u + 1 = (1 - beta)^2 + 4 beta sin^2 u`, `sin 2u = 2 sin u cos u`.
//! Method (this order; the fixtures were measured with it):
//!
//! ```text
//! u = pi/2 * sqrt(p)
//! amplification_uniform_load: h = u * 0.5;  s = sin(h) / h for h > 0, else 1;  s * s / cos(u)
//! amplification_point_load:   u > 0: tan(u) / u;  else 1
//! amplification_end_moments:  beta > cos(2 * u):
//!         sn = sin(u);  sqrt((1 - beta) * (1 - beta) + 4 * beta * (sn * sn)) / (2 * sn * cos(u))
//!     else 1
//! ```
//!
//! Inputs, in this order: `p` finite, >= 0 and < 1 (`InvalidInput` `"p"`); `beta`
//! finite, >= -1 and <= 1 (`"beta"`). A result that is not finite gives `NotFinite`.
//!
//! Fixture rows: `args` = `p` (and `beta`), `index` 0.
//!
//! Use the crate-internal helpers `crate::error::{invalid, check_finite, check_positive,
//! check_nonnegative, finite}` for the input checks and the result check (`finite` gives
//! `NotFinite` for a result that overflows the type), and `crate::solve::bisect` for a root
//! search. No slice indexing in `src/` (the lint `indexing_slicing` is an error).

use crate::error::{Error, check_finite, check_nonnegative, finite, invalid};
use crate::float::Float;

/// Tells you by how much a compression force makes the bending of a column grow, when the sideways load is spread along the column.
///
/// Exact uniform-load amplification `2 (sec(u) - 1) / u^2`, with
/// `u = (pi / 2) sqrt(p)` and limit 1 at zero load.
///
/// `p = P / P_e` must be finite and in `[0, 1)`. The stable evaluation is
/// `(sin(u/2) / (u/2))^2 / cos(u)`.
///
/// The input load ratio and returned amplification are dimensionless. Trigonometric arguments use radians.
///
/// # Usage
///
/// Use for the moment amplification of a pinned elastic member under uniform
/// transverse load. Use [`amplification_point_load`] for a mid-span point load instead.
/// `p = P / P_e` and the result are dimensionless; `p` must be finite in `[0, 1)`.
/// The tested load ratios run from 0 to 0.999. Zero returns 1.
/// Pass the load ratio, not the axial force; the Euler limit `p = 1` is excluded.
///
/// # Errors
///
/// Returns `InvalidInput` with name `"p"` for a nonfinite or out-of-range load ratio,
/// and `NotFinite` if the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_stability::amplification_uniform_load;
/// assert_eq!(amplification_uniform_load(0.0_f64).unwrap(), 1.0);
/// assert!(amplification_uniform_load(0.5_f64).unwrap() > 1.0);
/// ```
///
/// # How it fits
///
/// Get the Euler load from [`crate::euler_load`] and divide the axial force by it to get `p`. For other load patterns use [`amplification_point_load`] or [`amplification_end_moments`]. Related: the [P-delta effect](https://en.wikipedia.org/wiki/P-delta_effect).
///
/// # See also
///
/// - [`amplification_point_load`]: mid-span point loading.
/// - [`amplification_end_moments`]: end-moment loading.
///
/// # References
///
/// - Kind: derived. Method: `docs/methods/beamcolumn.md#amplification_uniform_load`.
/// - Timoshenko and Gere (1961), Theory of Elastic Stability: see-also; locator missing; not read.
/// - Status: complete.
///
/// # Arithmetic
/// Caller-type arithmetic: every operation is evaluated in `T` (`f32` or `f64`); the returned value is the last rounded result and no wider type is used.
/// # Example in `f32`
/// ```
/// use ricemath_stability::beamcolumn::amplification_uniform_load;
/// assert!(amplification_uniform_load(0.25_f32).is_ok());
/// ```
pub fn amplification_uniform_load<T: Float>(p: T) -> Result<T, Error> {
    check_p(p)?;
    let u = T::FRAC_PI_2 * p.sqrt();
    let h = u * T::HALF;
    let s = if h > T::ZERO { h.sin() / h } else { T::ONE };
    finite(s * s / u.cos())
}

/// Tells you by how much a compression force makes the bending of a column grow, when one sideways load acts at mid-span.
///
/// Exact amplification `tan(u) / u` for a point load at mid-span, with
/// `u = (pi / 2) sqrt(p)` and limit 1 at zero load.
///
/// `p = P / P_e` must be finite and in `[0, 1)`.
///
/// The input load ratio and returned amplification are dimensionless. Trigonometric arguments use radians.
///
/// # Usage
///
/// Use for the moment amplification of a pinned elastic member with a point load
/// at mid-span. Use [`amplification_uniform_load`] for a uniform transverse load.
/// `p = P / P_e` and the result are dimensionless; `p` must be finite in `[0, 1)`.
/// The tested load ratios run from 0 to 0.999. Zero returns 1.
/// Do not pass an axial force as `p` or include the Euler limit `p = 1`.
///
/// # Errors
///
/// Returns `InvalidInput` with name `"p"` for a nonfinite or out-of-range load ratio,
/// and `NotFinite` if the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_stability::amplification_point_load;
/// assert_eq!(amplification_point_load(0.0_f64).unwrap(), 1.0);
/// assert!(amplification_point_load(0.5_f64).unwrap() > 1.0);
/// ```
///
/// # How it fits
///
/// Get the Euler load from [`crate::euler_load`] and divide the axial force by it to get `p`. For other load patterns use [`amplification_uniform_load`] or [`amplification_end_moments`]. Related: the [P-delta effect](https://en.wikipedia.org/wiki/P-delta_effect).
///
/// # See also
///
/// - [`amplification_uniform_load`]: uniform transverse loading.
/// - [`amplification_end_moments`]: end-moment loading.
///
/// # References
///
/// - Kind: derived. Method: `docs/methods/beamcolumn.md#amplification_point_load`.
/// - Timoshenko and Gere (1961), Theory of Elastic Stability: see-also; locator missing; not read.
/// - Status: complete.
///
/// # Arithmetic
/// Caller-type arithmetic: every operation is evaluated in `T` (`f32` or `f64`); the returned value is the last rounded result and no wider type is used.
/// # Example in `f32`
/// ```
/// use ricemath_stability::beamcolumn::amplification_point_load;
/// assert!(amplification_point_load(0.25_f32).is_ok());
/// ```
pub fn amplification_point_load<T: Float>(p: T) -> Result<T, Error> {
    check_p(p)?;
    let u = T::FRAC_PI_2 * p.sqrt();
    finite(if u > T::ZERO { u.tan() / u } else { T::ONE })
}

/// Tells you by how much a compression force makes the bending of a column grow, when moments act at the two ends.
///
/// Exact amplification under end moments `M_A = beta M_B`, with `|M_B|` larger.
///
/// For `u = (pi / 2) sqrt(p)`, the result is
/// `sqrt((1 - beta)^2 + 4 beta sin^2(u)) / (2 sin(u) cos(u))` when
/// `beta > cos(2u)` (an interior maximum), and 1 otherwise.
/// `p = P / P_e` must be finite in `[0, 1)`; `beta` must be finite in `[-1, 1]`.
/// Inputs are checked in that order.
///
/// The input load ratio and returned amplification are dimensionless. Trigonometric arguments use radians.
///
/// # Usage
///
/// Use for a pinned elastic member loaded by end moments; use
/// [`amplification_uniform_load`] for uniform transverse loading instead.
/// `p = P / P_e` must be finite in `[0, 1)` (0 to 0.999 tested).
/// `beta = M_A / M_B` must be finite in `[-1, 1]`, with `|M_B|` the larger moment.
/// Both inputs and the returned amplification are dimensionless.
/// Keep the sign of `beta`; do not pass moment magnitudes alone or use `p = 1`.
///
/// # Errors
///
/// Returns `InvalidInput` with name `"p"` or `"beta"` for the first nonfinite or
/// out-of-range input, and `NotFinite` if the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_stability::amplification_end_moments;
/// assert_eq!(amplification_end_moments(0.05_f64, -1.0).unwrap(), 1.0);
/// assert!(amplification_end_moments(0.5_f64, 1.0).unwrap() > 1.0);
/// ```
///
/// # How it fits
///
/// Get the Euler load from [`crate::euler_load`] and divide the axial force by it to get `p`. For a load along the member use [`amplification_uniform_load`] or [`amplification_point_load`]. Related: the [P-delta effect](https://en.wikipedia.org/wiki/P-delta_effect).
///
/// # See also
///
/// - [`amplification_uniform_load`]: uniform transverse loading.
/// - [`amplification_point_load`]: mid-span point loading.
///
/// # References
///
/// - Kind: derived. Method: `docs/methods/beamcolumn.md#amplification_end_moments`.
/// - Timoshenko and Gere (1961), Theory of Elastic Stability: see-also; locator missing; not read.
/// - Status: complete.
///
/// # Arithmetic
/// Caller-type arithmetic: every operation is evaluated in `T` (`f32` or `f64`); the returned value is the last rounded result and no wider type is used.
/// # Example in `f32`
/// ```
/// use ricemath_stability::beamcolumn::amplification_end_moments;
/// assert!(amplification_end_moments(0.25_f32, 0.5).is_ok());
/// ```
pub fn amplification_end_moments<T: Float>(p: T, beta: T) -> Result<T, Error> {
    check_p(p)?;
    check_finite("beta", beta)?;
    if beta < -T::ONE || beta > T::ONE {
        return Err(invalid("beta", "must be in [-1, 1]"));
    }
    let u = T::FRAC_PI_2 * p.sqrt();
    let value = if beta > (T::TWO * u).cos() {
        let sn = u.sin();
        let difference = T::ONE - beta;
        (difference * difference + T::from_u32(4) * beta * (sn * sn)).sqrt()
            / (T::TWO * sn * u.cos())
    } else {
        T::ONE
    };
    finite(value)
}

/// Checks the finite subcritical axial load ratio before any calculation.
fn check_p<T: Float>(p: T) -> Result<(), Error> {
    check_nonnegative("p", p)?;
    if p >= T::ONE {
        return Err(invalid("p", "must be less than 1"));
    }
    Ok(())
}

/// End-moment amplification `3 (sin(u) - u cos(u)) / (u^2 sin(u))` for fixed ends.
/// The input load ratio and returned amplification are dimensionless. Trigonometric arguments use radians.
///
/// # Usage
/// End-moment baseline: `q L^2 / 12`; `p = P / P_e` uses pinned Euler, finite in `[0, 4)`.
/// Set `u = (pi/2) sqrt(p)`; for `u <= 1` use `3 sum / (sin(u)/u)` with
/// the numerator series divided by `u^3`; otherwise use the printed order. Zero gives 1.
/// # Errors
/// Returns `InvalidInput` named `"p"` outside finite `[0, 4)`; overflow gives `NotFinite`.
/// # Examples
/// ```
/// use ricemath_stability::beamcolumn::amplification_fixed_uniform_end;
/// assert_eq!(amplification_fixed_uniform_end(0.0_f64).unwrap(), 1.0);
/// ```
/// # See also
/// [`amplification_fixed_uniform_mid`], [`amplification_fixed_point_load`].
///
/// # References
///
/// - Kind: derived. Method: `docs/methods/beamcolumn.md#amplification_fixed_uniform_end`.
/// - Timoshenko and Gere (1961), Theory of Elastic Stability: see-also; locator missing; not read.
/// - Status: complete.
///
/// # Arithmetic
/// Caller-type arithmetic: every operation is evaluated in `T` (`f32` or `f64`); the returned value is the last rounded result and no wider type is used.
/// # Example in `f32`
/// ```
/// use ricemath_stability::beamcolumn::amplification_fixed_uniform_end;
/// assert!(amplification_fixed_uniform_end(0.25_f32).is_ok());
/// ```
pub fn amplification_fixed_uniform_end<T: Float>(p: T) -> Result<T, Error> {
    fixed_uniform(p, false)
}
/// Mid-span amplification `6 (u - sin(u)) / (u^2 sin(u))` for fixed ends.
/// The input load ratio and returned amplification are dimensionless. Trigonometric arguments use radians.
///
/// # Usage
/// Mid-span baseline: `q L^2 / 24`; `p = P / P_e` uses pinned Euler, finite in `[0, 4)`.
/// Set `u = (pi/2) sqrt(p)`; for `u <= 1` return `6 sum / (sin(u)/u)`
/// from the numerator series divided by `u^3`; otherwise use the printed order. Zero gives 1.
/// # Errors
/// Returns `InvalidInput` named `"p"` outside finite `[0, 4)`; overflow gives `NotFinite`.
/// # Examples
/// ```
/// use ricemath_stability::beamcolumn::amplification_fixed_uniform_mid;
/// assert_eq!(amplification_fixed_uniform_mid(0.0_f32).unwrap(), 1.0);
/// ```
/// # See also
/// [`amplification_fixed_uniform_end`], [`amplification_fixed_point_load`].
///
/// # References
///
/// - Kind: derived. Method: `docs/methods/beamcolumn.md#amplification_fixed_uniform_mid`.
/// - Timoshenko and Gere (1961), Theory of Elastic Stability: see-also; locator missing; not read.
/// - Status: complete.
///
/// # Arithmetic
/// Caller-type arithmetic: every operation is evaluated in `T` (`f32` or `f64`); the returned value is the last rounded result and no wider type is used.
pub fn amplification_fixed_uniform_mid<T: Float>(p: T) -> Result<T, Error> {
    fixed_uniform(p, true)
}
/// End and mid-span amplification `tan(u/2) / (u/2)` for a central point load.
/// The input load ratio and returned amplification are dimensionless. Trigonometric arguments use radians.
///
/// # Usage
/// Both moment baselines: `F L / 8`; `p = P / P_e` uses pinned Euler, finite in `[0, 4)`.
/// Evaluate `u = (pi/2) sqrt(p)`, then `h = u * 0.5`, then `tan(h) / h`.
/// # Errors
/// Returns `InvalidInput` named `"p"` outside finite `[0, 4)`; overflow gives `NotFinite`.
/// # Examples
/// ```
/// use ricemath_stability::beamcolumn::amplification_fixed_point_load;
/// assert_eq!(amplification_fixed_point_load(0.0_f64).unwrap(), 1.0);
/// ```
/// # See also
/// [`amplification_fixed_uniform_end`], [`amplification_fixed_uniform_mid`].
///
/// # References
///
/// - Kind: derived. Method: `docs/methods/beamcolumn.md#amplification_fixed_point_load`.
/// - Timoshenko and Gere (1961), Theory of Elastic Stability: see-also; locator missing; not read.
/// - Status: complete.
///
/// # Arithmetic
/// Caller-type arithmetic: every operation is evaluated in `T` (`f32` or `f64`); the returned value is the last rounded result and no wider type is used.
/// # Example in `f32`
/// ```
/// use ricemath_stability::beamcolumn::amplification_fixed_point_load;
/// assert!(amplification_fixed_point_load(0.25_f32).is_ok());
/// ```
pub fn amplification_fixed_point_load<T: Float>(p: T) -> Result<T, Error> {
    check_fixed_p(p)?;
    let h = (T::FRAC_PI_2 * p.sqrt()) * T::HALF;
    finite(if h > T::ZERO { h.tan() / h } else { T::ONE })
}
fn check_fixed_p<T: Float>(p: T) -> Result<(), Error> {
    check_nonnegative("p", p)?;
    if p >= T::from_u32(4) {
        return Err(invalid("p", "must be less than 4"));
    }
    Ok(())
}
fn fixed_uniform<T: Float>(p: T, mid: bool) -> Result<T, Error> {
    check_fixed_p(p)?;
    if p == T::ZERO {
        return Ok(T::ONE);
    }
    let u = T::FRAC_PI_2 * p.sqrt();
    let factor = T::from_u32(if mid { 6 } else { 3 });
    if u <= T::ONE {
        // Divide the series by u^3 before evaluation to preserve tiny inputs.
        let z = u * u;
        let mut term = T::ONE / factor;
        let mut sum = term;
        for n in 1..=16 {
            term = -term * z / T::from_u32((2 * n + 2) * (2 * n + 3));
            if !mid {
                term = term * T::from_u32(n + 1) / T::from_u32(n);
            }
            let next = sum + term;
            if next == sum {
                break;
            }
            sum = next;
        }
        finite(factor * sum / (u.sin() / u))
    } else {
        let sn = u.sin();
        let numerator = if mid { u - sn } else { sn - u * u.cos() };
        finite(factor * numerator / (u * u * sn))
    }
}

/// Exact mid-span deflection amplification `24 (sec(u) - 1 - u^2/2) / (5 u^4)`.
/// The input load ratio and returned amplification are dimensionless. Trigonometric arguments use radians.
///
/// # Usage
/// Zero returns 1. Divide mid-span deflection by the beam value `5 q L^4 / (384 E I)`.
/// `p = P / P_e` uses pinned Euler load, finite in `[0, 1)`; `u = (pi/2) sqrt(p)`.
/// # Errors
/// Returns `InvalidInput` named `"p"` outside the stated range; overflow gives `NotFinite`.
/// # Examples
/// ```
/// use ricemath_stability::beamcolumn::deflection_amplification_uniform_load;
/// assert_eq!(deflection_amplification_uniform_load(0.0_f64).unwrap(), 1.0);
/// ```
/// # See also
/// [`amplification_point_load`] gives pinned point-load moment amplification.
///
/// # References
///
/// - Kind: derived. Method: `docs/methods/beamcolumn.md#deflection_amplification_uniform_load`.
/// - Timoshenko and Gere (1961), Theory of Elastic Stability: see-also; locator missing; not read.
/// - Status: complete.
///
/// # Arithmetic
/// Caller-type arithmetic: every operation is evaluated in `T` (`f32` or `f64`); the returned value is the last rounded result and no wider type is used.
/// # Example in `f32`
/// ```
/// use ricemath_stability::beamcolumn::deflection_amplification_uniform_load;
/// assert!(deflection_amplification_uniform_load(0.25_f32).is_ok());
/// ```
pub fn deflection_amplification_uniform_load<T: Float>(p: T) -> Result<T, Error> {
    check_p(p)?;
    let u = T::FRAC_PI_2 * p.sqrt();
    deflection_ratio(u, true)
}

/// Exact mid-span deflection amplification `3 (tan(u) - u) / u^3`.
/// The input load ratio and returned amplification are dimensionless. Trigonometric arguments use radians.
///
/// # Usage
/// Zero returns 1. Divide mid-span deflection by the beam value `Q L^3 / (48 E I)`.
/// `p = P / P_e` uses pinned Euler load, finite in `[0, 1)`; `u = (pi/2) sqrt(p)`.
/// # Errors
/// Returns `InvalidInput` named `"p"` outside the stated range; overflow gives `NotFinite`.
/// # Examples
/// ```
/// use ricemath_stability::beamcolumn::deflection_amplification_point_load;
/// assert_eq!(deflection_amplification_point_load(0.0_f64).unwrap(), 1.0);
/// ```
/// # See also
/// [`amplification_point_load`] gives pinned point-load moment amplification.
///
/// # References
///
/// - Kind: derived. Method: `docs/methods/beamcolumn.md#deflection_amplification_point_load`.
/// - Timoshenko and Gere (1961), Theory of Elastic Stability: see-also; locator missing; not read.
/// - Status: complete.
///
/// # Arithmetic
/// Caller-type arithmetic: every operation is evaluated in `T` (`f32` or `f64`); the returned value is the last rounded result and no wider type is used.
/// # Example in `f32`
/// ```
/// use ricemath_stability::beamcolumn::deflection_amplification_point_load;
/// assert!(deflection_amplification_point_load(0.25_f32).is_ok());
/// ```
pub fn deflection_amplification_point_load<T: Float>(p: T) -> Result<T, Error> {
    check_p(p)?;
    let u = T::FRAC_PI_2 * p.sqrt();
    deflection_ratio(u, false)
}

/// Exact mid-span deflection amplification `12 (2 u tan(u/2) - u^2) / u^4`.
/// The input load ratio and returned amplification are dimensionless. Trigonometric arguments use radians.
///
/// # Usage
/// Zero returns 1. Divide mid-span deflection by the beam value `q L^4 / (384 E I)`.
/// `p = P / P_e` uses pinned Euler load, finite in `[0, 4)`; `u = (pi/2) sqrt(p)`.
/// # Errors
/// Returns `InvalidInput` named `"p"` outside the stated range; overflow gives `NotFinite`.
/// # Examples
/// ```
/// use ricemath_stability::beamcolumn::deflection_amplification_fixed_uniform_load;
/// assert_eq!(deflection_amplification_fixed_uniform_load(0.0_f64).unwrap(), 1.0);
/// ```
/// # See also
/// [`amplification_point_load`] gives pinned point-load moment amplification.
///
/// # References
///
/// - Kind: derived. Method: `docs/methods/beamcolumn.md#deflection_amplification_fixed_uniform_load`.
/// - Timoshenko and Gere (1961), Theory of Elastic Stability: see-also; locator missing; not read.
/// - Status: complete.
///
/// # Arithmetic
/// Caller-type arithmetic: every operation is evaluated in `T` (`f32` or `f64`); the returned value is the last rounded result and no wider type is used.
/// # Example in `f32`
/// ```
/// use ricemath_stability::beamcolumn::deflection_amplification_fixed_uniform_load;
/// assert!(deflection_amplification_fixed_uniform_load(0.25_f32).is_ok());
/// ```
pub fn deflection_amplification_fixed_uniform_load<T: Float>(p: T) -> Result<T, Error> {
    check_fixed_p(p)?;
    let u = T::FRAC_PI_2 * p.sqrt() * T::HALF;
    deflection_ratio(u, false)
}

/// Exact mid-span deflection amplification `12 (2 tan(u/2) - u) / u^3`.
/// The input load ratio and returned amplification are dimensionless. Trigonometric arguments use radians.
///
/// # Usage
/// Zero returns 1. Divide mid-span deflection by the beam value `Q L^3 / (192 E I)`.
/// `p = P / P_e` uses pinned Euler load, finite in `[0, 4)`; `u = (pi/2) sqrt(p)`.
/// # Errors
/// Returns `InvalidInput` named `"p"` outside the stated range; overflow gives `NotFinite`.
/// # Examples
/// ```
/// use ricemath_stability::beamcolumn::deflection_amplification_fixed_point_load;
/// assert_eq!(deflection_amplification_fixed_point_load(0.0_f64).unwrap(), 1.0);
/// ```
/// # See also
/// [`amplification_point_load`] gives pinned point-load moment amplification.
///
/// # References
///
/// - Kind: derived. Method: `docs/methods/beamcolumn.md#deflection_amplification_fixed_point_load`.
/// - Timoshenko and Gere (1961), Theory of Elastic Stability: see-also; locator missing; not read.
/// - Status: complete.
///
/// # Arithmetic
/// Caller-type arithmetic: every operation is evaluated in `T` (`f32` or `f64`); the returned value is the last rounded result and no wider type is used.
/// # Example in `f32`
/// ```
/// use ricemath_stability::beamcolumn::deflection_amplification_fixed_point_load;
/// assert!(deflection_amplification_fixed_point_load(0.25_f32).is_ok());
/// ```
pub fn deflection_amplification_fixed_point_load<T: Float>(p: T) -> Result<T, Error> {
    deflection_amplification_fixed_uniform_load(p)
}

fn deflection_ratio<T: Float>(u: T, uniform: bool) -> Result<T, Error> {
    let z = u * u;
    if u <= T::ONE {
        // Normalize by the leading power before summing; zero needs no division.
        let mut term = T::ONE;
        let mut sum = term;
        for n in 1..=16 {
            let (numerator, denominator) = if uniform {
                let m = 2 * n + 2;
                let b = (m + 2) * (m + 1);
                (b - 2, (m * (m - 1) - 2) * b)
            } else {
                (n + 1, n * (2 * n + 2) * (2 * n + 3))
            };
            term = -term * z * T::from_u32(numerator) / T::from_u32(denominator);
            let next = sum + term;
            if next == sum {
                break;
            }
            sum = next;
        }
        finite(sum / u.cos())
    } else if uniform {
        finite(
            T::from_u32(24) * (T::ONE / u.cos() - T::ONE - z * T::HALF) / (T::from_u32(5) * z * z),
        )
    } else {
        finite(T::from_u32(3) * (u.tan() - u) / (u * z))
    }
}

// ---- uncertainty (`_u`, `_propagate`) -------------------------------------------------------
use crate::dual::{Dual, cos_d, rest_sinc_d, sinc_d, sinc_minus_cos_d};
use crate::uncertain::{
    Covariance, Measured, Propagated, Unavailable, Uncertain, UncertainError, near_seam,
    range_warning, seam_result,
};

/// `z = u^2 = (pi / 2)^2 p` for the pinned member and the fixed-end amplification.
const KP: f64 = core::f64::consts::PI * core::f64::consts::PI / 4.0;
/// `z = u^2 = (pi / 4)^2 p` for the fixed-end deflection amplification.
const KF: f64 = core::f64::consts::PI * core::f64::consts::PI / 16.0;

fn zp(p: f64, k: f64) -> Dual {
    Dual::var(p).scale(k)
}
fn one() -> Dual {
    Dual::con(1.0)
}
fn k_uniform(p: f64) -> Dual {
    let z = zp(p, KP);
    let s = sinc_d(z.scale(0.25));
    s * s / cos_d(z)
}
fn k_point(p: f64) -> Dual {
    let z = zp(p, KP);
    sinc_d(z) / cos_d(z)
}
fn k_fixed_end(p: f64) -> Dual {
    let z = zp(p, KP);
    sinc_minus_cos_d(z).scale(3.0) / sinc_d(z)
}
fn k_fixed_mid(p: f64) -> Dual {
    let z = zp(p, KP);
    rest_sinc_d(z).scale(6.0) / sinc_d(z)
}
fn k_fixed_point(p: f64) -> Dual {
    let h = zp(p, KP).scale(0.25);
    sinc_d(h) / cos_d(h)
}
/// Deflection ratio of `z = u^2`: the convergent series for `u <= 1` (the same series as the
/// plain function, differentiated term by term) and the closed forms above it.
fn defl(z: Dual, uniform: bool) -> Dual {
    if z.v <= 1.0 {
        let (mut term, mut sum) = (one(), one());
        for n in 1..=16_u32 {
            let (num, den) = if uniform {
                let m = f64::from(2 * n + 2);
                let b = (m + 2.0) * (m + 1.0);
                (b - 2.0, (m * (m - 1.0) - 2.0) * b)
            } else {
                let n = f64::from(n);
                (n + 1.0, n * (2.0 * n + 2.0) * (2.0 * n + 3.0))
            };
            term = -(term * z).scale(num / den);
            sum = sum + term;
        }
        sum / cos_d(z)
    } else if uniform {
        ((one() / cos_d(z) - one() - z.scale(0.5)).scale(24.0)) / (z * z).scale(5.0)
    } else {
        ((sinc_d(z) / cos_d(z) - one()).scale(3.0)) / z
    }
}
fn k_defl_uniform(p: f64) -> Dual {
    defl(zp(p, KP), true)
}
fn k_defl_point(p: f64) -> Dual {
    defl(zp(p, KP), false)
}
fn k_defl_fixed(p: f64) -> Dual {
    defl(zp(p, KF), false)
}

/// The end-moment formula of the branch where the largest moment is inside the span.
fn end_moments_active(p: Dual, beta: Dual) -> Dual {
    let z = p.scale(KP);
    let (s, c) = (sinc_d(z), cos_d(z));
    let diff = one() - beta;
    let n = (diff * diff + beta.scale(4.0) * z * s * s).sqrt();
    n / (z.sqrt() * s * c).scale(2.0)
}
/// Gradient of the active branch; `None` where it has no finite slope (`p = 0`, `beta < 1`).
fn end_moments_gradient(p: f64, beta: f64) -> Option<[f64; 2]> {
    let gradient = if p <= 0.0 {
        if beta < 1.0 {
            return None;
        }
        [KP * 0.5, 0.5]
    } else {
        [
            end_moments_active(Dual::var(p), Dual::con(beta)).d,
            end_moments_active(Dual::con(p), Dual::var(beta)).d,
        ]
    };
    gradient.iter().all(|g| g.is_finite()).then_some(gradient)
}

fn amplification_end_moments_uncertainty<T: Float>(
    values: [T; 2],
    deviations: [T; 2],
    correlation: Option<[[T; 2]; 2]>,
    full_gradient: bool,
) -> Result<Propagated<T, 2>, UncertainError> {
    let names = ["p", "beta"];
    let covariance = Covariance::new(deviations, correlation, names)?;
    let [p, beta] = values;
    let value = amplification_end_moments(p, beta)?;
    let [pf, bf] = values.map(Float::to_f64);
    let range = range_warning(
        values,
        deviations,
        names,
        [(0.0, 1.0, true), (-1.0, 1.0, false)],
    );
    // Seam quantity g = beta - cos(2u) = beta - (2 cos(u)^2 - 1); the branch is active for g > 0.
    let c = cos_d(zp(pf, KP));
    let g = bf - (2.0 * c.v * c.v - 1.0);
    let seam_p = {
        let q = libm::acos(bf) / core::f64::consts::PI;
        q * q
    };
    if seam_p < 1.0 && near_seam(&covariance, g, [-4.0 * c.v * c.d, 1.0]) {
        let unavailable = || {
            UncertainError::Unavailable(Unavailable {
                reason: "beta: the end-moment branch has no finite slope at p = 0",
            })
        };
        let active = end_moments_gradient(pf, bf).ok_or_else(unavailable)?;
        // Step of the output across the seam, evaluated where the two formulas meet.
        let step = if seam_p > 0.0 {
            (end_moments_active(Dual::con(seam_p), Dual::con(bf)).v - 1.0).abs()
        } else {
            0.0
        };
        // The branch touches the value 1 without a slope change at the seam, so the first-order
        // slope can vanish there. The window is the largest departure from 1 on the active side
        // within two standard deviations of the seam quantity.
        let g_gradient = [-4.0 * c.v * c.d, 1.0];
        let reach = if g_gradient[0] == 0.0 {
            0.0
        } else {
            2.0 * covariance.deviation(g_gradient) / g_gradient[0].abs()
        };
        let window = [pf - reach, pf + reach]
            .into_iter()
            .filter(|q| *q > 0.0 && *q < 1.0)
            .filter(|q| {
                let cq = cos_d(zp(*q, KP)).v;
                bf - (2.0 * cq * cq - 1.0) > 0.0
            })
            .map(|q| (end_moments_active(Dual::con(q), Dual::con(bf)).v - 1.0).abs())
            .fold(0.0, f64::max);
        return seam_result(
            &covariance,
            value,
            [active, [0.0; 2]],
            step,
            window,
            "beta",
            full_gradient,
        );
    }
    let gradient = if g > 0.0 {
        end_moments_gradient(pf, bf).ok_or(UncertainError::Unavailable(Unavailable {
            reason: "beta: the end-moment branch has no finite slope at p = 0",
        }))?
    } else {
        [0.0; 2]
    };
    covariance.finish(value, gradient, range, full_gradient)
}

/// First-order uncertainty for [`amplification_end_moments`].
///
/// The input load ratio and returned amplification are dimensionless. Trigonometric arguments use radians.
///
/// # Usage
/// `p = P / P_e` and `beta` are dimensionless. The maximum moment moves from the end to the span where `beta = cos(2u)`; the result is continuous there, so a nominal point within two standard deviations of that seam gives the `near_limit` warning with the larger one-sided standard deviation. One `Measured` argument for each real input, in the plain argument order.
/// A two-standard-deviation interval that leaves the input range gives the `near_limit` warning
/// that names the input; the nominal value must lie inside the range, as in the plain call.
/// # Errors
/// Plain input errors, invalid standard deviations, or a nonfinite derivative.
/// # References
///
/// Same method as `amplification_end_moments`; see its References.
///
/// # Arithmetic
/// The value has the bits of the plain result; derivatives and covariance use f64 evaluation and are rounded once to `T`.
/// # See also
/// - [`amplification_end_moments`]: the plain function.
/// # Examples
/// ```
/// use ricemath_stability::{beamcolumn::amplification_end_moments_u, uncertain::Measured};
/// assert!(amplification_end_moments_u(Measured::exact(0.25_f32), Measured::exact(0.5)).is_ok());
/// ```
pub fn amplification_end_moments_u<T: Float>(
    p: Measured<T>,
    beta: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    amplification_end_moments_uncertainty(
        [p.value(), beta.value()],
        [p.std_dev(), beta.std_dev()],
        None,
        false,
    )
    .map(|r| r.output)
}

/// First-order uncertainty for [`amplification_end_moments`] with the full gradient.
///
/// The input load ratio and returned amplification are dimensionless. Trigonometric arguments use radians.
///
/// # Usage
/// Takes arrays of values and standard deviations in the plain argument order and an optional
/// correlation matrix (identity when `None`). The gradient holds the partial derivative of every
/// input, also of an exact input.
/// # Errors
/// A matrix that is not symmetric, has a diagonal other than 1 or is not positive semidefinite;
/// plain input errors; invalid standard deviations; a nonfinite derivative.
/// # References
///
/// Same method as `amplification_end_moments`; see its References.
///
/// # Arithmetic
/// The value has the bits of the plain result; derivatives use f64 evaluation and are rounded once to `T`.
/// # See also
/// - [`amplification_end_moments`]: the plain function.
/// # Examples
/// ```
/// use ricemath_stability::beamcolumn::amplification_end_moments_propagate;
/// assert!(amplification_end_moments_propagate([0.25_f32, 0.5], [0.0; 2], None).is_ok());
/// ```
pub fn amplification_end_moments_propagate<T: Float>(
    values: [T; 2],
    deviations: [T; 2],
    correlation: Option<[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    amplification_end_moments_uncertainty(values, deviations, correlation, true)
}

/// First-order uncertainty for [`amplification_uniform_load`].
///
/// The input load ratio and returned amplification are dimensionless. Trigonometric arguments use radians.
///
/// # Usage
/// The load ratio `p = P / P_e` is dimensionless; its standard deviation is too. One `Measured` argument for each real input, in the plain argument order.
/// A two-standard-deviation interval that leaves the input range gives the `near_limit` warning
/// that names the input; the nominal value must lie inside the range, as in the plain call.
/// # Errors
/// Plain input errors, invalid standard deviations, or a nonfinite derivative.
/// # References
///
/// Same method as `amplification_uniform_load`; see its References.
///
/// # Arithmetic
/// The value has the bits of the plain result; derivatives and covariance use f64 evaluation and are rounded once to `T`.
/// # See also
/// - [`amplification_uniform_load`]: the plain function.
/// # Examples
/// ```
/// use ricemath_stability::{beamcolumn::amplification_uniform_load_u, uncertain::Measured};
/// assert!(amplification_uniform_load_u(Measured::exact(0.25_f32)).is_ok());
/// ```
pub fn amplification_uniform_load_u<T: Float>(
    p: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    amplification_uniform_load_uncertainty([p.value()], [p.std_dev()], None, false)
        .map(|r| r.output)
}

/// First-order uncertainty for [`amplification_uniform_load`] with the full gradient.
///
/// The input load ratio and returned amplification are dimensionless. Trigonometric arguments use radians.
///
/// # Usage
/// Takes arrays of values and standard deviations in the plain argument order and an optional
/// correlation matrix (identity when `None`). The gradient holds the partial derivative of every
/// input, also of an exact input.
/// # Errors
/// A matrix that is not symmetric, has a diagonal other than 1 or is not positive semidefinite;
/// plain input errors; invalid standard deviations; a nonfinite derivative.
/// # References
///
/// Same method as `amplification_uniform_load`; see its References.
///
/// # Arithmetic
/// The value has the bits of the plain result; derivatives use f64 evaluation and are rounded once to `T`.
/// # See also
/// - [`amplification_uniform_load`]: the plain function.
/// # Examples
/// ```
/// use ricemath_stability::beamcolumn::amplification_uniform_load_propagate;
/// assert!(amplification_uniform_load_propagate([0.25_f32], [0.0_f32], None).is_ok());
/// ```
pub fn amplification_uniform_load_propagate<T: Float>(
    values: [T; 1],
    deviations: [T; 1],
    correlation: Option<[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    amplification_uniform_load_uncertainty(values, deviations, correlation, true)
}

fn amplification_uniform_load_uncertainty<T: Float>(
    values: [T; 1],
    deviations: [T; 1],
    correlation: Option<[[T; 1]; 1]>,
    full_gradient: bool,
) -> Result<Propagated<T, 1>, UncertainError> {
    let names = ["p"];
    let covariance = Covariance::new(deviations, correlation, names)?;
    let [p] = values;
    let value = amplification_uniform_load(p)?;
    let [pf] = values.map(Float::to_f64);
    covariance.finish(
        value,
        [k_uniform(pf).d],
        range_warning(values, deviations, names, [(0.0, 1.0, true)]),
        full_gradient,
    )
}

/// First-order uncertainty for [`amplification_point_load`].
///
/// The input load ratio and returned amplification are dimensionless. Trigonometric arguments use radians.
///
/// # Usage
/// The load ratio `p = P / P_e` is dimensionless; its standard deviation is too. One `Measured` argument for each real input, in the plain argument order.
/// A two-standard-deviation interval that leaves the input range gives the `near_limit` warning
/// that names the input; the nominal value must lie inside the range, as in the plain call.
/// # Errors
/// Plain input errors, invalid standard deviations, or a nonfinite derivative.
/// # References
///
/// Same method as `amplification_point_load`; see its References.
///
/// # Arithmetic
/// The value has the bits of the plain result; derivatives and covariance use f64 evaluation and are rounded once to `T`.
/// # See also
/// - [`amplification_point_load`]: the plain function.
/// # Examples
/// ```
/// use ricemath_stability::{beamcolumn::amplification_point_load_u, uncertain::Measured};
/// assert!(amplification_point_load_u(Measured::exact(0.25_f32)).is_ok());
/// ```
pub fn amplification_point_load_u<T: Float>(
    p: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    amplification_point_load_uncertainty([p.value()], [p.std_dev()], None, false).map(|r| r.output)
}

/// First-order uncertainty for [`amplification_point_load`] with the full gradient.
///
/// The input load ratio and returned amplification are dimensionless. Trigonometric arguments use radians.
///
/// # Usage
/// Takes arrays of values and standard deviations in the plain argument order and an optional
/// correlation matrix (identity when `None`). The gradient holds the partial derivative of every
/// input, also of an exact input.
/// # Errors
/// A matrix that is not symmetric, has a diagonal other than 1 or is not positive semidefinite;
/// plain input errors; invalid standard deviations; a nonfinite derivative.
/// # References
///
/// Same method as `amplification_point_load`; see its References.
///
/// # Arithmetic
/// The value has the bits of the plain result; derivatives use f64 evaluation and are rounded once to `T`.
/// # See also
/// - [`amplification_point_load`]: the plain function.
/// # Examples
/// ```
/// use ricemath_stability::beamcolumn::amplification_point_load_propagate;
/// assert!(amplification_point_load_propagate([0.25_f32], [0.0_f32], None).is_ok());
/// ```
pub fn amplification_point_load_propagate<T: Float>(
    values: [T; 1],
    deviations: [T; 1],
    correlation: Option<[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    amplification_point_load_uncertainty(values, deviations, correlation, true)
}

fn amplification_point_load_uncertainty<T: Float>(
    values: [T; 1],
    deviations: [T; 1],
    correlation: Option<[[T; 1]; 1]>,
    full_gradient: bool,
) -> Result<Propagated<T, 1>, UncertainError> {
    let names = ["p"];
    let covariance = Covariance::new(deviations, correlation, names)?;
    let [p] = values;
    let value = amplification_point_load(p)?;
    let [pf] = values.map(Float::to_f64);
    covariance.finish(
        value,
        [k_point(pf).d],
        range_warning(values, deviations, names, [(0.0, 1.0, true)]),
        full_gradient,
    )
}

/// First-order uncertainty for [`amplification_fixed_uniform_end`].
///
/// The input load ratio and returned amplification are dimensionless. Trigonometric arguments use radians.
///
/// # Usage
/// The load ratio `p = P / P_e` is dimensionless; its standard deviation is too. One `Measured` argument for each real input, in the plain argument order.
/// A two-standard-deviation interval that leaves the input range gives the `near_limit` warning
/// that names the input; the nominal value must lie inside the range, as in the plain call.
/// # Errors
/// Plain input errors, invalid standard deviations, or a nonfinite derivative.
/// # References
///
/// Same method as `amplification_fixed_uniform_end`; see its References.
///
/// # Arithmetic
/// The value has the bits of the plain result; derivatives and covariance use f64 evaluation and are rounded once to `T`.
/// # See also
/// - [`amplification_fixed_uniform_end`]: the plain function.
/// # Examples
/// ```
/// use ricemath_stability::{beamcolumn::amplification_fixed_uniform_end_u, uncertain::Measured};
/// assert!(amplification_fixed_uniform_end_u(Measured::exact(0.25_f32)).is_ok());
/// ```
pub fn amplification_fixed_uniform_end_u<T: Float>(
    p: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    amplification_fixed_uniform_end_uncertainty([p.value()], [p.std_dev()], None, false)
        .map(|r| r.output)
}

/// First-order uncertainty for [`amplification_fixed_uniform_end`] with the full gradient.
///
/// The input load ratio and returned amplification are dimensionless. Trigonometric arguments use radians.
///
/// # Usage
/// Takes arrays of values and standard deviations in the plain argument order and an optional
/// correlation matrix (identity when `None`). The gradient holds the partial derivative of every
/// input, also of an exact input.
/// # Errors
/// A matrix that is not symmetric, has a diagonal other than 1 or is not positive semidefinite;
/// plain input errors; invalid standard deviations; a nonfinite derivative.
/// # References
///
/// Same method as `amplification_fixed_uniform_end`; see its References.
///
/// # Arithmetic
/// The value has the bits of the plain result; derivatives use f64 evaluation and are rounded once to `T`.
/// # See also
/// - [`amplification_fixed_uniform_end`]: the plain function.
/// # Examples
/// ```
/// use ricemath_stability::beamcolumn::amplification_fixed_uniform_end_propagate;
/// assert!(amplification_fixed_uniform_end_propagate([0.25_f32], [0.0_f32], None).is_ok());
/// ```
pub fn amplification_fixed_uniform_end_propagate<T: Float>(
    values: [T; 1],
    deviations: [T; 1],
    correlation: Option<[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    amplification_fixed_uniform_end_uncertainty(values, deviations, correlation, true)
}

fn amplification_fixed_uniform_end_uncertainty<T: Float>(
    values: [T; 1],
    deviations: [T; 1],
    correlation: Option<[[T; 1]; 1]>,
    full_gradient: bool,
) -> Result<Propagated<T, 1>, UncertainError> {
    let names = ["p"];
    let covariance = Covariance::new(deviations, correlation, names)?;
    let [p] = values;
    let value = amplification_fixed_uniform_end(p)?;
    let [pf] = values.map(Float::to_f64);
    covariance.finish(
        value,
        [k_fixed_end(pf).d],
        range_warning(values, deviations, names, [(0.0, 4.0, true)]),
        full_gradient,
    )
}

/// First-order uncertainty for [`amplification_fixed_uniform_mid`].
///
/// The input load ratio and returned amplification are dimensionless. Trigonometric arguments use radians.
///
/// # Usage
/// The load ratio `p = P / P_e` is dimensionless; its standard deviation is too. One `Measured` argument for each real input, in the plain argument order.
/// A two-standard-deviation interval that leaves the input range gives the `near_limit` warning
/// that names the input; the nominal value must lie inside the range, as in the plain call.
/// # Errors
/// Plain input errors, invalid standard deviations, or a nonfinite derivative.
/// # References
///
/// Same method as `amplification_fixed_uniform_mid`; see its References.
///
/// # Arithmetic
/// The value has the bits of the plain result; derivatives and covariance use f64 evaluation and are rounded once to `T`.
/// # See also
/// - [`amplification_fixed_uniform_mid`]: the plain function.
/// # Examples
/// ```
/// use ricemath_stability::{beamcolumn::amplification_fixed_uniform_mid_u, uncertain::Measured};
/// assert!(amplification_fixed_uniform_mid_u(Measured::exact(0.25_f32)).is_ok());
/// ```
pub fn amplification_fixed_uniform_mid_u<T: Float>(
    p: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    amplification_fixed_uniform_mid_uncertainty([p.value()], [p.std_dev()], None, false)
        .map(|r| r.output)
}

/// First-order uncertainty for [`amplification_fixed_uniform_mid`] with the full gradient.
///
/// The input load ratio and returned amplification are dimensionless. Trigonometric arguments use radians.
///
/// # Usage
/// Takes arrays of values and standard deviations in the plain argument order and an optional
/// correlation matrix (identity when `None`). The gradient holds the partial derivative of every
/// input, also of an exact input.
/// # Errors
/// A matrix that is not symmetric, has a diagonal other than 1 or is not positive semidefinite;
/// plain input errors; invalid standard deviations; a nonfinite derivative.
/// # References
///
/// Same method as `amplification_fixed_uniform_mid`; see its References.
///
/// # Arithmetic
/// The value has the bits of the plain result; derivatives use f64 evaluation and are rounded once to `T`.
/// # See also
/// - [`amplification_fixed_uniform_mid`]: the plain function.
/// # Examples
/// ```
/// use ricemath_stability::beamcolumn::amplification_fixed_uniform_mid_propagate;
/// assert!(amplification_fixed_uniform_mid_propagate([0.25_f32], [0.0_f32], None).is_ok());
/// ```
pub fn amplification_fixed_uniform_mid_propagate<T: Float>(
    values: [T; 1],
    deviations: [T; 1],
    correlation: Option<[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    amplification_fixed_uniform_mid_uncertainty(values, deviations, correlation, true)
}

fn amplification_fixed_uniform_mid_uncertainty<T: Float>(
    values: [T; 1],
    deviations: [T; 1],
    correlation: Option<[[T; 1]; 1]>,
    full_gradient: bool,
) -> Result<Propagated<T, 1>, UncertainError> {
    let names = ["p"];
    let covariance = Covariance::new(deviations, correlation, names)?;
    let [p] = values;
    let value = amplification_fixed_uniform_mid(p)?;
    let [pf] = values.map(Float::to_f64);
    covariance.finish(
        value,
        [k_fixed_mid(pf).d],
        range_warning(values, deviations, names, [(0.0, 4.0, true)]),
        full_gradient,
    )
}

/// First-order uncertainty for [`amplification_fixed_point_load`].
///
/// The input load ratio and returned amplification are dimensionless. Trigonometric arguments use radians.
///
/// # Usage
/// The load ratio `p = P / P_e` is dimensionless; its standard deviation is too. One `Measured` argument for each real input, in the plain argument order.
/// A two-standard-deviation interval that leaves the input range gives the `near_limit` warning
/// that names the input; the nominal value must lie inside the range, as in the plain call.
/// # Errors
/// Plain input errors, invalid standard deviations, or a nonfinite derivative.
/// # References
///
/// Same method as `amplification_fixed_point_load`; see its References.
///
/// # Arithmetic
/// The value has the bits of the plain result; derivatives and covariance use f64 evaluation and are rounded once to `T`.
/// # See also
/// - [`amplification_fixed_point_load`]: the plain function.
/// # Examples
/// ```
/// use ricemath_stability::{beamcolumn::amplification_fixed_point_load_u, uncertain::Measured};
/// assert!(amplification_fixed_point_load_u(Measured::exact(0.25_f32)).is_ok());
/// ```
pub fn amplification_fixed_point_load_u<T: Float>(
    p: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    amplification_fixed_point_load_uncertainty([p.value()], [p.std_dev()], None, false)
        .map(|r| r.output)
}

/// First-order uncertainty for [`amplification_fixed_point_load`] with the full gradient.
///
/// The input load ratio and returned amplification are dimensionless. Trigonometric arguments use radians.
///
/// # Usage
/// Takes arrays of values and standard deviations in the plain argument order and an optional
/// correlation matrix (identity when `None`). The gradient holds the partial derivative of every
/// input, also of an exact input.
/// # Errors
/// A matrix that is not symmetric, has a diagonal other than 1 or is not positive semidefinite;
/// plain input errors; invalid standard deviations; a nonfinite derivative.
/// # References
///
/// Same method as `amplification_fixed_point_load`; see its References.
///
/// # Arithmetic
/// The value has the bits of the plain result; derivatives use f64 evaluation and are rounded once to `T`.
/// # See also
/// - [`amplification_fixed_point_load`]: the plain function.
/// # Examples
/// ```
/// use ricemath_stability::beamcolumn::amplification_fixed_point_load_propagate;
/// assert!(amplification_fixed_point_load_propagate([0.25_f32], [0.0_f32], None).is_ok());
/// ```
pub fn amplification_fixed_point_load_propagate<T: Float>(
    values: [T; 1],
    deviations: [T; 1],
    correlation: Option<[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    amplification_fixed_point_load_uncertainty(values, deviations, correlation, true)
}

fn amplification_fixed_point_load_uncertainty<T: Float>(
    values: [T; 1],
    deviations: [T; 1],
    correlation: Option<[[T; 1]; 1]>,
    full_gradient: bool,
) -> Result<Propagated<T, 1>, UncertainError> {
    let names = ["p"];
    let covariance = Covariance::new(deviations, correlation, names)?;
    let [p] = values;
    let value = amplification_fixed_point_load(p)?;
    let [pf] = values.map(Float::to_f64);
    covariance.finish(
        value,
        [k_fixed_point(pf).d],
        range_warning(values, deviations, names, [(0.0, 4.0, true)]),
        full_gradient,
    )
}

/// First-order uncertainty for [`deflection_amplification_uniform_load`].
///
/// The input load ratio and returned amplification are dimensionless. Trigonometric arguments use radians.
///
/// # Usage
/// The load ratio `p = P / P_e` is dimensionless; its standard deviation is too. One `Measured` argument for each real input, in the plain argument order.
/// A two-standard-deviation interval that leaves the input range gives the `near_limit` warning
/// that names the input; the nominal value must lie inside the range, as in the plain call.
/// # Errors
/// Plain input errors, invalid standard deviations, or a nonfinite derivative.
/// # References
///
/// Same method as `deflection_amplification_uniform_load`; see its References.
///
/// # Arithmetic
/// The value has the bits of the plain result; derivatives and covariance use f64 evaluation and are rounded once to `T`.
/// # See also
/// - [`deflection_amplification_uniform_load`]: the plain function.
/// # Examples
/// ```
/// use ricemath_stability::{beamcolumn::deflection_amplification_uniform_load_u, uncertain::Measured};
/// assert!(deflection_amplification_uniform_load_u(Measured::exact(0.25_f32)).is_ok());
/// ```
pub fn deflection_amplification_uniform_load_u<T: Float>(
    p: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    deflection_amplification_uniform_load_uncertainty([p.value()], [p.std_dev()], None, false)
        .map(|r| r.output)
}

/// First-order uncertainty for [`deflection_amplification_uniform_load`] with the full gradient.
///
/// The input load ratio and returned amplification are dimensionless. Trigonometric arguments use radians.
///
/// # Usage
/// Takes arrays of values and standard deviations in the plain argument order and an optional
/// correlation matrix (identity when `None`). The gradient holds the partial derivative of every
/// input, also of an exact input.
/// # Errors
/// A matrix that is not symmetric, has a diagonal other than 1 or is not positive semidefinite;
/// plain input errors; invalid standard deviations; a nonfinite derivative.
/// # References
///
/// Same method as `deflection_amplification_uniform_load`; see its References.
///
/// # Arithmetic
/// The value has the bits of the plain result; derivatives use f64 evaluation and are rounded once to `T`.
/// # See also
/// - [`deflection_amplification_uniform_load`]: the plain function.
/// # Examples
/// ```
/// use ricemath_stability::beamcolumn::deflection_amplification_uniform_load_propagate;
/// assert!(deflection_amplification_uniform_load_propagate([0.25_f32], [0.0_f32], None).is_ok());
/// ```
pub fn deflection_amplification_uniform_load_propagate<T: Float>(
    values: [T; 1],
    deviations: [T; 1],
    correlation: Option<[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    deflection_amplification_uniform_load_uncertainty(values, deviations, correlation, true)
}

fn deflection_amplification_uniform_load_uncertainty<T: Float>(
    values: [T; 1],
    deviations: [T; 1],
    correlation: Option<[[T; 1]; 1]>,
    full_gradient: bool,
) -> Result<Propagated<T, 1>, UncertainError> {
    let names = ["p"];
    let covariance = Covariance::new(deviations, correlation, names)?;
    let [p] = values;
    let value = deflection_amplification_uniform_load(p)?;
    let [pf] = values.map(Float::to_f64);
    covariance.finish(
        value,
        [k_defl_uniform(pf).d],
        range_warning(values, deviations, names, [(0.0, 1.0, true)]),
        full_gradient,
    )
}

/// First-order uncertainty for [`deflection_amplification_point_load`].
///
/// The input load ratio and returned amplification are dimensionless. Trigonometric arguments use radians.
///
/// # Usage
/// The load ratio `p = P / P_e` is dimensionless; its standard deviation is too. One `Measured` argument for each real input, in the plain argument order.
/// A two-standard-deviation interval that leaves the input range gives the `near_limit` warning
/// that names the input; the nominal value must lie inside the range, as in the plain call.
/// # Errors
/// Plain input errors, invalid standard deviations, or a nonfinite derivative.
/// # References
///
/// Same method as `deflection_amplification_point_load`; see its References.
///
/// # Arithmetic
/// The value has the bits of the plain result; derivatives and covariance use f64 evaluation and are rounded once to `T`.
/// # See also
/// - [`deflection_amplification_point_load`]: the plain function.
/// # Examples
/// ```
/// use ricemath_stability::{beamcolumn::deflection_amplification_point_load_u, uncertain::Measured};
/// assert!(deflection_amplification_point_load_u(Measured::exact(0.25_f32)).is_ok());
/// ```
pub fn deflection_amplification_point_load_u<T: Float>(
    p: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    deflection_amplification_point_load_uncertainty([p.value()], [p.std_dev()], None, false)
        .map(|r| r.output)
}

/// First-order uncertainty for [`deflection_amplification_point_load`] with the full gradient.
///
/// The input load ratio and returned amplification are dimensionless. Trigonometric arguments use radians.
///
/// # Usage
/// Takes arrays of values and standard deviations in the plain argument order and an optional
/// correlation matrix (identity when `None`). The gradient holds the partial derivative of every
/// input, also of an exact input.
/// # Errors
/// A matrix that is not symmetric, has a diagonal other than 1 or is not positive semidefinite;
/// plain input errors; invalid standard deviations; a nonfinite derivative.
/// # References
///
/// Same method as `deflection_amplification_point_load`; see its References.
///
/// # Arithmetic
/// The value has the bits of the plain result; derivatives use f64 evaluation and are rounded once to `T`.
/// # See also
/// - [`deflection_amplification_point_load`]: the plain function.
/// # Examples
/// ```
/// use ricemath_stability::beamcolumn::deflection_amplification_point_load_propagate;
/// assert!(deflection_amplification_point_load_propagate([0.25_f32], [0.0_f32], None).is_ok());
/// ```
pub fn deflection_amplification_point_load_propagate<T: Float>(
    values: [T; 1],
    deviations: [T; 1],
    correlation: Option<[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    deflection_amplification_point_load_uncertainty(values, deviations, correlation, true)
}

fn deflection_amplification_point_load_uncertainty<T: Float>(
    values: [T; 1],
    deviations: [T; 1],
    correlation: Option<[[T; 1]; 1]>,
    full_gradient: bool,
) -> Result<Propagated<T, 1>, UncertainError> {
    let names = ["p"];
    let covariance = Covariance::new(deviations, correlation, names)?;
    let [p] = values;
    let value = deflection_amplification_point_load(p)?;
    let [pf] = values.map(Float::to_f64);
    covariance.finish(
        value,
        [k_defl_point(pf).d],
        range_warning(values, deviations, names, [(0.0, 1.0, true)]),
        full_gradient,
    )
}

/// First-order uncertainty for [`deflection_amplification_fixed_uniform_load`].
///
/// The input load ratio and returned amplification are dimensionless. Trigonometric arguments use radians.
///
/// # Usage
/// The load ratio `p = P / P_e` is dimensionless; its standard deviation is too. One `Measured` argument for each real input, in the plain argument order.
/// A two-standard-deviation interval that leaves the input range gives the `near_limit` warning
/// that names the input; the nominal value must lie inside the range, as in the plain call.
/// # Errors
/// Plain input errors, invalid standard deviations, or a nonfinite derivative.
/// # References
///
/// Same method as `deflection_amplification_fixed_uniform_load`; see its References.
///
/// # Arithmetic
/// The value has the bits of the plain result; derivatives and covariance use f64 evaluation and are rounded once to `T`.
/// # See also
/// - [`deflection_amplification_fixed_uniform_load`]: the plain function.
/// # Examples
/// ```
/// use ricemath_stability::{beamcolumn::deflection_amplification_fixed_uniform_load_u, uncertain::Measured};
/// assert!(deflection_amplification_fixed_uniform_load_u(Measured::exact(0.25_f32)).is_ok());
/// ```
pub fn deflection_amplification_fixed_uniform_load_u<T: Float>(
    p: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    deflection_amplification_fixed_uniform_load_uncertainty([p.value()], [p.std_dev()], None, false)
        .map(|r| r.output)
}

/// First-order uncertainty for [`deflection_amplification_fixed_uniform_load`] with the full gradient.
///
/// The input load ratio and returned amplification are dimensionless. Trigonometric arguments use radians.
///
/// # Usage
/// Takes arrays of values and standard deviations in the plain argument order and an optional
/// correlation matrix (identity when `None`). The gradient holds the partial derivative of every
/// input, also of an exact input.
/// # Errors
/// A matrix that is not symmetric, has a diagonal other than 1 or is not positive semidefinite;
/// plain input errors; invalid standard deviations; a nonfinite derivative.
/// # References
///
/// Same method as `deflection_amplification_fixed_uniform_load`; see its References.
///
/// # Arithmetic
/// The value has the bits of the plain result; derivatives use f64 evaluation and are rounded once to `T`.
/// # See also
/// - [`deflection_amplification_fixed_uniform_load`]: the plain function.
/// # Examples
/// ```
/// use ricemath_stability::beamcolumn::deflection_amplification_fixed_uniform_load_propagate;
/// assert!(deflection_amplification_fixed_uniform_load_propagate([0.25_f32], [0.0_f32], None).is_ok());
/// ```
pub fn deflection_amplification_fixed_uniform_load_propagate<T: Float>(
    values: [T; 1],
    deviations: [T; 1],
    correlation: Option<[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    deflection_amplification_fixed_uniform_load_uncertainty(values, deviations, correlation, true)
}

fn deflection_amplification_fixed_uniform_load_uncertainty<T: Float>(
    values: [T; 1],
    deviations: [T; 1],
    correlation: Option<[[T; 1]; 1]>,
    full_gradient: bool,
) -> Result<Propagated<T, 1>, UncertainError> {
    let names = ["p"];
    let covariance = Covariance::new(deviations, correlation, names)?;
    let [p] = values;
    let value = deflection_amplification_fixed_uniform_load(p)?;
    let [pf] = values.map(Float::to_f64);
    covariance.finish(
        value,
        [k_defl_fixed(pf).d],
        range_warning(values, deviations, names, [(0.0, 4.0, true)]),
        full_gradient,
    )
}

/// First-order uncertainty for [`deflection_amplification_fixed_point_load`].
///
/// The input load ratio and returned amplification are dimensionless. Trigonometric arguments use radians.
///
/// # Usage
/// The load ratio `p = P / P_e` is dimensionless; its standard deviation is too. One `Measured` argument for each real input, in the plain argument order.
/// A two-standard-deviation interval that leaves the input range gives the `near_limit` warning
/// that names the input; the nominal value must lie inside the range, as in the plain call.
/// # Errors
/// Plain input errors, invalid standard deviations, or a nonfinite derivative.
/// # References
///
/// Same method as `deflection_amplification_fixed_point_load`; see its References.
///
/// # Arithmetic
/// The value has the bits of the plain result; derivatives and covariance use f64 evaluation and are rounded once to `T`.
/// # See also
/// - [`deflection_amplification_fixed_point_load`]: the plain function.
/// # Examples
/// ```
/// use ricemath_stability::{beamcolumn::deflection_amplification_fixed_point_load_u, uncertain::Measured};
/// assert!(deflection_amplification_fixed_point_load_u(Measured::exact(0.25_f32)).is_ok());
/// ```
pub fn deflection_amplification_fixed_point_load_u<T: Float>(
    p: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    deflection_amplification_fixed_point_load_uncertainty([p.value()], [p.std_dev()], None, false)
        .map(|r| r.output)
}

/// First-order uncertainty for [`deflection_amplification_fixed_point_load`] with the full gradient.
///
/// The input load ratio and returned amplification are dimensionless. Trigonometric arguments use radians.
///
/// # Usage
/// Takes arrays of values and standard deviations in the plain argument order and an optional
/// correlation matrix (identity when `None`). The gradient holds the partial derivative of every
/// input, also of an exact input.
/// # Errors
/// A matrix that is not symmetric, has a diagonal other than 1 or is not positive semidefinite;
/// plain input errors; invalid standard deviations; a nonfinite derivative.
/// # References
///
/// Same method as `deflection_amplification_fixed_point_load`; see its References.
///
/// # Arithmetic
/// The value has the bits of the plain result; derivatives use f64 evaluation and are rounded once to `T`.
/// # See also
/// - [`deflection_amplification_fixed_point_load`]: the plain function.
/// # Examples
/// ```
/// use ricemath_stability::beamcolumn::deflection_amplification_fixed_point_load_propagate;
/// assert!(deflection_amplification_fixed_point_load_propagate([0.25_f32], [0.0_f32], None).is_ok());
/// ```
pub fn deflection_amplification_fixed_point_load_propagate<T: Float>(
    values: [T; 1],
    deviations: [T; 1],
    correlation: Option<[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    deflection_amplification_fixed_point_load_uncertainty(values, deviations, correlation, true)
}

fn deflection_amplification_fixed_point_load_uncertainty<T: Float>(
    values: [T; 1],
    deviations: [T; 1],
    correlation: Option<[[T; 1]; 1]>,
    full_gradient: bool,
) -> Result<Propagated<T, 1>, UncertainError> {
    let names = ["p"];
    let covariance = Covariance::new(deviations, correlation, names)?;
    let [p] = values;
    let value = deflection_amplification_fixed_point_load(p)?;
    let [pf] = values.map(Float::to_f64);
    covariance.finish(
        value,
        [k_defl_fixed(pf).d],
        range_warning(values, deviations, names, [(0.0, 4.0, true)]),
        full_gradient,
    )
}

#[rustfmt::skip]
#[path = "generated/beamcolumn.rs"]
mod forms;
pub use forms::*;
