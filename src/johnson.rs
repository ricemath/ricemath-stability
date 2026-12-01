//! Inelastic column formulas of pure mechanics: the Johnson parabola (tangent to the Euler
//! curve) and the Rankine-Gordon formula.
//!
//! Status: planned. Row `JOHNSON-RANKINE` writes this module and its test file
//! `tests/johnson.rs`, and sets `status: implemented` in `spec/johnson.yaml`. Nothing else is
//! in this file yet.
//!
//! Items to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn johnson_transition<T: Float>(yield_stress: T, e: T) -> Result<T, Error>
//! pub fn johnson_stress<T: Float>(yield_stress: T, e: T, slenderness: T) -> Result<T, Error>
//! pub fn rankine_stress<T: Float>(yield_stress: T, e: T, slenderness: T) -> Result<T, Error>
//! ```
//!
//! The Johnson parabola `sigma = sy - (sy^2 / (4 pi^2 E)) lambda^2` meets the Euler curve
//! `pi^2 E / lambda^2` with the same slope at the transition slenderness
//! `lambda_t = pi sqrt(2 E / sy)`, where both give `sy / 2`. Rankine-Gordon:
//! `1 / sigma = 1 / sy + 1 / sigma_euler`. Operation order (the fixtures were measured with it):
//!
//! ```text
//! johnson_transition:  pi * sqrt(2 * e) / sqrt(yield_stress)     (no overflow of 2 e / yield_stress)
//! johnson_stress:      lt = pi * sqrt(2 * e) / sqrt(yield_stress)
//!     slenderness <= lt:  t = slenderness / lt;  yield_stress * (1 - 0.5 * t * t)
//!     else:               q = pi / slenderness;  q * q * e
//! rankine_stress:      q = slenderness / pi;  yield_stress / (1 + yield_stress / e * q * q)
//! ```
//!
//! Inputs, in this order: `yield_stress` finite and > 0 (`InvalidInput` `"yield_stress"`);
//! `e` finite and > 0 (`"e"`); `slenderness` finite and >= 0 (`"slenderness"`). A result
//! that is not finite (for example `lambda_t` above the largest `f32`) gives `NotFinite`.
//!
//! Fixture rows: `johnson_transition` (`args` = `yield_stress,e`), `johnson_stress` and
//! `rankine_stress` (`args` = `yield_stress,e,slenderness`), `index` 0.
//!
//! Use the crate-internal helpers `crate::error::{invalid, check_finite, check_positive,
//! check_nonnegative, finite}` for the input checks and the result check (`finite` gives
//! `NotFinite` for a result that overflows the type), and `crate::solve::bisect` for a root
//! search. No slice indexing in `src/` (the lint `indexing_slicing` is an error).
