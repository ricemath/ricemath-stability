//! Torsional and flexural-torsional buckling loads of a column with an open section.
//!
//! A column whose shear centre is not the centroid can buckle by twisting, or by bending
//! and twisting together, at a load below the Euler load. `torsional_load` is the pure
//! torsional load. `flexural_torsional_symmetric` is the smaller root for one axis of
//! symmetry. `flexural_torsional_load` is the smallest root of the cubic for a section
//! with no symmetry. The functions are unit-neutral.
//!
//! Operation order (the fixtures were measured with it):
//!
//! ```text
//! torsional_load: q = pi / l_z;  (g * j + q * q * e * cw) / r0 / r0
//! flexural_torsional_symmetric: d = hypot(py - pz, 2 * sqrt(1 - h) * sqrt(py) * sqrt(pz))
//!     w = (py + pz) + d;  2 * (py / w) * pz
//! flexural_torsional_load: m = min(min(px, py), pz);  xr = px / m; yr = py / m; zr = pz / m
//!     a = (x0 / r0) * (x0 / r0);  b = (y0 / r0) * (y0 / r0);  a + b >= 1: InvalidInput "r0"
//!     f(t) = (t - xr) * (t - yr) * (t - zr) - t * t * (a * (t - yr) + b * (t - xr))
//!     (f(0) < 0 <= f(1))  t = bisect(f, 0, 1);  t * m
//! ```

use crate::error::{Error, check_finite, check_nonnegative, check_positive, finite, invalid};
use crate::float::Float;
use crate::solve::bisect;

/// Tells you the force at which a thin open section, such as an angle or a channel, starts to twist along its length.
///
/// The pure torsional buckling load `(G J + pi^2 E C_w / l_z^2) / r0^2`.
///
/// # Usage
///
/// Use for pure twisting of an open section; use [`flexural_torsional_load`] when
/// bending and twisting are coupled. Use consistent force and length units:
/// `e` (elastic modulus) and `g` (shear modulus) have units force/length²,
/// `j` (St. Venant torsion constant) length⁴, `cw` (warping constant) length⁶,
/// and `l_z` (effective torsional length) and `r0` (polar radius about the shear
/// centre) length. The result is a force. All inputs must be finite and positive,
/// except `cw`, which may be zero. Do not use a centroidal radius in place of `r0`
/// or mix length units between the section constants and the effective length.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for nonfinite or nonpositive `e`, `g`, `j`,
/// `l_z` or `r0`, or for nonfinite or negative `cw`.
/// Returns [`Error::NotFinite`] if the computed load is nonfinite, including overflow.
///
/// # Examples
///
/// ```
/// use ricemath_stability::torsional_load;
/// // Moduli in N/mm², J in mm⁴, lengths in mm; no warping (Cw = 0).
/// let p = torsional_load(2.0 * 80_000.0_f64, 80_000.0, 2.0, 0.0, 3_000.0, 4.0).unwrap();
/// assert_eq!(p, 80_000.0 * 2.0 / 4.0 / 4.0); // N
/// ```
///
/// # How it fits
///
/// Use the result as `pz` in [`flexural_torsional_symmetric`] or [`flexural_torsional_load`]. Get the bending loads from [`crate::euler_load`]. Method: [torsion](https://en.wikipedia.org/wiki/Torsion_%28mechanics%29) of an open section, with a warping term.
///
/// # See also
///
/// - [`flexural_torsional_symmetric`]: coupled load for one axis of symmetry.
/// - [`flexural_torsional_load`]: coupled load for a section with no symmetry.
/// - [`euler_load`](crate::euler_load): pure flexural buckling load.
///
/// # References
///
/// - Kind: textbook. Method: `docs/methods/torsional.md#torsional_load`.
/// - Timoshenko and Gere (1961), Theory of Elastic Stability: formula; locator missing; not read.
/// - Status: open gap, see docs/missing-citations.txt.
///
/// # Arithmetic
/// Caller-type arithmetic: every operation is evaluated in `T` (`f32` or `f64`); the returned value is the last rounded result and no wider type is used.
/// # Example in `f32`
/// ```
/// use ricemath_stability::torsional_load;
/// assert!(torsional_load(200e9_f32, 80e9, 1e-8, 1e-9, 4.0, 0.1).is_ok());
/// ```
pub fn torsional_load<T: Float>(e: T, g: T, j: T, cw: T, l_z: T, r0: T) -> Result<T, Error> {
    check_positive("e", e)?;
    check_positive("g", g)?;
    check_positive("j", j)?;
    check_nonnegative("cw", cw)?;
    check_positive("l_z", l_z)?;
    check_positive("r0", r0)?;
    let q = T::PI / l_z;
    finite((g * j + q * q * e * cw) / r0 / r0)
}

/// Tells you the buckling force of a column that bends and twists together, when the section has one line of symmetry.
///
/// The smaller flexural-torsional buckling load of a section with one axis of symmetry.
///
/// The load is the smaller root of `h P^2 - (Py + Pz) P + Py Pz = 0`, with
/// `h = 1 - y0^2 / r0^2`.
///
/// # Usage
///
/// Use for bending and twisting coupled about one symmetry axis; use
/// [`flexural_torsional_load`] when both shear centre offsets are needed.
/// `py` is the Euler flexural load and `pz` the pure torsional load; both must be
/// finite and positive, in the same force units as the result. The dimensionless
/// `h` must be finite in `(0, 1]`. Compute it with `y0` and `r0` in the same length
/// units. Do not pass a flexural load as `pz` or set `h` to zero; `h = 1` is valid
/// and gives the smaller of the two loads, including when they are equal.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for nonfinite or nonpositive `py` or `pz`,
/// or for nonfinite `h` or `h` outside `(0, 1]`.
/// Returns [`Error::NotFinite`] if the computed load is nonfinite, including overflow.
///
/// # Examples
///
/// ```
/// use ricemath_stability::flexural_torsional_symmetric;
/// // Loads in kN; h = 1 means no coupling from the shear centre offset.
/// let p = flexural_torsional_symmetric(5.0_f64, 5.0, 1.0).unwrap();
/// assert_eq!(p, 5.0); // kN, the common flexural and torsional load
/// ```
///
/// # How it fits
///
/// Get `py` from [`crate::euler_load`] and `pz` from [`torsional_load`]. For a section with no axis of symmetry, use [`flexural_torsional_load`]. Method: the smaller root of a quadratic equation, from [buckling](https://en.wikipedia.org/wiki/Buckling) theory.
///
/// # See also
///
/// - [`torsional_load`]: computes the pure torsional input `pz`.
/// - [`euler_load`](crate::euler_load): computes the flexural input `py`.
/// - [`flexural_torsional_load`]: includes both shear centre offsets.
///
/// # References
///
/// - Kind: textbook. Method: `docs/methods/torsional.md#flexural_torsional_symmetric`.
/// - Timoshenko and Gere (1961), Theory of Elastic Stability: formula; locator missing; not read.
/// - Status: open gap, see docs/missing-citations.txt.
///
/// # Arithmetic
/// Caller-type arithmetic: every operation is evaluated in `T` (`f32` or `f64`); the returned value is the last rounded result and no wider type is used.
/// # Example in `f32`
/// ```
/// use ricemath_stability::flexural_torsional_symmetric;
/// assert!(flexural_torsional_symmetric(100.0_f32, 200.0, 0.5).is_ok());
/// ```
pub fn flexural_torsional_symmetric<T: Float>(py: T, pz: T, h: T) -> Result<T, Error> {
    check_positive("py", py)?;
    check_positive("pz", pz)?;
    check_positive("h", h)?;
    if h > T::ONE {
        return Err(invalid("h", "must be at most 1"));
    }
    let d = (py - pz).hypot(T::TWO * (T::ONE - h).sqrt() * py.sqrt() * pz.sqrt());
    let w = (py + pz) + d;
    finite(T::TWO * (py / w) * pz)
}

/// Tells you the buckling force of a column that bends and twists together, when the section has no line of symmetry.
///
/// The smallest flexural-torsional buckling load of a section with no axis of symmetry.
///
/// The load is the smallest root of
/// `r0^2 (P - Px)(P - Py)(P - Pz) - P^2 x0^2 (P - Py) - P^2 y0^2 (P - Px) = 0`.
/// The cubic is scaled by `min(Px, Py, Pz)` and solved by bisection on `[0, 1]`.
///
/// # Usage
///
/// Use for coupled bending and twisting with no section symmetry; use
/// [`flexural_torsional_symmetric`] for the coupled pair with one symmetry axis.
/// `px` and `py` are Euler loads about the principal axes; `pz` is the pure
/// torsional load. All must be finite and positive, in the result's force units.
/// `x0` and `y0` are finite signed shear centre offsets from the centroid; positive
/// finite `r0` is the polar radius about the shear centre, all in one length unit.
/// Require `r0² > x0² + y0²`; equality is invalid. Do not substitute a flexural load
/// for `pz`. Zero offsets are valid and give `min(px, py, pz)`.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for nonfinite or nonpositive `px`, `py`, `pz`
/// or `r0`, nonfinite `x0` or `y0`, or offsets with
/// `(x0 / r0)² + (y0 / r0)² >= 1` in the working type.
/// Returns [`Error::NotFinite`] if the computed load is nonfinite, including overflow.
/// Returns [`Error::NotConverged`] if numerical evaluation fails to bracket the
/// root, gives NaN during bisection, or exhausts the iteration limit.
///
/// # Examples
///
/// ```
/// use ricemath_stability::flexural_torsional_load;
/// // Loads in kN, offsets and radius in cm; shear centre at the centroid.
/// let p = flexural_torsional_load(3.0_f64, 5.0, 4.0, 0.0, 0.0, 2.0).unwrap();
/// assert_eq!(p, 3.0); // kN, min(Px, Py, Pz) when the offsets vanish
/// ```
///
/// # How it fits
///
/// Get `px` and `py` from [`crate::euler_load`] and `pz` from [`torsional_load`]. With one axis of symmetry, [`flexural_torsional_symmetric`] is simpler. Method: the lowest root of a cubic equation, found by [bisection](https://en.wikipedia.org/wiki/Bisection_method).
///
/// # See also
///
/// - [`torsional_load`]: computes the pure torsional input `pz`.
/// - [`euler_load`](crate::euler_load): computes each flexural input `px` and `py`.
/// - [`flexural_torsional_symmetric`]: solves the coupled pair for one symmetry axis.
///
/// # References
///
/// - Kind: textbook. Method: `docs/methods/torsional.md#flexural_torsional_load`.
/// - Timoshenko and Gere (1961), Theory of Elastic Stability: formula; locator missing; not read.
/// - Status: open gap, see docs/missing-citations.txt.
///
/// # Arithmetic
/// Caller-type arithmetic: every operation is evaluated in `T` (`f32` or `f64`); the returned value is the last rounded result and no wider type is used.
/// # Example in `f32`
/// ```
/// use ricemath_stability::flexural_torsional_load;
/// assert!(flexural_torsional_load(300.0_f32, 100.0, 200.0, 0.0, 0.05, 0.1).is_ok());
/// ```
pub fn flexural_torsional_load<T: Float>(
    px: T,
    py: T,
    pz: T,
    x0: T,
    y0: T,
    r0: T,
) -> Result<T, Error> {
    check_positive("px", px)?;
    check_positive("py", py)?;
    check_positive("pz", pz)?;
    check_finite("x0", x0)?;
    check_finite("y0", y0)?;
    check_positive("r0", r0)?;
    let m = px.min(py).min(pz);
    let xr = px / m;
    let yr = py / m;
    let zr = pz / m;
    let a = (x0 / r0) * (x0 / r0);
    let b = (y0 / r0) * (y0 / r0);
    if a + b >= T::ONE {
        return Err(invalid("r0", "must satisfy r0^2 > x0^2 + y0^2"));
    }
    let f = |t: T| (t - xr) * (t - yr) * (t - zr) - t * t * (a * (t - yr) + b * (t - xr));
    finite(bisect(f, T::ZERO, T::ONE)? * m)
}

use crate::uncertain::{
    Covariance, Measured, Propagated, Unavailable, Uncertain, UncertainError, Warning, near_seam,
    positive_warning, range_warning, seam_result, warning,
};

fn unavailable<T>(reason: &'static str) -> Result<T, UncertainError> {
    Err(UncertainError::Unavailable(Unavailable { reason }))
}

fn flexural_torsional_symmetric_uncertainty<T: Float>(
    values: [T; 3],
    deviations: [T; 3],
    correlation: Option<[[T; 3]; 3]>,
    full_gradient: bool,
) -> Result<Propagated<T, 3>, UncertainError> {
    let names = ["py", "pz", "h"];
    let covariance = Covariance::new(deviations, correlation, names)?;
    let [load_y, load_z, h_t] = values;
    let value = flexural_torsional_symmetric(load_y, load_z, h_t)?;
    let [py, pz, h] = values.map(Float::to_f64);
    let u_h = deviations[2];
    let warn = positive_warning(
        [load_y, load_z],
        [deviations[0], deviations[1]],
        ["py", "pz"],
    )
    .or_else(|| range_warning([h_t], [u_h], ["h"], [(0.0, 1.0, false)]));
    let c = 1.0 - h;
    let d = libm::sqrt((py - pz) * (py - pz) + 4.0 * c * py * pz);
    let n = 2.0 * py * pz;
    let w = py + pz + d;
    if c > 0.0 {
        // `d` is positive here: the formula is smooth, with no seam.
        let da = ((py - pz) + 2.0 * c * pz) / d;
        let db = ((pz - py) + 2.0 * c * py) / d;
        let dh = -2.0 * py * pz / d;
        let gradient = [
            (2.0 * pz * w - n * (1.0 + da)) / (w * w),
            (2.0 * py * w - n * (1.0 + db)) / (w * w),
            -n * dh / (w * w),
        ];
        return covariance.finish(value, gradient, warn, full_gradient);
    }
    // h = 1: the result is min(py, pz), with a corner at py = pz.
    let near = py.to_bits() == pz.to_bits() || near_seam(&covariance, py - pz, [1.0, -1.0, 0.0]);
    if near && (u_h > T::ZERO || full_gradient) {
        return unavailable(
            "h: the slope in h is infinite at h = 1 where py = pz, and py = pz is within two standard deviations",
        );
    }
    let h_slope = if d > 0.0 {
        2.0 * n * py * pz / (d * w * w)
    } else {
        0.0
    };
    let (own, other) = if py < pz {
        ([1.0, 0.0, h_slope], [0.0, 1.0, 0.0])
    } else {
        ([0.0, 1.0, h_slope], [1.0, 0.0, 0.0])
    };
    if near {
        return seam_result(
            &covariance,
            value,
            [own, other],
            0.0,
            0.0,
            "py",
            full_gradient,
        );
    }
    covariance.finish(value, own, warn, full_gradient)
}

/// First-order uncertainty for [`flexural_torsional_symmetric`].
///
/// # Usage
/// The loads share one unit. For `h < 1` the result is smooth. At `h = 1` the result is
/// `min(py, pz)`: within two standard deviations of `py = pz` it has a corner, and the result
/// carries the `near_limit` warning with the larger one-sided standard deviation. The slope in `h`
/// is infinite at `h = 1` where `py = pz`: with a standard deviation on `h` the result is unavailable
/// there. One `Measured` argument for each real input, in the plain argument order.
/// # Errors
/// Plain input errors, invalid standard deviations, or a result that is unavailable with a reason.
/// # References
///
/// Same method as `flexural_torsional_symmetric`; see its References.
///
/// # Arithmetic
/// The value has the bits of the plain result; derivatives and covariance use f64 evaluation and are rounded once to `T`.
/// # See also
/// - [`flexural_torsional_symmetric`]: the plain function.
/// # Examples
/// ```
/// use ricemath_stability::{torsional::flexural_torsional_symmetric_u, uncertain::Measured};
/// assert!(flexural_torsional_symmetric_u(Measured::exact(100.0_f32), Measured::exact(150.0), Measured::exact(0.8)).is_ok());
/// ```
pub fn flexural_torsional_symmetric_u<T: Float>(
    py: Measured<T>,
    pz: Measured<T>,
    h: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    flexural_torsional_symmetric_uncertainty(
        [py.value(), pz.value(), h.value()],
        [py.std_dev(), pz.std_dev(), h.std_dev()],
        None,
        false,
    )
    .map(|r| r.output)
}

/// First-order uncertainty for [`flexural_torsional_symmetric`] with the full gradient.
///
/// # Usage
/// Takes arrays of values and standard deviations in the plain argument order and an optional
/// correlation matrix. The gradient holds the partial derivative of every input, also of an exact input.
/// # Errors
/// A matrix that is not symmetric, has a diagonal other than 1 or is not positive semidefinite;
/// plain input errors; invalid standard deviations; a nonfinite slope.
/// # References
///
/// Same method as `flexural_torsional_symmetric`; see its References.
///
/// # Arithmetic
/// The value has the bits of the plain result; derivatives use f64 evaluation and are rounded once to `T`.
/// # See also
/// - [`flexural_torsional_symmetric_u`]: one `Measured` argument for each input.
/// # Examples
/// ```
/// use ricemath_stability::torsional::flexural_torsional_symmetric_propagate;
/// assert!(flexural_torsional_symmetric_propagate([100.0_f32, 150.0, 0.8], [0.0; 3], None).is_ok());
/// ```
pub fn flexural_torsional_symmetric_propagate<T: Float>(
    values: [T; 3],
    deviations: [T; 3],
    correlation: Option<[[T; 3]; 3]>,
) -> Result<Propagated<T, 3>, UncertainError> {
    flexural_torsional_symmetric_uncertainty(values, deviations, correlation, true)
}

/// Decoupled modes (`x0 = y0 = 0`): the result is the smallest load, a corner at ties.
fn decoupled_minimum<T: Float>(
    covariance: &Covariance<6>,
    loads: [f64; 3],
    value: T,
    warn: Option<Warning>,
    full_gradient: bool,
) -> Result<Propagated<T, 6>, UncertainError> {
    let p = value.to_f64();
    // Decoupled modes: the result is the smallest of the three loads, a corner at ties.
    // The root moves with x0^2 and y0^2, so its slope in x0, y0 and r0 is 0.
    let mut unit = [[0.0; 6]; 3];
    for (i, row) in unit.iter_mut().enumerate() {
        if let Some(entry) = row.get_mut(i) {
            *entry = 1.0;
        }
    }
    let own_index = loads
        .iter()
        .position(|&x| x.to_bits() == p.to_bits())
        .unwrap_or(0);
    let own = unit.get(own_index).copied().unwrap_or([0.0; 6]);
    let mut other: Option<[f64; 6]> = None;
    let mut widest = 0.0;
    for (j, row) in unit.iter().enumerate() {
        if j == own_index {
            continue;
        }
        let (Some(&lj), Some(&li)) = (loads.get(j), loads.get(own_index)) else {
            continue;
        };
        let mut difference = [0.0; 6];
        for ((d, a), b) in difference.iter_mut().zip(row).zip(&own) {
            *d = a - b;
        }
        if near_seam(covariance, lj - li, difference) {
            let width = covariance.deviation(*row);
            if other.is_none() || width > widest {
                widest = width;
                other = Some(*row);
            }
        }
    }
    match other {
        Some(side) => seam_result(
            covariance,
            value,
            [own, side],
            0.0,
            0.0,
            "px",
            full_gradient,
        ),
        None => covariance.finish(value, own, warn, full_gradient),
    }
}

fn flexural_torsional_load_uncertainty<T: Float>(
    values: [T; 6],
    deviations: [T; 6],
    correlation: Option<[[T; 6]; 6]>,
    full_gradient: bool,
) -> Result<Propagated<T, 6>, UncertainError> {
    let names = ["px", "py", "pz", "x0", "y0", "r0"];
    let covariance = Covariance::new(deviations, correlation, names)?;
    let [lx, ly, lz, x0_t, y0_t, r0_t] = values;
    let value = flexural_torsional_load(lx, ly, lz, x0_t, y0_t, r0_t)?;
    let [px, py, pz, x0, y0, r0] = values.map(Float::to_f64);
    let [ux, uy, uz, _, _, u_r0] = deviations;
    let p = value.to_f64();
    let rho = (x0 * x0 + y0 * y0) / (r0 * r0);
    // The limit x0^2 + y0^2 < r0^2 is a limit of the ratio rho < 1, with its own deviation.
    let rho_u = covariance.deviation([
        0.0,
        0.0,
        0.0,
        2.0 * x0 / (r0 * r0),
        2.0 * y0 / (r0 * r0),
        -2.0 * rho / r0,
    ]);
    let warn = positive_warning(
        [lx, ly, lz, r0_t],
        [ux, uy, uz, u_r0],
        ["px", "py", "pz", "r0"],
    )
    .or_else(|| (rho_u > 0.0 && rho + 2.0 * rho_u >= 1.0).then(|| warning("r0")));
    if rho.abs() <= 0.0 {
        return decoupled_minimum(&covariance, [px, py, pz], value, warn, full_gradient);
    }
    // Implicit derivative of g(P) = (P-px)(P-py)(P-pz) - P^2 (a (P-py) + b (P-px)) = 0.
    let (a, b) = (x0 * x0 / (r0 * r0), y0 * y0 / (r0 * r0));
    let g_p = (p - py) * (p - pz) + (p - px) * (p - pz) + (p - px) * (p - py)
        - 2.0 * p * (a * (p - py) + b * (p - px))
        - p * p * (a + b);
    if g_p.abs() <= 0.0 || !g_p.is_finite() {
        return unavailable(
            "px, py, pz: the lowest root is a double root, so the slope has no single value",
        );
    }
    let g_x = [
        -(p - py) * (p - pz) + b * p * p,
        -(p - px) * (p - pz) + a * p * p,
        -(p - px) * (p - py),
        -p * p * (p - py) * 2.0 * x0 / (r0 * r0),
        -p * p * (p - px) * 2.0 * y0 / (r0 * r0),
        2.0 * p * p * (a * (p - py) + b * (p - px)) / r0,
    ];
    covariance.finish(value, g_x.map(|g| -g / g_p), warn, full_gradient)
}

/// First-order uncertainty for [`flexural_torsional_load`].
///
/// # Usage
/// The loads share one unit and `x0`, `y0`, `r0` one length unit. The derivative is the implicit
/// derivative of the cubic at its lowest root. With `x0 = y0 = 0` the modes are decoupled and the
/// result is the smallest load: within two standard deviations of a tie it has a corner and the
/// result carries the `near_limit` warning with the larger one-sided standard deviation. A
/// two-standard-deviation interval of `(x0^2 + y0^2)/r0^2` that reaches 1 gives the `near_limit`
/// warning. One `Measured` argument for each real input, in the plain argument order.
/// # Errors
/// Plain input errors, invalid standard deviations, or a result that is unavailable with a reason.
/// # References
///
/// Same method as `flexural_torsional_load`; see its References.
///
/// # Arithmetic
/// The value has the bits of the plain result; derivatives and covariance use f64 evaluation and are rounded once to `T`.
/// # See also
/// - [`flexural_torsional_load`]: the plain function.
/// # Examples
/// ```
/// use ricemath_stability::{torsional::flexural_torsional_load_u, uncertain::Measured};
/// assert!(flexural_torsional_load_u(Measured::exact(100.0_f32), Measured::exact(150.0), Measured::exact(200.0), Measured::exact(10.0), Measured::exact(5.0), Measured::exact(50.0)).is_ok());
/// ```
pub fn flexural_torsional_load_u<T: Float>(
    px: Measured<T>,
    py: Measured<T>,
    pz: Measured<T>,
    x0: Measured<T>,
    y0: Measured<T>,
    r0: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    flexural_torsional_load_uncertainty(
        [
            px.value(),
            py.value(),
            pz.value(),
            x0.value(),
            y0.value(),
            r0.value(),
        ],
        [
            px.std_dev(),
            py.std_dev(),
            pz.std_dev(),
            x0.std_dev(),
            y0.std_dev(),
            r0.std_dev(),
        ],
        None,
        false,
    )
    .map(|r| r.output)
}

/// First-order uncertainty for [`flexural_torsional_load`] with the full gradient.
///
/// # Usage
/// Takes arrays of values and standard deviations in the plain argument order and an optional
/// correlation matrix. The gradient holds the partial derivative of every input, also of an exact input.
/// # Errors
/// A matrix that is not symmetric, has a diagonal other than 1 or is not positive semidefinite;
/// plain input errors; invalid standard deviations; a nonfinite slope.
/// # References
///
/// Same method as `flexural_torsional_load`; see its References.
///
/// # Arithmetic
/// The value has the bits of the plain result; derivatives use f64 evaluation and are rounded once to `T`.
/// # See also
/// - [`flexural_torsional_load_u`]: one `Measured` argument for each input.
/// # Examples
/// ```
/// use ricemath_stability::torsional::flexural_torsional_load_propagate;
/// assert!(flexural_torsional_load_propagate([100.0_f32, 150.0, 200.0, 10.0, 5.0, 50.0], [0.0; 6], None).is_ok());
/// ```
pub fn flexural_torsional_load_propagate<T: Float>(
    values: [T; 6],
    deviations: [T; 6],
    correlation: Option<[[T; 6]; 6]>,
) -> Result<Propagated<T, 6>, UncertainError> {
    flexural_torsional_load_uncertainty(values, deviations, correlation, true)
}

fn torsional_load_uncertainty<T: Float>(
    values: [T; 6],
    deviations: [T; 6],
    correlation: Option<[[T; 6]; 6]>,
    full_gradient: bool,
) -> Result<Propagated<T, 6>, UncertainError> {
    let names = ["e", "g", "j", "cw", "l_z", "r0"];
    let covariance = Covariance::new(deviations, correlation, names)?;
    let [e_t, g_t, j_t, cw_t, l_t, r_t] = values;
    let value = torsional_load(e_t, g_t, j_t, cw_t, l_t, r_t)?;
    let [e, g, j, cw, lz, r0] = values.map(Float::to_f64);
    let [u_e, u_g, u_j, u_cw, u_l, u_r] = deviations;
    let pi = <f64 as Float>::PI;
    let q2 = (pi / lz) * (pi / lz);
    let p = value.to_f64();
    let r2 = r0 * r0;
    let gradient = [
        q2 * cw / r2,
        j / r2,
        g / r2,
        q2 * e / r2,
        -2.0 * q2 * e * cw / (lz * r2),
        -2.0 * p / r0,
    ];
    // `cw` has a closed limit at 0; the other inputs are positive.
    let warning = positive_warning(
        [e_t, g_t, j_t, l_t, r_t],
        [u_e, u_g, u_j, u_l, u_r],
        ["e", "g", "j", "l_z", "r0"],
    )
    .or_else(|| range_warning([cw_t], [u_cw], ["cw"], [(0.0, f64::INFINITY, false)]));
    covariance.finish(value, gradient, warning, full_gradient)
}

/// First-order uncertainty for [`torsional_load`].
///
/// # Usage
/// Moduli share one stress unit; section constants and lengths use one consistent length unit. One `Measured` argument for each real input, in the plain argument order.
/// A two-standard-deviation interval that leaves the input range gives the `near_limit` warning
/// that names the input; the nominal value must lie inside the range, as in the plain call.
/// # Errors
/// Plain input errors, invalid standard deviations, or a nonfinite derivative.
/// # References
///
/// Same method as `torsional_load`; see its References.
///
/// # Arithmetic
/// The value has the bits of the plain result; derivatives and covariance use f64 evaluation and are rounded once to `T`.
/// # See also
/// - [`torsional_load`]: the plain function.
/// # Examples
/// ```
/// use ricemath_stability::{torsional::torsional_load_u, uncertain::Measured};
/// assert!(torsional_load_u(Measured::exact(2e5_f32), Measured::exact(8e4), Measured::exact(1e4), Measured::exact(1e10), Measured::exact(3000.0), Measured::exact(50.0)).is_ok());
/// ```
pub fn torsional_load_u<T: Float>(
    e: Measured<T>,
    g: Measured<T>,
    j: Measured<T>,
    cw: Measured<T>,
    l_z: Measured<T>,
    r0: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    torsional_load_uncertainty(
        [
            e.value(),
            g.value(),
            j.value(),
            cw.value(),
            l_z.value(),
            r0.value(),
        ],
        [
            e.std_dev(),
            g.std_dev(),
            j.std_dev(),
            cw.std_dev(),
            l_z.std_dev(),
            r0.std_dev(),
        ],
        None,
        false,
    )
    .map(|p| p.output)
}

/// First-order uncertainty and the full gradient for [`torsional_load`].
///
/// # Usage
/// Takes arrays of values and standard deviations in the plain argument order and an optional
/// correlation matrix (symmetric, diagonal 1, positive semidefinite). The gradient holds the
/// partial derivative of every input, also of an exact input.
/// # Errors
/// Plain input errors, invalid standard deviations or correlations, or a nonfinite derivative.
/// # References
///
/// Same method as `torsional_load`; see its References.
///
/// # Arithmetic
/// The value has the bits of the plain result; derivatives and covariance use f64 evaluation and are rounded once to `T`.
/// # See also
/// - [`torsional_load_u`]: one `Measured` argument for each input.
/// # Examples
/// ```
/// use ricemath_stability::torsional::torsional_load_propagate;
/// assert!(torsional_load_propagate([2e5_f32, 8e4, 1e4, 1e10, 3000.0, 50.0], [0.0_f32; 6], None).is_ok());
/// ```
pub fn torsional_load_propagate<T: Float>(
    values: [T; 6],
    deviations: [T; 6],
    correlation: Option<[[T; 6]; 6]>,
) -> Result<Propagated<T, 6>, UncertainError> {
    torsional_load_uncertainty(values, deviations, correlation, true)
}
