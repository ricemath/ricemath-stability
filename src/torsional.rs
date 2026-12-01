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

/// The pure torsional buckling load `(G J + pi^2 E C_w / l_z^2) / r0^2`.
///
/// `e` is the modulus of elasticity, `g` the shear modulus, `j` the St. Venant torsion
/// constant, `cw` the warping constant, `l_z` the effective length for torsion and `r0` the
/// polar radius of gyration about the shear centre.
///
/// # Errors
///
/// `InvalidInput` `"e"`, `"g"`, `"j"`, `"l_z"` or `"r0"` when the value is not finite and
/// greater than 0; `"cw"` when `cw` is not finite and not negative; `NotFinite` when the
/// load overflows the type.
///
/// # Example
///
/// ```
/// use ricemath_stability::torsional::torsional_load;
/// // No warping (Cw = 0): P = G J / r0^2.
/// let p = torsional_load(1.0_f64, 80_000.0, 2.0, 0.0, 3_000.0, 4.0).unwrap();
/// assert_eq!(p, 80_000.0 * 2.0 / 4.0 / 4.0);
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

/// The smaller flexural-torsional buckling load of a section with one axis of symmetry.
///
/// The load is the smaller root of `h P^2 - (Py + Pz) P + Py Pz = 0`, with
/// `h = 1 - y0^2 / r0^2`. `py` and `pz` are the Euler loads about the two principal axes.
///
/// # Errors
///
/// `InvalidInput` `"py"` or `"pz"` when the value is not finite and > 0; `"h"` when `h` is
/// not finite, not greater than 0, or greater than 1; `NotFinite` when the load overflows
/// the type.
///
/// # Example
///
/// ```
/// use ricemath_stability::torsional::flexural_torsional_symmetric;
/// // h = 1 (the shear centre is on a principal axis through the centroid): min(Py, Pz).
/// let equal = flexural_torsional_symmetric(5.0_f64, 5.0, 1.0).unwrap();
/// assert_eq!(equal, 5.0);
/// let p = flexural_torsional_symmetric(4.0_f64, 9.0, 1.0).unwrap();
/// assert!((p - 4.0).abs() <= 4.0 * f64::EPSILON * 4.0);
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

/// The smallest flexural-torsional buckling load of a section with no axis of symmetry.
///
/// The load is the smallest root of
/// `r0^2 (P - Px)(P - Py)(P - Pz) - P^2 x0^2 (P - Py) - P^2 y0^2 (P - Px) = 0`.
/// `px`, `py` and `pz` are the Euler loads, `x0` and `y0` the shear centre coordinates from
/// the centroid, and `r0` the polar radius of gyration about the shear centre. The cubic is
/// scaled by `min(Px, Py, Pz)` and the root is found by bisection on `[0, 1]`.
///
/// # Errors
///
/// `InvalidInput` `"px"`, `"py"` or `"pz"` when the value is not finite and > 0; `"x0"` or
/// `"y0"` when the value is not finite; `"r0"` when `r0` is not finite and > 0, or when
/// `r0^2 <= x0^2 + y0^2`; `NotFinite` when the load overflows the type; `NotConverged` when
/// the root search fails (it does not for valid inputs).
///
/// # Example
///
/// ```
/// use ricemath_stability::torsional::flexural_torsional_load;
/// // The shear centre is at the centroid, so the load is min(Px, Py, Pz).
/// let p = flexural_torsional_load(3.0_f64, 5.0, 4.0, 0.0, 0.0, 2.0).unwrap();
/// assert_eq!(p, 3.0);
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
