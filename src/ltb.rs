//! Elastic lateral-torsional buckling of a doubly symmetric beam under uniform moment.
//!
//! Status: planned. Row `LATERAL-TORSIONAL` writes this module and its test file
//! `tests/ltb.rs`, and sets `status: implemented` in `spec/ltb.yaml`. Nothing else is in this
//! file yet.
//!
//! Items to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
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
