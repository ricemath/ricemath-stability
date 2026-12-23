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

use crate::error::{Error, check_positive, finite, invalid};
use crate::float::Float;
use crate::solve::bisect;

/// Tells you how long a column behaves, as a share of its real length, when the frame cannot sway. Use the answer with `euler_load`.
///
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
/// # How it fits
///
/// Multiply the result by the length of the column and pass that as `l_eff` to [`crate::euler_load`]. For a frame that can sway, use [`k_sway`]. Method: the alignment chart equation, solved by [bisection](https://en.wikipedia.org/wiki/Bisection_method).
///
/// # See also
///
/// - [`k_sway`]: effective length when sway is possible.
/// - [`crate::euler_load`]: critical load from effective length.
///
/// # Arithmetic
/// Caller-type arithmetic: every operation is evaluated in `T` (`f32` or `f64`); the returned value is the last rounded result and no wider type is used.
/// # Example in `f32`
/// ```
/// use ricemath_stability::k_braced;
/// assert!(k_braced(1.0_f32, 1.0).is_ok());
/// ```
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

/// Tells you how long a column behaves, as a share of its real length, when the frame can sway. The answer is more than 1.
///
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
/// # How it fits
///
/// Multiply the result by the length of the column and pass that as `l_eff` to [`crate::euler_load`]. For a frame that cannot sway, use [`k_braced`]. Method: the alignment chart equation, solved by [bisection](https://en.wikipedia.org/wiki/Bisection_method).
///
/// # See also
///
/// - [`k_braced`]: effective length when sway is prevented.
/// - [`crate::euler_load`]: critical load from effective length.
///
/// # Arithmetic
/// Caller-type arithmetic: every operation is evaluated in `T` (`f32` or `f64`); the returned value is the last rounded result and no wider type is used.
/// # Example in `f32`
/// ```
/// use ricemath_stability::k_sway;
/// assert!(k_sway(1.0_f32, 1.0).is_ok());
/// ```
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

/// The end restraint `G` of one end of a braced column for a target `K` and the other end `gb`.
///
/// With `x = pi / K` and `ct = x cos x / sin x` the braced chart equation is linear in `ga`:
///
/// ```text
/// ga = (1 - 2 tan(x/2) / x - (gb/2)(1 - ct)) / ((gb/4) x^2 + (1/2)(1 - ct))
/// ```
///
/// # Errors
///
/// `InvalidInput` `"k"` when `k` is not finite or not in `(1/2, 1)`, or when the result is not
/// finite and greater than 0. `InvalidInput` `"gb"` when `gb` is not finite and greater than 0.
///
/// # Usage
///
/// Use it in design to find the end restraint that gives a target `K`; the reverse of [`k_braced`].
///
/// # Examples
///
/// ```
/// use ricemath_stability::alignment::g_for_k_braced;
/// let ga = g_for_k_braced(0.8_f64, 5.0).unwrap();
/// assert!(ga > 0.0);
/// ```
///
/// # See also
///
/// - [`k_braced`]: the forward chart.
///
/// # Arithmetic
/// Caller-type arithmetic: every operation is evaluated in `T` (`f32` or `f64`); the returned value is the last rounded result and no wider type is used.
/// # Example in `f32`
/// ```
/// use ricemath_stability::alignment::g_for_k_braced;
/// assert!(g_for_k_braced(0.75_f32, 5.0).is_ok());
/// ```
pub fn g_for_k_braced<T: Float>(k: T, gb: T) -> Result<T, Error> {
    if !(k.is_finite() && k > T::HALF && k < T::ONE) {
        return Err(invalid("k", "must be finite and in (1/2, 1)"));
    }
    check_positive("gb", gb)?;
    let x = T::PI / k;
    let ct = x * x.cos() / x.sin();
    let one_ct = T::ONE - ct;
    let num = T::ONE - T::TWO * (x * T::HALF).tan() / x - gb * T::HALF * one_ct;
    let den = gb * T::from_f64(0.25) * x * x + T::HALF * one_ct;
    positive_k(num / den)
}

/// The end restraint `G` of one end of a sway column for a target `K` and the other end `gb`.
///
/// With `x = pi / K` and `ct = x cos x / sin x`: `ga = (36 + 6 gb ct) / (gb x^2 - 6 ct)`.
///
/// # Errors
///
/// `InvalidInput` `"k"` when `k` is not finite or not greater than 1, or when the result is
/// not finite and greater than 0. `InvalidInput` `"gb"` when `gb` is not finite and greater than 0.
///
/// # Usage
///
/// Use it in design to find the end restraint that gives a target `K > 1`; the reverse of [`k_sway`].
///
/// # Examples
///
/// ```
/// use ricemath_stability::alignment::g_for_k_sway;
/// let ga = g_for_k_sway(2.0_f64, 5.0).unwrap();
/// assert!(ga > 0.0);
/// ```
///
/// # See also
///
/// - [`k_sway`]: the forward chart.
///
/// # Arithmetic
/// Caller-type arithmetic: every operation is evaluated in `T` (`f32` or `f64`); the returned value is the last rounded result and no wider type is used.
/// # Example in `f32`
/// ```
/// use ricemath_stability::alignment::g_for_k_sway;
/// assert!(g_for_k_sway(2.0_f32, 5.0).is_ok());
/// ```
pub fn g_for_k_sway<T: Float>(k: T, gb: T) -> Result<T, Error> {
    if !(k.is_finite() && k > T::ONE) {
        return Err(invalid("k", "must be finite and greater than 1"));
    }
    check_positive("gb", gb)?;
    let x = T::PI / k;
    let ct = x * x.cos() / x.sin();
    let six = T::from_u32(6);
    let ga = (T::from_u32(36) + six * gb * ct) / (gb * x * x - six * ct);
    positive_k(ga)
}

fn positive_k<T: Float>(ga: T) -> Result<T, Error> {
    if ga.is_finite() && ga > T::ZERO {
        Ok(ga)
    } else {
        Err(invalid("k", "no positive end restraint gives this K"))
    }
}

/// Series of `f(v) = sin v - v cos v` (`is_f`) or `g(v) = v - sin v` for `|v| <= 1`.
fn series<T: Float>(v: T, is_f: bool) -> T {
    let v2 = v * v;
    let mut term = v * v2 / T::from_u32(6);
    let mut sum = T::ZERO;
    let mut sign = T::ONE;
    for k in 1..=14_u32 {
        let weight = if is_f { T::from_u32(2 * k) } else { T::ONE };
        sum = sum + sign * weight * term;
        term = term * v2 / (T::from_u32(2 * k + 2) * T::from_u32(2 * k + 3));
        sign = -sign;
    }
    sum
}

fn fun_f<T: Float>(v: T) -> T {
    if v.abs() <= T::ONE {
        series(v, true)
    } else {
        v.sin() - v * v.cos()
    }
}

fn fun_g<T: Float>(w: T) -> T {
    if w.abs() <= T::ONE {
        series(w, false)
    } else {
        w - w.sin()
    }
}

/// The stability functions `[s, s c]` of a compressed member, with `p = P / P_euler`.
///
/// With `w = pi sqrt(p)`, `f(v) = sin v - v cos v` and `g(w) = w - sin w`:
/// `s = w f(w) / (4 sin(w/2) f(w/2))` and `s c = w g(w) / (4 sin(w/2) f(w/2))`.
/// Series are used for arguments with `|v| <= 1`. At `p = 0` the result is `[4, 2]`.
///
/// # Errors
///
/// `InvalidInput` `"p"` when `p` is not finite or not in `[0, 4)`.
///
/// # Usage
///
/// Use it for the end stiffness of a compressed member in a stiffness method; `p` is the load over the Euler load of the member.
///
/// # Examples
///
/// ```
/// use ricemath_stability::alignment::stability_functions;
/// assert_eq!(stability_functions(0.0_f64).unwrap(), [4.0, 2.0]);
/// ```
///
/// # See also
///
/// - [`crate::euler_load`]: the Euler load that scales `p`.
///
/// # Arithmetic
/// Caller-type arithmetic: every operation is evaluated in `T` (`f32` or `f64`); the returned value is the last rounded result and no wider type is used.
/// # Example in `f32`
/// ```
/// use ricemath_stability::alignment::stability_functions;
/// assert!(stability_functions(0.5_f32).is_ok());
/// ```
pub fn stability_functions<T: Float>(p: T) -> Result<[T; 2], Error> {
    if !(p.is_finite() && p >= T::ZERO && p < T::from_u32(4)) {
        return Err(invalid("p", "must be finite and in [0, 4)"));
    }
    if p == T::ZERO {
        return Ok([T::from_u32(4), T::TWO]);
    }
    let w = T::PI * p.sqrt();
    let h = w * T::HALF;
    let den = T::from_u32(4) * h.sin() * fun_f(h);
    Ok([finite(w * fun_f(w) / den)?, finite(w * fun_g(w) / den)?])
}

#[cfg(test)]
mod mutant_tests {
    use super::positive_k;

    #[test]
    fn positive_k_rejects_zero_and_accepts_the_least_positive() {
        assert!(positive_k(0.0_f64).is_err());
        assert!(positive_k(-0.0_f64).is_err());
        assert_eq!(positive_k(f64::MIN_POSITIVE).unwrap(), f64::MIN_POSITIVE);
        assert!(positive_k(f64::NAN).is_err());
        assert!(positive_k(f64::INFINITY).is_err());
    }
}
