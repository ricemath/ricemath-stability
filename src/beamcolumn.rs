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
/// # Arithmetic
/// Caller-type arithmetic: every operation is evaluated in `T` (`f32` or `f64`); the returned value is the last rounded result and no wider type is used.
pub fn amplification_fixed_uniform_mid<T: Float>(p: T) -> Result<T, Error> {
    fixed_uniform(p, true)
}
/// End and mid-span amplification `tan(u/2) / (u/2)` for a central point load.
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
