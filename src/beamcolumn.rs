//! Moment amplification of an elastic pinned beam-column: the ratio of the largest moment
//! with the axial load to the largest moment without it.
//!
//! Status: planned. Row `BEAM-COLUMN-AMPLIFICATION` writes this module and its test file
//! `tests/beamcolumn.rs`, and sets `status: implemented` in `spec/beamcolumn.yaml`. Nothing
//! else is in this file yet.
//!
//! Items to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn amplification_uniform_load<T: Float>(p: T) -> Result<T, Error>
//! pub fn amplification_point_load<T: Float>(p: T) -> Result<T, Error>
//! pub fn amplification_end_moments<T: Float>(p: T, beta: T) -> Result<T, Error>
//! ```
//!
//! `p = P / P_e` is the axial load over the Euler load of the pinned member, and
//! `u = (pi / 2) sqrt(p)` (`k L = 2 u`). The exact amplifications are: a uniform load,
//! `2 (sec u - 1) / u^2`; a point load at mid-span, `tan u / u`; end moments `M_A = beta M_B`
//! (`|M_B|` the larger), `sqrt(beta^2 - 2 beta cos 2u + 1) / sin 2u` when the largest moment is
//! inside the span (`beta > cos 2u`), else 1. Stable forms (no cancellation near `p = 0`):
//! `2 (sec u - 1) / u^2 = (sin(u/2) / (u/2))^2 / cos u` and
//! `beta^2 - 2 beta cos 2u + 1 = (1 - beta)^2 + 4 beta sin^2 u`, `sin 2u = 2 sin u cos u`.
//! Method (this order; the fixtures were measured with it):
//!
//! ```text
//! u = pi/2 * sqrt(p)
//! amplification_uniform_load: h = u * 0.5;  s = sin(h) / h for h > 0, else 1;  s * s / cos(u)
//! amplification_point_load:   u > 0: tan(u) / u;  else 1
//! amplification_end_moments:  beta > cos(2 * u):
//!         sn = sin(u);  sqrt((1 - beta) * (1 - beta) + 4 * beta * (sn * sn)) / (2 * sn * cos(u))
//!     else 1
//! ```
//!
//! Inputs, in this order: `p` finite, >= 0 and < 1 (`InvalidInput` `"p"`); `beta`
//! finite, >= -1 and <= 1 (`"beta"`). A result that is not finite gives `NotFinite`.
//!
//! Fixture rows: `args` = `p` (and `beta`), `index` 0.
//!
//! Use the crate-internal helpers `crate::error::{invalid, check_finite, check_positive,
//! check_nonnegative, finite}` for the input checks and the result check (`finite` gives
//! `NotFinite` for a result that overflows the type), and `crate::solve::bisect` for a root
//! search. No slice indexing in `src/` (the lint `indexing_slicing` is an error).
