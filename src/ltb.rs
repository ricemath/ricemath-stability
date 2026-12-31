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
/// # References
///
/// - Kind: derived. Method: `docs/methods/ltb.md#ltb_moment`.
/// - Timoshenko and Gere (1961), Theory of Elastic Stability: see-also; locator missing; not read.
/// - Status: complete.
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
/// # References
///
/// - Kind: derived. Method: `docs/methods/ltb.md#ltb_length`.
/// - Timoshenko and Gere (1961), Theory of Elastic Stability: see-also; locator missing; not read.
/// - Status: complete.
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
/// Use consistent units: `e` and `g` are stress; `iy` and `j` have length to the fourth power,
/// `cw` length to the sixth power, and `beta_x` and `l` length. The result is force times length.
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
/// # References
///
/// - Kind: derived. Method: `docs/methods/ltb.md#ltb_moment_monosymmetric`.
/// - Trahair (missing), the monosymmetric uniform-moment equation (as named in the spec): see-also; locator missing; not read.
/// - Timoshenko and Gere (1961), Theory of Elastic Stability: see-also; locator missing; not read.
/// - Status: complete.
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

use crate::uncertain::{
    Covariance, Measured, Propagated, Uncertain, UncertainError, Warning, positive_warning,
    range_warning,
};

/// Positive inputs warn at 0; `cw` (index `cw_at`) has a closed limit at 0.
fn ltb_warning<T: Float, const N: usize>(
    values: [T; N],
    deviations: [T; N],
    names: [&'static str; N],
    cw_at: usize,
) -> Option<Warning> {
    let mut positive_values = values;
    let mut positive_devs = deviations;
    if let (Some(v), Some(u)) = (positive_values.get_mut(cw_at), positive_devs.get_mut(cw_at)) {
        *v = T::ONE;
        *u = T::ZERO;
    }
    positive_warning(positive_values, positive_devs, names).or_else(|| {
        range_warning(
            values,
            deviations,
            names,
            [(f64::NEG_INFINITY, f64::INFINITY, false); N],
        )
        .or_else(|| {
            let (v, u) = (values.get(cw_at)?.to_f64(), deviations.get(cw_at)?.to_f64());
            let name = names.get(cw_at)?;
            (u > 0.0 && v - 2.0 * u < 0.0).then_some(Warning {
                kind: crate::uncertain::WarningKind::NearLimit,
                input: name,
            })
        })
    })
}

fn ltb_moment_uncertainty<T: Float>(
    values: [T; 8],
    deviations: [T; 8],
    correlation: Option<[[T; 8]; 8]>,
    full_gradient: bool,
) -> Result<Propagated<T, 8>, UncertainError> {
    let names = ["e", "g", "iy", "j", "cw", "l", "k", "kw"];
    let covariance = Covariance::new(deviations, correlation, names)?;
    let [e_t, g_t, iy_t, j_t, cw_t, span_t, lat_t, warp_t] = values;
    let value = ltb_moment(e_t, g_t, iy_t, j_t, cw_t, span_t, lat_t, warp_t)?;
    let [e, g, iy, j, cw, l, k, kw] = values.map(Float::to_f64);
    let pi = <f64 as Float>::PI;
    let qw2 = (pi / (kw * l)) * (pi / (kw * l));
    let a = g * j + qw2 * e * cw;
    let m = value.to_f64();
    let ecq = e * cw * qw2 / a;
    let gradient = [
        m * (0.5 / e + 0.5 * qw2 * cw / a),
        m * 0.5 * j / a,
        m * 0.5 / iy,
        m * 0.5 * g / a,
        m * 0.5 * qw2 * e / a,
        m * (-1.0 / l - ecq / l),
        -m / k,
        -m * ecq / kw,
    ];
    let warning = ltb_warning(values, deviations, names, 4);
    covariance.finish(value, gradient, warning, full_gradient)
}

fn ltb_length_uncertainty<T: Float>(
    values: [T; 6],
    deviations: [T; 6],
    correlation: Option<[[T; 6]; 6]>,
    full_gradient: bool,
) -> Result<Propagated<T, 6>, UncertainError> {
    let names = ["e", "g", "iy", "j", "cw", "m"];
    let covariance = Covariance::new(deviations, correlation, names)?;
    let [e_t, g_t, iy_t, j_t, cw_t, m_t] = values;
    let value = ltb_length(e_t, g_t, iy_t, j_t, cw_t, m_t)?;
    let [e, g, iy, j, cw, m] = values.map(Float::to_f64);
    let c = cw / iy;
    let gj = g * j;
    let d = libm::sqrt(gj * gj + 4.0 * m * m * c);
    let p = f64::midpoint(gj, d);
    let len = value.to_f64();
    // d(ln P) for a change of gj, m and c; d^2 = gj^2 + 4 m^2 c.
    let lp = |dgj: f64, dm: f64, dc: f64| {
        let dd = (gj * dgj + 4.0 * m * c * dm + 2.0 * m * m * dc) / d;
        f64::midpoint(dgj, dd) / p
    };
    let gradient = [
        len * 0.5 / e,
        len * 0.5 * lp(j, 0.0, 0.0),
        len * (0.5 / iy + 0.5 * lp(0.0, 0.0, -cw / (iy * iy))),
        len * 0.5 * lp(g, 0.0, 0.0),
        len * 0.5 * lp(0.0, 0.0, 1.0 / iy),
        len * (-1.0 / m + 0.5 * lp(0.0, 1.0, 0.0)),
    ];
    let warning = ltb_warning(values, deviations, names, 4);
    covariance.finish(value, gradient, warning, full_gradient)
}

fn ltb_moment_monosymmetric_uncertainty<T: Float>(
    values: [T; 7],
    deviations: [T; 7],
    correlation: Option<[[T; 7]; 7]>,
    full_gradient: bool,
) -> Result<Propagated<T, 7>, UncertainError> {
    let names = ["e", "g", "iy", "j", "cw", "beta_x", "l"];
    let covariance = Covariance::new(deviations, correlation, names)?;
    let [e_t, g_t, iy_t, j_t, cw_t, b_t, l_t] = values;
    let value = ltb_moment_monosymmetric(e_t, g_t, iy_t, j_t, cw_t, b_t, l_t)?;
    let [e, g, iy, j, cw, beta, l] = values.map(Float::to_f64);
    let pi = <f64 as Float>::PI;
    let py = pi * pi * e * iy / (l * l);
    let a = 0.5 * beta;
    let c2 = g * j / py;
    let c = cw / iy + c2;
    let root = libm::sqrt(a * a + c);
    let f = if a >= 0.0 { a + root } else { c / (root - a) };
    let f_a = if a >= 0.0 {
        (root + a) / root
    } else {
        c / (root * (root - a))
    };
    let f_c = 0.5 / root;
    let df = |dpy: f64, da: f64, dc: f64| f * dpy + py * (f_a * da + f_c * dc);
    let gradient = [
        df(py / e, 0.0, -c2 / e),
        df(0.0, 0.0, c2 / g),
        df(py / iy, 0.0, -cw / (iy * iy) - c2 / iy),
        df(0.0, 0.0, c2 / j),
        df(0.0, 0.0, 1.0 / iy),
        df(0.0, 0.5, 0.0),
        df(-2.0 * py / l, 0.0, 2.0 * c2 / l),
    ];
    // `beta_x` is any finite real: it has no limit to warn about.
    let mut warn_values = values;
    let mut warn_devs = deviations;
    if let (Some(v), Some(u)) = (warn_values.get_mut(5), warn_devs.get_mut(5)) {
        *v = T::ONE;
        *u = T::ZERO;
    }
    let warning = ltb_warning(warn_values, warn_devs, names, 4);
    covariance.finish(value, gradient, warning, full_gradient)
}

/// First-order uncertainty for [`ltb_moment`].
///
/// # Usage
/// Moduli share one stress unit; section constants and span use one consistent length unit. One `Measured` argument for each real input, in the plain argument order.
/// A two-standard-deviation interval that leaves the input range gives the `near_limit` warning
/// that names the input; the nominal value must lie inside the range, as in the plain call.
/// # Errors
/// Plain input errors, invalid standard deviations, or a nonfinite derivative.
/// # References
///
/// Same method as `ltb_moment`; see its References.
///
/// # Arithmetic
/// The value has the bits of the plain result; derivatives and covariance use f64 evaluation and are rounded once to `T`.
/// # See also
/// - [`ltb_moment`]: the plain function.
/// # Examples
/// ```
/// use ricemath_stability::{ltb::ltb_moment_u, uncertain::Measured};
/// assert!(ltb_moment_u(Measured::exact(2e5_f32), Measured::exact(8e4), Measured::exact(1e6), Measured::exact(1e4), Measured::exact(1e10), Measured::exact(3000.0), Measured::exact(1.0), Measured::exact(1.0)).is_ok());
/// ```
pub fn ltb_moment_u<T: Float>(
    e: Measured<T>,
    g: Measured<T>,
    iy: Measured<T>,
    j: Measured<T>,
    cw: Measured<T>,
    l: Measured<T>,
    k: Measured<T>,
    kw: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    ltb_moment_uncertainty(
        [
            e.value(),
            g.value(),
            iy.value(),
            j.value(),
            cw.value(),
            l.value(),
            k.value(),
            kw.value(),
        ],
        [
            e.std_dev(),
            g.std_dev(),
            iy.std_dev(),
            j.std_dev(),
            cw.std_dev(),
            l.std_dev(),
            k.std_dev(),
            kw.std_dev(),
        ],
        None,
        false,
    )
    .map(|p| p.output)
}

/// First-order uncertainty and the full gradient for [`ltb_moment`].
///
/// # Usage
/// Takes arrays of values and standard deviations in the plain argument order and an optional
/// correlation matrix (symmetric, diagonal 1, positive semidefinite). The gradient holds the
/// partial derivative of every input, also of an exact input.
/// # Errors
/// Plain input errors, invalid standard deviations or correlations, or a nonfinite derivative.
/// # References
///
/// Same method as `ltb_moment`; see its References.
///
/// # Arithmetic
/// The value has the bits of the plain result; derivatives and covariance use f64 evaluation and are rounded once to `T`.
/// # See also
/// - [`ltb_moment_u`]: one `Measured` argument for each input.
/// # Examples
/// ```
/// use ricemath_stability::ltb::ltb_moment_propagate;
/// assert!(ltb_moment_propagate([2e5_f32, 8e4, 1e6, 1e4, 1e10, 3000.0, 1.0, 1.0], [0.0_f32; 8], None).is_ok());
/// ```
pub fn ltb_moment_propagate<T: Float>(
    values: [T; 8],
    deviations: [T; 8],
    correlation: Option<[[T; 8]; 8]>,
) -> Result<Propagated<T, 8>, UncertainError> {
    ltb_moment_uncertainty(values, deviations, correlation, true)
}

/// First-order uncertainty for [`ltb_length`].
///
/// # Usage
/// Moduli share one stress unit; section constants use one consistent length unit; the moment is force times length. One `Measured` argument for each real input, in the plain argument order.
/// A two-standard-deviation interval that leaves the input range gives the `near_limit` warning
/// that names the input; the nominal value must lie inside the range, as in the plain call.
/// # Errors
/// Plain input errors, invalid standard deviations, or a nonfinite derivative.
/// # References
///
/// Same method as `ltb_length`; see its References.
///
/// # Arithmetic
/// The value has the bits of the plain result; derivatives and covariance use f64 evaluation and are rounded once to `T`.
/// # See also
/// - [`ltb_length`]: the plain function.
/// # Examples
/// ```
/// use ricemath_stability::{ltb::ltb_length_u, uncertain::Measured};
/// assert!(ltb_length_u(Measured::exact(2e5_f32), Measured::exact(8e4), Measured::exact(1e6), Measured::exact(1e4), Measured::exact(1e10), Measured::exact(1e8)).is_ok());
/// ```
pub fn ltb_length_u<T: Float>(
    e: Measured<T>,
    g: Measured<T>,
    iy: Measured<T>,
    j: Measured<T>,
    cw: Measured<T>,
    m: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    ltb_length_uncertainty(
        [
            e.value(),
            g.value(),
            iy.value(),
            j.value(),
            cw.value(),
            m.value(),
        ],
        [
            e.std_dev(),
            g.std_dev(),
            iy.std_dev(),
            j.std_dev(),
            cw.std_dev(),
            m.std_dev(),
        ],
        None,
        false,
    )
    .map(|p| p.output)
}

/// First-order uncertainty and the full gradient for [`ltb_length`].
///
/// # Usage
/// Takes arrays of values and standard deviations in the plain argument order and an optional
/// correlation matrix (symmetric, diagonal 1, positive semidefinite). The gradient holds the
/// partial derivative of every input, also of an exact input.
/// # Errors
/// Plain input errors, invalid standard deviations or correlations, or a nonfinite derivative.
/// # References
///
/// Same method as `ltb_length`; see its References.
///
/// # Arithmetic
/// The value has the bits of the plain result; derivatives and covariance use f64 evaluation and are rounded once to `T`.
/// # See also
/// - [`ltb_length_u`]: one `Measured` argument for each input.
/// # Examples
/// ```
/// use ricemath_stability::ltb::ltb_length_propagate;
/// assert!(ltb_length_propagate([2e5_f32, 8e4, 1e6, 1e4, 1e10, 1e8], [0.0_f32; 6], None).is_ok());
/// ```
pub fn ltb_length_propagate<T: Float>(
    values: [T; 6],
    deviations: [T; 6],
    correlation: Option<[[T; 6]; 6]>,
) -> Result<Propagated<T, 6>, UncertainError> {
    ltb_length_uncertainty(values, deviations, correlation, true)
}

/// First-order uncertainty for [`ltb_moment_monosymmetric`].
///
/// # Usage
/// Moduli share one stress unit; section constants and span use one consistent length unit. One `Measured` argument for each real input, in the plain argument order.
/// A two-standard-deviation interval that leaves the input range gives the `near_limit` warning
/// that names the input; the nominal value must lie inside the range, as in the plain call.
/// # Errors
/// Plain input errors, invalid standard deviations, or a nonfinite derivative.
/// # References
///
/// Same method as `ltb_moment_monosymmetric`; see its References.
///
/// # Arithmetic
/// The value has the bits of the plain result; derivatives and covariance use f64 evaluation and are rounded once to `T`.
/// # See also
/// - [`ltb_moment_monosymmetric`]: the plain function.
/// # Examples
/// ```
/// use ricemath_stability::{ltb::ltb_moment_monosymmetric_u, uncertain::Measured};
/// assert!(ltb_moment_monosymmetric_u(Measured::exact(2e5_f32), Measured::exact(8e4), Measured::exact(1e6), Measured::exact(1e4), Measured::exact(1e10), Measured::exact(0.0), Measured::exact(3000.0)).is_ok());
/// ```
pub fn ltb_moment_monosymmetric_u<T: Float>(
    e: Measured<T>,
    g: Measured<T>,
    iy: Measured<T>,
    j: Measured<T>,
    cw: Measured<T>,
    beta_x: Measured<T>,
    l: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    ltb_moment_monosymmetric_uncertainty(
        [
            e.value(),
            g.value(),
            iy.value(),
            j.value(),
            cw.value(),
            beta_x.value(),
            l.value(),
        ],
        [
            e.std_dev(),
            g.std_dev(),
            iy.std_dev(),
            j.std_dev(),
            cw.std_dev(),
            beta_x.std_dev(),
            l.std_dev(),
        ],
        None,
        false,
    )
    .map(|p| p.output)
}

/// First-order uncertainty and the full gradient for [`ltb_moment_monosymmetric`].
///
/// # Usage
/// Takes arrays of values and standard deviations in the plain argument order and an optional
/// correlation matrix (symmetric, diagonal 1, positive semidefinite). The gradient holds the
/// partial derivative of every input, also of an exact input.
/// # Errors
/// Plain input errors, invalid standard deviations or correlations, or a nonfinite derivative.
/// # References
///
/// Same method as `ltb_moment_monosymmetric`; see its References.
///
/// # Arithmetic
/// The value has the bits of the plain result; derivatives and covariance use f64 evaluation and are rounded once to `T`.
/// # See also
/// - [`ltb_moment_monosymmetric_u`]: one `Measured` argument for each input.
/// # Examples
/// ```
/// use ricemath_stability::ltb::ltb_moment_monosymmetric_propagate;
/// assert!(ltb_moment_monosymmetric_propagate([2e5_f32, 8e4, 1e6, 1e4, 1e10, 0.0, 3000.0], [0.0_f32; 7], None).is_ok());
/// ```
pub fn ltb_moment_monosymmetric_propagate<T: Float>(
    values: [T; 7],
    deviations: [T; 7],
    correlation: Option<[[T; 7]; 7]>,
) -> Result<Propagated<T, 7>, UncertainError> {
    ltb_moment_monosymmetric_uncertainty(values, deviations, correlation, true)
}

#[rustfmt::skip]
#[path = "generated/ltb.rs"]
mod forms;
pub use forms::*;
