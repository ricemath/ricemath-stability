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
/// # References
///
/// - Kind: derived. Method: `docs/methods/alignment.md#k_braced`.
/// - Julian and Lawrence (1959), the alignment chart equations (as cited in textbooks): see-also; locator missing; not read.
/// - Timoshenko and Gere (1961), Theory of Elastic Stability: see-also; locator missing; not read.
/// - Status: complete.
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
/// # References
///
/// - Kind: derived. Method: `docs/methods/alignment.md#k_sway`.
/// - Julian and Lawrence (1959), the alignment chart equations (as cited in textbooks): see-also; locator missing; not read.
/// - Timoshenko and Gere (1961), Theory of Elastic Stability: see-also; locator missing; not read.
/// - Status: complete.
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
/// `k`, `gb` and the returned end restraint are dimensionless. Trigonometric arguments use radians.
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
/// # References
///
/// - Kind: derived. Method: `docs/methods/alignment.md#g_for_k_braced`.
/// - Julian and Lawrence (1959), the alignment chart equations (as cited in textbooks): see-also; locator missing; not read.
/// - Status: complete.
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
/// `k`, `gb` and the returned end restraint are dimensionless. Trigonometric arguments use radians.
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
/// # References
///
/// - Kind: derived. Method: `docs/methods/alignment.md#g_for_k_sway`.
/// - Julian and Lawrence (1959), the alignment chart equations (as cited in textbooks): see-also; locator missing; not read.
/// - Status: complete.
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
/// The input load ratio and both returned stiffness functions are dimensionless. Trigonometric arguments use radians.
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
/// # References
///
/// - Kind: derived. Method: `docs/methods/alignment.md#stability_functions`.
/// - Timoshenko and Gere (1961), Theory of Elastic Stability: see-also; locator missing; not read.
/// - Status: complete.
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

use crate::uncertain::{
    Covariance, Field, Measured, Propagated, Unavailable, Uncertain, UncertainError, Warning,
    warning,
};

/// First-order uncertainty of both outputs of [`stability_functions`].
/// Each field is available or carries a reason.
#[derive(Debug, Clone, Copy, PartialEq)]
#[must_use]
pub struct StabilityFunctionsUncertain<T> {
    /// First output of [`stability_functions`].
    pub first: Field<T>,
    /// Second output of [`stability_functions`].
    pub second: Field<T>,
}

fn no_slope() -> UncertainError {
    UncertainError::Unavailable(Unavailable {
        reason: "the root has no finite single slope",
    })
}

/// First input whose two-standard-deviation interval reaches a positive-input limit.
fn positive_inputs_warning<const N: usize>(
    values: [f64; N],
    deviations: [f64; N],
    names: [&'static str; N],
) -> Option<Warning> {
    values
        .iter()
        .zip(deviations)
        .zip(names)
        .find_map(|((&v, u), input)| (u > 0.0 && v - 2.0 * u <= 0.0).then(|| warning(input)))
}

/// Warning when the output value reaches the boundary `value = 0` inside two standard deviations.
fn output_boundary_warning<const N: usize>(
    value: f64,
    gradient: [f64; N],
    deviations: [f64; N],
    names: [&'static str; N],
    covariance: &Covariance<N>,
) -> Option<Warning> {
    let sd = covariance.deviation(gradient);
    if sd > 0.0 && value - 2.0 * sd <= 0.0 {
        let mut top = (0.0, names.first().copied().unwrap_or(""));
        for ((g, u), name) in gradient.iter().zip(deviations).zip(names) {
            if (g * u).abs() > top.0 {
                top = ((g * u).abs(), name);
            }
        }
        Some(warning(top.1))
    } else {
        None
    }
}

/// Implicit slopes `dk/dga`, `dk/dgb` of `k = pi / x` where `R(x; ga, gb) = 0`.
fn k_slopes(x: f64, r_x: f64, r_g: [f64; 2]) -> Result<[f64; 2], UncertainError> {
    let pi = <f64 as Float>::PI;
    if !(r_x != 0.0 && r_x.is_finite()) {
        return Err(no_slope());
    }
    Ok([pi / (x * x) * r_g[0] / r_x, pi / (x * x) * r_g[1] / r_x])
}

fn k_braced_uncertainty<T: Float>(
    values: [T; 2],
    deviations: [T; 2],
    correlation: Option<[[T; 2]; 2]>,
    full_gradient: bool,
) -> Result<Propagated<T, 2>, UncertainError> {
    let names = ["ga", "gb"];
    let covariance = Covariance::new(deviations, correlation, names)?;
    let [ga, gb] = values;
    let value = k_braced(ga, gb)?;
    let v = values.map(Float::to_f64);
    let d = deviations.map(Float::to_f64);
    let [gav, gbv] = v;
    let k = k_braced(gav, gbv)?;
    let x = <f64 as Float>::PI / k;
    let (s, c) = (Float::sin(x), Float::cos(x));
    let (a, b) = (gav * gbv * 0.25, f64::midpoint(gav, gbv));
    let r_x = a * (3.0 * x * x * s + x * x * x * c) + b * (s - x * c + x * x * s) + s - x * c;
    let (r_a, r_b) = (x * x * x * s, x * s - x * x * c);
    let gradient = k_slopes(
        x,
        r_x,
        [r_a * gbv * 0.25 + r_b * 0.5, r_a * gav * 0.25 + r_b * 0.5],
    )?;
    let warn = positive_inputs_warning(v, d, names);
    covariance.finish(value, gradient, warn, full_gradient)
}

/// First-order uncertainty for [`k_braced`].
///
/// # Usage
/// Inputs follow the plain argument order and use the same units and nominal domain.
/// A two-standard-deviation interval reaching zero warns with the input name.
/// # Errors
/// Plain input errors, invalid standard deviations/correlations, or a nonfinite derivative.
/// # References
///
/// Same method as `k_braced`; see its References.
///
/// # Arithmetic
/// Nominal caller-type arithmetic preserves the plain bits; derivatives and covariance
/// use f64 evaluation and return the final rounded result in `T`.
/// # See also
/// - [`k_braced`]: the plain call.
/// # Examples
/// ```
/// use ricemath_stability::{alignment::k_braced_u, uncertain::Measured};
/// assert!(k_braced_u(Measured::exact(1.0_f32), Measured::exact(2.0_f32)).is_ok());
/// ```
pub fn k_braced_u<T: Float>(
    ga: Measured<T>,
    gb: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    k_braced_uncertainty(
        [ga.value(), gb.value()],
        [ga.std_dev(), gb.std_dev()],
        None,
        false,
    )
    .map(|p| p.output)
}

/// First-order uncertainty for [`k_braced`] with the full gradient.
///
/// # Usage
/// Inputs follow the plain argument order and use the same units and nominal domain.
/// A two-standard-deviation interval reaching zero warns with the input name.
/// # Errors
/// Plain input errors, invalid standard deviations/correlations, or a nonfinite derivative.
/// # References
///
/// Same method as `k_braced`; see its References.
///
/// # Arithmetic
/// Nominal caller-type arithmetic preserves the plain bits; derivatives and covariance
/// use f64 evaluation and return the final rounded result in `T`.
/// # See also
/// - [`k_braced`]: the plain call.
/// # Examples
/// ```
/// use ricemath_stability::alignment::k_braced_propagate;
/// assert!(k_braced_propagate([1.0_f32, 2.0_f32], [0.0_f32; 2], None).is_ok());
/// ```
pub fn k_braced_propagate<T: Float>(
    values: [T; 2],
    deviations: [T; 2],
    correlation: Option<[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    k_braced_uncertainty(values, deviations, correlation, true)
}

fn k_sway_uncertainty<T: Float>(
    values: [T; 2],
    deviations: [T; 2],
    correlation: Option<[[T; 2]; 2]>,
    full_gradient: bool,
) -> Result<Propagated<T, 2>, UncertainError> {
    let names = ["ga", "gb"];
    let covariance = Covariance::new(deviations, correlation, names)?;
    let [ga, gb] = values;
    let value = k_sway(ga, gb)?;
    let v = values.map(Float::to_f64);
    let d = deviations.map(Float::to_f64);
    let [gav, gbv] = v;
    let k = k_sway(gav, gbv)?;
    let x = <f64 as Float>::PI / k;
    let (s, c) = (Float::sin(x), Float::cos(x));
    let (prod, sum) = (gav * gbv, gav + gbv);
    let sc = s / x;
    let sc_x = if x < 1e-3 {
        -x / 3.0 + x * x * x / 30.0
    } else {
        (x * c - s) / (x * x)
    };
    let r_x = 2.0 * prod * x * sc + (prod * x * x - 36.0) * sc_x + 6.0 * sum * s;
    let (r_prod, r_sum) = (x * s, -6.0 * c);
    let gradient = k_slopes(x, r_x, [r_prod * gbv + r_sum, r_prod * gav + r_sum])?;
    let warn = positive_inputs_warning(v, d, names);
    covariance.finish(value, gradient, warn, full_gradient)
}

/// First-order uncertainty for [`k_sway`].
///
/// # Usage
/// Inputs follow the plain argument order and use the same units and nominal domain.
/// A two-standard-deviation interval reaching zero warns with the input name.
/// # Errors
/// Plain input errors, invalid standard deviations/correlations, or a nonfinite derivative.
/// # References
///
/// Same method as `k_sway`; see its References.
///
/// # Arithmetic
/// Nominal caller-type arithmetic preserves the plain bits; derivatives and covariance
/// use f64 evaluation and return the final rounded result in `T`.
/// # See also
/// - [`k_sway`]: the plain call.
/// # Examples
/// ```
/// use ricemath_stability::{alignment::k_sway_u, uncertain::Measured};
/// assert!(k_sway_u(Measured::exact(1.0_f32), Measured::exact(2.0_f32)).is_ok());
/// ```
pub fn k_sway_u<T: Float>(
    ga: Measured<T>,
    gb: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    k_sway_uncertainty(
        [ga.value(), gb.value()],
        [ga.std_dev(), gb.std_dev()],
        None,
        false,
    )
    .map(|p| p.output)
}

/// First-order uncertainty for [`k_sway`] with the full gradient.
///
/// # Usage
/// Inputs follow the plain argument order and use the same units and nominal domain.
/// A two-standard-deviation interval reaching zero warns with the input name.
/// # Errors
/// Plain input errors, invalid standard deviations/correlations, or a nonfinite derivative.
/// # References
///
/// Same method as `k_sway`; see its References.
///
/// # Arithmetic
/// Nominal caller-type arithmetic preserves the plain bits; derivatives and covariance
/// use f64 evaluation and return the final rounded result in `T`.
/// # See also
/// - [`k_sway`]: the plain call.
/// # Examples
/// ```
/// use ricemath_stability::alignment::k_sway_propagate;
/// assert!(k_sway_propagate([1.0_f32, 2.0_f32], [0.0_f32; 2], None).is_ok());
/// ```
pub fn k_sway_propagate<T: Float>(
    values: [T; 2],
    deviations: [T; 2],
    correlation: Option<[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    k_sway_uncertainty(values, deviations, correlation, true)
}

fn g_for_k_braced_uncertainty<T: Float>(
    values: [T; 2],
    deviations: [T; 2],
    correlation: Option<[[T; 2]; 2]>,
    full_gradient: bool,
) -> Result<Propagated<T, 2>, UncertainError> {
    let names = ["k", "gb"];
    let covariance = Covariance::new(deviations, correlation, names)?;
    let [k, gb] = values;
    let value = g_for_k_braced(k, gb)?;
    let v = values.map(Float::to_f64);
    let d = deviations.map(Float::to_f64);
    let [kv, gbv] = v;
    let ga = g_for_k_braced(kv, gbv)?;
    let x = <f64 as Float>::PI / kv;
    let (s, c) = (Float::sin(x), Float::cos(x));
    let ct = x * c / s;
    let one_ct = 1.0 - ct;
    let one_ct_x = -(c / s - x / (s * s));
    let t = Float::tan(x * 0.5);
    let sec2 = 1.0 + t * t;
    let den = gbv * 0.25 * x * x + 0.5 * one_ct;
    let num_x = -2.0 * (0.5 * x * sec2 - t) / (x * x) - gbv * 0.5 * one_ct_x;
    let den_x = gbv * 0.5 * x + 0.5 * one_ct_x;
    let ga_k = (num_x - ga * den_x) / den * (-x / kv);
    let ga_gb = (-0.5 * one_ct - ga * 0.25 * x * x) / den;
    let gradient = [ga_k, ga_gb];
    let warn = if d[0] > 0.0 && (kv - 2.0 * d[0] <= 0.5 || kv + 2.0 * d[0] >= 1.0) {
        Some(warning("k"))
    } else {
        positive_inputs_warning([gbv], [d[1]], ["gb"])
    }
    .or_else(|| output_boundary_warning(ga, gradient, d, names, &covariance));
    covariance.finish(value, gradient, warn, full_gradient)
}

/// First-order uncertainty for [`g_for_k_braced`].
///
/// # Usage
/// Inputs follow the plain argument order and use the same units and nominal domain.
/// A two-standard-deviation interval reaching a limit of an input, or a result of zero, warns.
/// # Errors
/// Plain input errors, invalid standard deviations/correlations, or a nonfinite derivative.
/// # References
///
/// Same method as `g_for_k_braced`; see its References.
///
/// # Arithmetic
/// Nominal caller-type arithmetic preserves the plain bits; derivatives and covariance
/// use f64 evaluation and return the final rounded result in `T`.
/// # See also
/// - [`g_for_k_braced`]: the plain call.
/// # Examples
/// ```
/// use ricemath_stability::{alignment::g_for_k_braced_u, uncertain::Measured};
/// assert!(g_for_k_braced_u(Measured::exact(0.8_f32), Measured::exact(1.0_f32)).is_ok());
/// ```
pub fn g_for_k_braced_u<T: Float>(
    k: Measured<T>,
    gb: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    g_for_k_braced_uncertainty(
        [k.value(), gb.value()],
        [k.std_dev(), gb.std_dev()],
        None,
        false,
    )
    .map(|p| p.output)
}

/// First-order uncertainty for [`g_for_k_braced`] with the full gradient.
///
/// # Usage
/// Inputs follow the plain argument order and use the same units and nominal domain.
/// A two-standard-deviation interval reaching a limit of an input, or a result of zero, warns.
/// # Errors
/// Plain input errors, invalid standard deviations/correlations, or a nonfinite derivative.
/// # References
///
/// Same method as `g_for_k_braced`; see its References.
///
/// # Arithmetic
/// Nominal caller-type arithmetic preserves the plain bits; derivatives and covariance
/// use f64 evaluation and return the final rounded result in `T`.
/// # See also
/// - [`g_for_k_braced`]: the plain call.
/// # Examples
/// ```
/// use ricemath_stability::alignment::g_for_k_braced_propagate;
/// assert!(g_for_k_braced_propagate([0.8_f32, 1.0_f32], [0.0_f32; 2], None).is_ok());
/// ```
pub fn g_for_k_braced_propagate<T: Float>(
    values: [T; 2],
    deviations: [T; 2],
    correlation: Option<[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    g_for_k_braced_uncertainty(values, deviations, correlation, true)
}

fn g_for_k_sway_uncertainty<T: Float>(
    values: [T; 2],
    deviations: [T; 2],
    correlation: Option<[[T; 2]; 2]>,
    full_gradient: bool,
) -> Result<Propagated<T, 2>, UncertainError> {
    let names = ["k", "gb"];
    let covariance = Covariance::new(deviations, correlation, names)?;
    let [k, gb] = values;
    let value = g_for_k_sway(k, gb)?;
    let v = values.map(Float::to_f64);
    let d = deviations.map(Float::to_f64);
    let [kv, gbv] = v;
    let ga = g_for_k_sway(kv, gbv)?;
    let x = <f64 as Float>::PI / kv;
    let (s, c) = (Float::sin(x), Float::cos(x));
    let ct = x * c / s;
    let ct_x = c / s - x / (s * s);
    let den = gbv * x * x - 6.0 * ct;
    let ga_x = (6.0 * gbv * ct_x - ga * (2.0 * gbv * x - 6.0 * ct_x)) / den;
    let gradient = [ga_x * (-x / kv), (6.0 * ct - ga * x * x) / den];
    let warn = if d[0] > 0.0 && kv - 2.0 * d[0] <= 1.0 {
        Some(warning("k"))
    } else {
        positive_inputs_warning([gbv], [d[1]], ["gb"])
    }
    .or_else(|| output_boundary_warning(ga, gradient, d, names, &covariance));
    covariance.finish(value, gradient, warn, full_gradient)
}

/// First-order uncertainty for [`g_for_k_sway`].
///
/// # Usage
/// Inputs follow the plain argument order and use the same units and nominal domain.
/// A two-standard-deviation interval reaching a limit of an input, or a result of zero, warns.
/// # Errors
/// Plain input errors, invalid standard deviations/correlations, or a nonfinite derivative.
/// # References
///
/// Same method as `g_for_k_sway`; see its References.
///
/// # Arithmetic
/// Nominal caller-type arithmetic preserves the plain bits; derivatives and covariance
/// use f64 evaluation and return the final rounded result in `T`.
/// # See also
/// - [`g_for_k_sway`]: the plain call.
/// # Examples
/// ```
/// use ricemath_stability::{alignment::g_for_k_sway_u, uncertain::Measured};
/// assert!(g_for_k_sway_u(Measured::exact(1.5_f32), Measured::exact(1.0_f32)).is_ok());
/// ```
pub fn g_for_k_sway_u<T: Float>(
    k: Measured<T>,
    gb: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    g_for_k_sway_uncertainty(
        [k.value(), gb.value()],
        [k.std_dev(), gb.std_dev()],
        None,
        false,
    )
    .map(|p| p.output)
}

/// First-order uncertainty for [`g_for_k_sway`] with the full gradient.
///
/// # Usage
/// Inputs follow the plain argument order and use the same units and nominal domain.
/// A two-standard-deviation interval reaching a limit of an input, or a result of zero, warns.
/// # Errors
/// Plain input errors, invalid standard deviations/correlations, or a nonfinite derivative.
/// # References
///
/// Same method as `g_for_k_sway`; see its References.
///
/// # Arithmetic
/// Nominal caller-type arithmetic preserves the plain bits; derivatives and covariance
/// use f64 evaluation and return the final rounded result in `T`.
/// # See also
/// - [`g_for_k_sway`]: the plain call.
/// # Examples
/// ```
/// use ricemath_stability::alignment::g_for_k_sway_propagate;
/// assert!(g_for_k_sway_propagate([1.5_f32, 1.0_f32], [0.0_f32; 2], None).is_ok());
/// ```
pub fn g_for_k_sway_propagate<T: Float>(
    values: [T; 2],
    deviations: [T; 2],
    correlation: Option<[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    g_for_k_sway_uncertainty(values, deviations, correlation, true)
}

/// Slopes of the two outputs of `stability_functions` in `p`, for `p > 0` or the limit at 0.
fn stability_slopes(p: f64) -> [f64; 2] {
    let pi = <f64 as Float>::PI;
    let z = pi * pi * p;
    if z <= 4.0 {
        // Series in z = w^2 (w = pi sqrt(p)): c1 = 4 f(z) / (S(z) f(z/4)), c2 = 4 g(z) / (S(z) f(z/4)).
        let (mut f, mut df, mut g, mut dg) = (0.0, 0.0, 0.0, 0.0);
        let (mut ff, mut dff, mut sv, mut dsv) = (0.0, 0.0, 0.0, 0.0);
        let (mut pz, mut pq, mut last_pz, mut last_pq_before) = (1.0, 1.0, 1.0, 1.0);
        let (mut fact_prev, mut sign) = (1.0, 1.0);
        for n in 1..=16_u32 {
            let nf = f64::from(n);
            let fact = fact_prev * f64::from(2 * n) * f64::from(2 * n + 1);
            let a = sign * 2.0 * nf / fact;
            let b = sign / fact;
            let s_k = sign / fact_prev;
            f += a * pz;
            g += b * pz;
            ff += a * pq;
            sv += s_k * pq;
            if n > 1 {
                df += a * (nf - 1.0) * last_pz;
                dg += b * (nf - 1.0) * last_pz;
                dff += a * (nf - 1.0) * last_pq_before * 0.25;
                dsv += s_k * (nf - 1.0) * last_pq_before * 0.25;
            }
            last_pz = pz;
            last_pq_before = pq;
            pz *= z;
            pq *= z * 0.25;
            fact_prev = fact;
            sign = -sign;
        }
        let q = sv * ff;
        let dq = dsv * ff + sv * dff;
        let (c1, c2) = (4.0 * f / q, 4.0 * g / q);
        return [
            pi * pi * (4.0 * df - c1 * dq) / q,
            pi * pi * (4.0 * dg - c2 * dq) / q,
        ];
    }
    let w = pi * Float::sqrt(p);
    let h = 0.5 * w;
    let (sh, ch) = (Float::sin(h), Float::cos(h));
    let (fw, fh) = (Float::sin(w) - w * Float::cos(w), sh - h * ch);
    let (gw, half_sin) = (w - Float::sin(w), Float::sin(0.5 * w));
    let den = 4.0 * sh * fh;
    let den_slope = 2.0 * (ch * fh + h * sh * sh);
    let n1 = w * fw;
    let n2 = w * gw;
    let dn1 = fw + w * w * Float::sin(w);
    let dn2 = gw + w * 2.0 * half_sin * half_sin;
    let dw_dp = pi * pi / (2.0 * w);
    [
        (dn1 - n1 / den * den_slope) / den * dw_dp,
        (dn2 - n2 / den * den_slope) / den * dw_dp,
    ]
}

fn stability_functions_uncertainty<T: Float>(
    values: [T; 1],
    deviations: [T; 1],
    correlation: Option<[[T; 1]; 1]>,
    full_gradient: bool,
) -> Result<[Result<Propagated<T, 1>, UncertainError>; 2], UncertainError> {
    let names = ["p"];
    let covariance = Covariance::new(deviations, correlation, names)?;
    let [p] = values;
    let [first, second] = stability_functions(p)?;
    let pv = p.to_f64();
    let sd = deviations.first().copied().map_or(0.0, Float::to_f64);
    let warn = (sd > 0.0 && (pv - 2.0 * sd < 0.0 || pv + 2.0 * sd >= 4.0)).then(|| warning("p"));
    let [d1, d2] = stability_slopes(pv);
    Ok([
        covariance.finish(first, [d1], warn, full_gradient),
        covariance.finish(second, [d2], warn, full_gradient),
    ])
}

/// First-order uncertainty for both outputs of [`stability_functions`].
///
/// # Usage
/// The input follows the plain call. A two-standard-deviation interval leaving `[0, 4)` warns.
/// # Errors
/// Plain input errors or invalid standard deviations. A field is unavailable with a reason
/// when its slope is not finite.
/// # References
///
/// Same method as `stability_functions`; see its References.
///
/// # Arithmetic
/// Nominal caller-type arithmetic preserves the plain bits; derivatives and covariance
/// use f64 evaluation and return the final rounded result in `T`.
/// # See also
/// - [`stability_functions`]: the plain call.
/// # Examples
/// ```
/// use ricemath_stability::{alignment::stability_functions_u, uncertain::Measured};
/// assert!(stability_functions_u(Measured::exact(1.0_f32)).is_ok());
/// ```
pub fn stability_functions_u<T: Float>(
    p: Measured<T>,
) -> Result<StabilityFunctionsUncertain<T>, UncertainError> {
    let field = |r: Result<Propagated<T, 1>, UncertainError>| -> Field<T> {
        match r {
            Ok(done) => Ok(done.output),
            Err(UncertainError::Unavailable(u)) => Err(u),
            Err(_) => Err(Unavailable {
                reason: "the standard deviation is not available",
            }),
        }
    };
    let [first, second] = stability_functions_uncertainty([p.value()], [p.std_dev()], None, false)?;
    Ok(StabilityFunctionsUncertain {
        first: field(first),
        second: field(second),
    })
}

/// First-order uncertainty for both outputs of [`stability_functions`] with the full gradient.
///
/// # Usage
/// The input follows the plain call. A two-standard-deviation interval leaving `[0, 4)` warns.
/// # Errors
/// Plain input errors, invalid standard deviations or a nonfinite derivative.
/// # References
///
/// Same method as `stability_functions`; see its References.
///
/// # Arithmetic
/// Nominal caller-type arithmetic preserves the plain bits; derivatives and covariance
/// use f64 evaluation and return the final rounded result in `T`.
/// # See also
/// - [`stability_functions`]: the plain call.
/// # Examples
/// ```
/// use ricemath_stability::alignment::stability_functions_propagate;
/// assert!(stability_functions_propagate([1.0_f32], [0.0_f32], None).is_ok());
/// ```
pub fn stability_functions_propagate<T: Float>(
    values: [T; 1],
    deviations: [T; 1],
    correlation: Option<[[T; 1]; 1]>,
) -> Result<[Propagated<T, 1>; 2], UncertainError> {
    let [first, second] = stability_functions_uncertainty(values, deviations, correlation, true)?;
    Ok([first?, second?])
}

#[rustfmt::skip]
#[path = "generated/alignment.rs"]
mod forms;
pub use forms::*;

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
