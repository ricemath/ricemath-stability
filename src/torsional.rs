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
