//! Moment amplification of an elastic pinned beam-column: the ratio of the largest moment
//! with the axial load to the largest moment without it.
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
/// # See also
///
/// - [`amplification_point_load`]: mid-span point loading.
/// - [`amplification_end_moments`]: end-moment loading.
pub fn amplification_uniform_load<T: Float>(p: T) -> Result<T, Error> {
    check_p(p)?;
    let u = T::FRAC_PI_2 * p.sqrt();
    let h = u * T::HALF;
    let s = if h > T::ZERO { h.sin() / h } else { T::ONE };
    finite(s * s / u.cos())
}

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
/// # See also
///
/// - [`amplification_uniform_load`]: uniform transverse loading.
/// - [`amplification_end_moments`]: end-moment loading.
pub fn amplification_point_load<T: Float>(p: T) -> Result<T, Error> {
    check_p(p)?;
    let u = T::FRAC_PI_2 * p.sqrt();
    finite(if u > T::ZERO { u.tan() / u } else { T::ONE })
}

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
/// # See also
///
/// - [`amplification_uniform_load`]: uniform transverse loading.
/// - [`amplification_point_load`]: mid-span point loading.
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
