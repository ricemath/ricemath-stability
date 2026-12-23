//! Elastic lateral-torsional buckling of a doubly symmetric beam under uniform moment.
//!
//! The functions are unit-neutral: use one consistent unit system. The spec file holds
//! the formulas, input rules, citations and validation routes. Public signatures:
//!
//! ```text
//! pub fn ltb_moment<T: Float>(e: T, g: T, iy: T, j: T, cw: T, l: T, k: T, kw: T) -> Result<T, Error>
//! pub fn ltb_length<T: Float>(e: T, g: T, iy: T, j: T, cw: T, m: T) -> Result<T, Error>
//! ```
//!
//! `ltb_moment` is the elastic critical moment of a beam of span `l` between lateral
//! supports, with the effective length factors `k` (lateral bending) and `kw` (warping):
//! `M_cr = (pi / (k l)) sqrt(E Iy (G J + pi^2 E Cw / (kw l)^2))`. `ltb_length` is its inverse
//! for `k = kw = 1`: the span at which `M_cr = m`, from the root in `u = pi^2 / l^2` of
//! `E Iy E Cw u^2 + E Iy G J u - m^2 = 0` in the stable form. Method (this order; the
//! fixtures were measured with it):
//!
//! ```text
//! ltb_moment: q = pi / (k * l); qw = pi / (kw * l)
//!     q * sqrt(e * iy) * sqrt(g * j + qw * qw * e * cw)
//! ltb_length: gj = g * j;  d = hypot(gj, 2 * m * sqrt(cw / iy))
//!     pi / m * sqrt(e * iy) * sqrt((gj + d) * 0.5)
//! ```
//!
//! Inputs, in this order: `e`, `g`, `iy`, `j` finite and > 0; `cw` finite and >= 0; then
//! `l`, `k`, `kw` (or `m`) finite and > 0 (`InvalidInput` with the argument name).
//!
//! Fixture rows: `args` in the order of the signature, `index` 0.
//!
//! Use the crate-internal helpers `crate::error::{invalid, check_finite, check_positive,
//! check_nonnegative, finite}` for the input checks and the result check (`finite` gives
//! `NotFinite` for a result that overflows the type), and `crate::solve::bisect` for a root
//! search. No slice indexing in `src/` (the lint `indexing_slicing` is an error).

use crate::error::{Error, check_nonnegative, check_positive, finite};
use crate::float::Float;

/// Tells you the bending moment at which a deep, narrow beam twists and falls sideways. You need it when a beam has no side support along its span.
///
/// The elastic critical moment of a doubly symmetric beam under uniform moment:
/// `M_cr = (pi / (k l)) sqrt(e iy (g j + pi^2 e cw / (kw l)^2))`.
///
/// `e` and `g` are the elastic and shear moduli, `iy` the lateral second moment of area,
/// `j` the torsion constant, `cw` the warping constant, and `l` the span between lateral
/// supports. `k` and `kw` are the lateral bending and warping effective length factors.
/// All inputs must be finite and positive, except `cw`, which may also be zero.
/// Inputs are checked in argument order.
///
/// # Usage
///
/// Use for a doubly symmetric beam under uniform moment; use [`ltb_length`] to
/// find the span for a target moment with `k = kw = 1`.
/// `e`, `g` are moduli (stress); `iy`, `j` have units of length to the fourth power;
/// `cw` has units of length to the sixth power; `l` is the span between lateral supports.
/// `k`, `kw` are dimensionless lateral and warping effective length factors.
/// All inputs must be finite and positive, except `cw >= 0`; the result is force times length.
/// Use consistent units; do not confuse the warping constant with the torsion constant.
///
/// # Errors
///
/// Returns `InvalidInput` with the argument name for a nonfinite input or an input outside
/// its domain. Returns `NotFinite` when the computed result is not finite in the type.
///
/// # Examples
///
/// ```
/// use ricemath_stability::ltb_moment;
/// // Moduli in MPa, section constants in mm^4 and mm^6, span in mm: moment in N mm.
/// let m = ltb_moment(2e5_f64, 8e4, 1e6, 1e4, 1e10, 3000.0, 1.0, 1.0).unwrap();
/// assert!(m > 0.0);
/// ```
///
/// # How it fits
///
/// [`ltb_length`] is the reverse for `k = kw = 1`. [`crate::torsional_load`] uses the same torsion and warping terms for a column. Method: elastic [lateral-torsional buckling](https://en.wikipedia.org/wiki/Buckling).
///
/// # See also
///
/// - [`ltb_length`]: inverse span for unit effective length factors.
/// - [`crate::torsional_load`]: axial torsional buckling load.
///
/// # Arithmetic
/// Caller-type arithmetic: every operation is evaluated in `T` (`f32` or `f64`); the returned value is the last rounded result and no wider type is used.
/// # Example in `f32`
/// ```
/// use ricemath_stability::ltb_moment;
/// assert!(ltb_moment(200e9_f32, 80e9, 1e-6, 1e-8, 1e-9, 4.0, 1.0, 1.0).is_ok());
/// ```
pub fn ltb_moment<T: Float>(e: T, g: T, iy: T, j: T, cw: T, l: T, k: T, kw: T) -> Result<T, Error> {
    check_positive("e", e)?;
    check_positive("g", g)?;
    check_positive("iy", iy)?;
    check_positive("j", j)?;
    check_nonnegative("cw", cw)?;
    check_positive("l", l)?;
    check_positive("k", k)?;
    check_positive("kw", kw)?;
    let q = T::PI / (k * l);
    let qw = T::PI / (kw * l);
    finite(q * (e * iy).sqrt() * (g * j + qw * qw * e * cw).sqrt())
}

/// Tells you how long a beam may span between side supports before a given moment makes it fall sideways. It is the reverse of `ltb_moment` with both factors at 1.
///
/// The span at which the uniform elastic critical moment equals `m`, for `k = kw = 1`:
/// `l = (pi / m) sqrt(e iy) sqrt((g j + d) / 2)`,
/// where `d = hypot(g j, 2 m sqrt(cw / iy))`.
///
/// `e` and `g` are the elastic and shear moduli, `iy` the lateral second moment of area,
/// `j` the torsion constant, and `cw` the warping constant. All inputs must be finite and
/// positive, except `cw`, which may also be zero. Inputs are checked in argument order.
///
/// # Usage
///
/// Use to invert [`ltb_moment`] for a doubly symmetric beam under uniform moment,
/// with lateral and warping factors both 1. Use the forward function for other factors.
/// `e`, `g` are moduli (stress); `iy`, `j` have units of length to the fourth power;
/// `cw` has units of length to the sixth power; `m` is a moment (force times length).
/// All inputs must be finite and positive, except `cw >= 0`; the result is a length.
/// Keep units consistent and do not apply this inverse to arbitrary effective length factors.
///
/// # Errors
///
/// Returns `InvalidInput` with the argument name for a nonfinite input or an input outside
/// its domain. Returns `NotFinite` when the computed result is not finite in the type.
///
/// # Examples
///
/// ```
/// use ricemath_stability::{ltb_length, ltb_moment};
/// // Moduli in MPa, section constants in mm^4 and mm^6, span in mm: moment in N mm.
/// let m = ltb_moment(2e5_f64, 8e4, 1e6, 1e4, 1e10, 3000.0, 1.0, 1.0).unwrap();
/// let span = ltb_length(2e5, 8e4, 1e6, 1e4, 1e10, m).unwrap();
/// assert!((span - 3000.0).abs() < 1e-9);
/// ```
///
/// # How it fits
///
/// This is the reverse of [`ltb_moment`] for `k = kw = 1`. Method: the formula of [lateral-torsional buckling](https://en.wikipedia.org/wiki/Buckling), solved for the span.
///
/// # See also
///
/// - [`ltb_moment`]: forward critical moment with effective length factors.
///
/// # Arithmetic
/// Caller-type arithmetic: every operation is evaluated in `T` (`f32` or `f64`); the returned value is the last rounded result and no wider type is used.
/// # Example in `f32`
/// ```
/// use ricemath_stability::ltb_length;
/// assert!(ltb_length(200e9_f32, 80e9, 1e-6, 1e-8, 1e-9, 1e4).is_ok());
/// ```
pub fn ltb_length<T: Float>(e: T, g: T, iy: T, j: T, cw: T, m: T) -> Result<T, Error> {
    check_positive("e", e)?;
    check_positive("g", g)?;
    check_positive("iy", iy)?;
    check_positive("j", j)?;
    check_nonnegative("cw", cw)?;
    check_positive("m", m)?;
    let gj = g * j;
    let d = gj.hypot(T::TWO * m * (cw / iy).sqrt());
    finite(T::PI / m * (e * iy).sqrt() * ((gj + d) * T::HALF).sqrt())
}

/// Elastic critical moment of a monosymmetric beam under uniform moment.
///
/// `beta_x` is positive when the larger flange is in compression. Inputs are checked in
/// argument order: `e`, `g`, `iy`, `j` finite and positive; `cw` finite and nonnegative;
/// `beta_x` finite; and `l` finite and positive. The operation order is `py = pi*pi*e*iy/(l*l)`,
/// `a = beta_x/2`, `c = cw/iy + g*j/py`, then `py*(a + sqrt(a*a+c))` for nonnegative `a`;
/// for negative `a`, use `py*c/(sqrt(a*a+c)-a)` to avoid cancellation.
///
/// # Usage
///
/// Call it for an I-section with unequal flanges. Set `beta_x` to zero for a doubly symmetric
/// section.
///
/// # Errors
///
/// Returns `InvalidInput` with the argument name for invalid inputs and `NotFinite` if the
/// result is not finite in the type.
///
/// # Examples
///
/// ```
/// use ricemath_stability::ltb::ltb_moment_monosymmetric;
/// let m = ltb_moment_monosymmetric(2e5_f64, 8e4, 1e6, 1e4, 1e10, 0.0, 3000.0).unwrap();
/// assert!(m > 0.0);
/// ```
///
/// # See also
///
/// - [`ltb_moment`]: the doubly symmetric section with effective length factors.
/// - [`ltb_length`]: the length for a given moment.
///
/// # Arithmetic
/// Caller-type arithmetic: every operation is evaluated in `T` (`f32` or `f64`); the returned value is the last rounded result and no wider type is used.
/// # Example in `f32`
/// ```
/// use ricemath_stability::ltb::ltb_moment_monosymmetric;
/// assert!(ltb_moment_monosymmetric(200e9_f32, 80e9, 1e-6, 1e-8, 1e-9, 0.0, 4.0).is_ok());
/// ```
pub fn ltb_moment_monosymmetric<T: Float>(
    e: T,
    g: T,
    iy: T,
    j: T,
    cw: T,
    beta_x: T,
    l: T,
) -> Result<T, Error> {
    check_positive("e", e)?;
    check_positive("g", g)?;
    check_positive("iy", iy)?;
    check_positive("j", j)?;
    check_nonnegative("cw", cw)?;
    crate::error::check_finite("beta_x", beta_x)?;
    check_positive("l", l)?;
    let q = T::PI / l;
    let py = q * q * e * iy;
    let a = beta_x * T::HALF;
    let c = cw / iy + g * j / py;
    let root = (a * a + c).sqrt();
    let factor = if a >= T::ZERO {
        a + root
    } else {
        c / (root - a)
    };
    finite(py * factor)
}
