//! Effective length factors `K` of a column in a frame from the alignment chart equations:
//! the braced frame (no sway) and the sway frame.
//!
//! `ga` and `gb` are the end restraint ratios `G = sum(E I / L) of the columns / sum(E I / L)
//! of the beams` at the two ends. With `x = pi / K` the equations of the chart are
//!
//! ```text
//! braced:  (ga gb / 4) x^2 + ((ga + gb) / 2) (1 - x / tan x) + 2 tan(x / 2) / x - 1 = 0,  K in (1/2, 1)
//! sway:    (ga gb x^2 - 36) / (6 (ga + gb)) - x / tan x = 0,                            K > 1
//! ```
//!
//! Both are written without poles before the root search. Method (this order; the fixtures
//! were measured with it):
//!
//! ```text
//! k_braced: a = ga * gb * 0.25; b = (ga + gb) * 0.5
//!     f(x) = -(a * x * x * xs + b * (xs - x * x * c) + 2 * (1 - c) - xs),  s = sin x, c = cos x, xs = x * s
//!     (f is the braced equation times -x sin x > 0; f(pi) < 0 < f(2 pi))
//!     x = bisect(f, pi, 2 * pi);  K = pi / x
//! k_sway: f(x) = (ga * gb * x * x - 36) * sc - 6 * (ga + gb) * cos x,  sc = sin x / x for x > 0, 1 for x = 0
//!     (f is the sway equation times 6 (ga + gb) sin x / x > 0; f(0) < 0 < f(pi))
//!     x = bisect(f, 0, pi);  K = pi / x
//! ```
//!
//! Inputs, in this order: `ga` finite and > 0 (`InvalidInput` `"ga"`), `gb` the same
//! (`"gb"`). A fixed end (`G = 0`) and a pinned end (`G` infinite) are limits: the caller
//! gives a small or a large finite value (the fixtures hold `1e-6` and `1e6`). The results
//! are the elastic values of the stated model; the crate adds no recommended value of a design
//! code.

use crate::error::{Error, check_positive, finite};
use crate::float::Float;
use crate::solve::bisect;

/// The effective length factor `K` of a braced (no-sway) frame column, in `(1/2, 1)`.
///
/// With `x = pi / K` the alignment chart equation is
///
/// ```text
/// (ga gb / 4) x^2 + ((ga + gb) / 2) (1 - x / tan x) + 2 tan(x / 2) / x - 1 = 0
/// ```
///
/// `ga` and `gb` are the end restraint ratios `G = sum(E I / L)` of the columns over
/// `sum(E I / L)` of the beams at the two ends. Both must be finite and greater than 0.
/// A fixed end and a pinned end are limits: pass a small or a large finite value. The
/// result is the elastic value of this model.
///
/// The root search uses the pole-free form on `[pi, 2 pi]`
///
/// ```text
/// f(x) = -(a x^2 (x sin x) + b (x sin x - x^2 cos x) + 2 (1 - cos x) - x sin x)
/// ```
///
/// with `a = ga gb / 4` and `b = (ga + gb) / 2`, then `K = pi / x`.
///
/// # Usage
///
/// Use for a frame column whose lateral sway is prevented; use [`k_sway`] for sway.
/// `ga` and `gb` are dimensionless end ratios: column `sum(E I / L)` divided by
/// beam `sum(E I / L)`. Both must be finite and positive; `1e-6` to `1e6` is tested.
/// Multiply the returned dimensionless `K` by the member length before calling
/// [`crate::euler_load`]. Do not pass zero for a fixed end or infinity for a pinned end;
/// these are limits, approached with small or large finite ratios.
///
/// # Errors
///
/// `InvalidInput` `"ga"` when `ga` is not finite and greater than 0, then `"gb"` for `gb`
/// in the same way. `NotConverged` when the root search has no bracket, encounters NaN
/// (for example after intermediate overflow), or exhausts its steps. `NotFinite` when
/// the computed `K` is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_stability::k_braced;
/// let k = k_braced(1.0_f64, 1.0).unwrap();
/// assert!(k > 0.5 && k < 1.0);
/// ```
///
/// # See also
///
/// - [`k_sway`]: effective length when sway is possible.
/// - [`crate::euler_load`]: critical load from effective length.
pub fn k_braced<T: Float>(ga: T, gb: T) -> Result<T, Error> {
    check_positive("ga", ga)?;
    check_positive("gb", gb)?;
    let a = ga * gb * T::from_f64(0.25);
    let b = (ga + gb) * T::HALF;
    let x = bisect(
        |x: T| {
            let s = x.sin();
            let c = x.cos();
            let xs = x * s;
            -(a * x * x * xs + b * (xs - x * x * c) + T::TWO * (T::ONE - c) - xs)
        },
        T::PI,
        T::TWO * T::PI,
    )?;
    finite(T::PI / x)
}

/// The effective length factor `K` of a sway frame column, greater than 1.
///
/// With `x = pi / K` the alignment chart equation is
///
/// ```text
/// (ga gb x^2 - 36) / (6 (ga + gb)) - x / tan x = 0
/// ```
///
/// `ga` and `gb` are the end restraint ratios `G = sum(E I / L)` of the columns over
/// `sum(E I / L)` of the beams at the two ends. Both must be finite and greater than 0.
/// A fixed end and a pinned end are limits: pass a small or a large finite value. The
/// result is the elastic value of this model.
///
/// The root search uses the pole-free form on `[0, pi]`
///
/// ```text
/// f(x) = (ga gb x^2 - 36) sinc(x) - 6 (ga + gb) cos x
/// ```
///
/// with `sinc(x) = sin x / x` for `x > 0` and `1` at `0`, then `K = pi / x`.
///
/// # Usage
///
/// Use for a frame column that can sway; use [`k_braced`] when sway is prevented.
/// `ga` and `gb` are dimensionless end ratios: column `sum(E I / L)` divided by
/// beam `sum(E I / L)`. Both must be finite and positive; `1e-6` to `1e6` is tested.
/// The returned `K > 1` multiplies the member length for [`crate::euler_load`].
/// Do not pass zero or infinity for ideal end restraints: use finite limiting ratios.
///
/// # Errors
///
/// `InvalidInput` `"ga"` when `ga` is not finite and greater than 0, then `"gb"` for `gb`
/// in the same way. `NotConverged` when the root search has no bracket, encounters NaN
/// (for example after intermediate overflow), or exhausts its steps. `NotFinite` when
/// the computed `K` is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_stability::k_sway;
/// let k = k_sway(1.0_f64, 1.0).unwrap();
/// assert!(k > 1.0);
/// ```
///
/// # See also
///
/// - [`k_braced`]: effective length when sway is prevented.
/// - [`crate::euler_load`]: critical load from effective length.
pub fn k_sway<T: Float>(ga: T, gb: T) -> Result<T, Error> {
    check_positive("ga", ga)?;
    check_positive("gb", gb)?;
    let sum = ga + gb;
    let prod = ga * gb;
    let six = T::from_u32(6);
    let thirty_six = T::from_u32(36);
    let x = bisect(
        |x: T| {
            let sc = if x > T::ZERO { x.sin() / x } else { T::ONE };
            (prod * x * x - thirty_six) * sc - six * sum * x.cos()
        },
        T::ZERO,
        T::PI,
    )?;
    finite(T::PI / x)
}
