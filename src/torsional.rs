//! Torsional and flexural-torsional buckling loads of a column with an open section.
//!
//! Status: planned. Row `TORSIONAL-BUCKLING` writes this module and its test file
//! `tests/torsional.rs`, and sets `status: implemented` in `spec/torsional.yaml`. Nothing else
//! is in this file yet.
//!
//! Items to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn torsional_load<T: Float>(e: T, g: T, j: T, cw: T, l_z: T, r0: T) -> Result<T, Error>
//! pub fn flexural_torsional_symmetric<T: Float>(py: T, pz: T, h: T) -> Result<T, Error>
//! pub fn flexural_torsional_load<T: Float>(px: T, py: T, pz: T, x0: T, y0: T, r0: T) -> Result<T, Error>
//! ```
//!
//! `torsional_load` is `P_z = (G J + pi^2 E C_w / l_z^2) / r0^2` (`j` the St. Venant torsion
//! constant, `cw` the warping constant, `l_z` the effective length for torsion, `r0` the polar
//! radius of gyration about the shear centre). `flexural_torsional_symmetric` is the smaller
//! root of `h P^2 - (Py + Pz) P + Py Pz = 0` (one axis of symmetry, `h = 1 - y0^2 / r0^2`).
//! `flexural_torsional_load` is the smallest root of the cubic of a section without symmetry
//! (`x0`, `y0` the shear centre coordinates from the centroid):
//! `r0^2 (P - Px)(P - Py)(P - Pz) - P^2 x0^2 (P - Py) - P^2 y0^2 (P - Px) = 0`.
//! Method (this order; the fixtures were measured with it):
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
//!
//! Inputs, in this order: `torsional_load`: `e`, `g`, `j` finite and > 0, `cw`
//! finite and >= 0, `l_z`, `r0` finite and > 0 (`InvalidInput` with the argument name).
//! `flexural_torsional_symmetric`: `py`, `pz` finite and > 0; `h` finite, > 0 and <= 1
//! (`"h"`). `flexural_torsional_load`: `px`, `py`, `pz` finite and > 0; `x0`, `y0` finite;
//! `r0` finite and > 0, and `r0^2 > x0^2 + y0^2` (`"r0"`).
//!
//! Fixture rows: `args` in the order of the signature, `index` 0.
//!
//! Use the crate-internal helpers `crate::error::{invalid, check_finite, check_positive,
//! check_nonnegative, finite}` for the input checks and the result check (`finite` gives
//! `NotFinite` for a result that overflows the type), and `crate::solve::bisect` for a root
//! search. No slice indexing in `src/` (the lint `indexing_slicing` is an error).
