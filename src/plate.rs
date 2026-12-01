//! Elastic buckling of a flat rectangular plate with all four edges simply supported: the
//! buckling coefficient under compression in one direction and under compression with a
//! stress ratio in the other direction, and the critical stress.
//!
//! Status: planned. Row `PLATE-BUCKLING` writes this module and its test file
//! `tests/plate.rs`, and sets `status: implemented` in `spec/plate.yaml`. Nothing else is in
//! this file yet.
//!
//! Items to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn plate_k_compression<T: Float>(alpha: T) -> Result<[T; 2], Error>
//! pub fn plate_k_biaxial<T: Float>(alpha: T, phi: T) -> Result<[T; 2], Error>
//! pub fn plate_critical_stress<T: Float>(k: T, e: T, nu: T, t: T, b: T) -> Result<T, Error>
//! ```
//!
//! The plate has the length `a` (in the direction of the stress `sigma_x`), the width `b`
//! and the thickness `t`; `alpha = a / b`. The critical stress is
//! `sigma_x = k pi^2 E / (12 (1 - nu^2)) (t / b)^2`. With `m` half waves along `a` and one
//! across `b`: `k = (m / alpha + alpha / m)^2` (one direction) and, for `sigma_y = phi sigma_x`,
//! `k = (mu + 1)^2 / (mu + phi)`, `mu = (m / alpha)^2`, where `mu + phi > 0`. For `phi <= 2`
//! one half wave across `b` gives the smallest value (the spec shows why). Both functions give
//! `[k, m]` (`m` as a float). Method (this order; the fixtures were measured with it):
//!
//! ```text
//! plate_k_compression: m0 = max(1, floor(alpha)); m1 = m0 + 1
//!     kk(m) = (m / alpha + alpha / m) * (m / alpha + alpha / m)
//!     kk(m1) < kk(m0): [kk(m1), m1]  else [kk(m0), m0]
//! plate_k_biaxial: x = alpha * sqrt(max(0, 1 - 2 * phi)); m0 = max(1, floor(x)); m1 = m0 + 1
//!     kk(m): mu = (m / alpha) * (m / alpha); den = mu + phi; den <= 0: +infinity
//!            else (mu + 1) * (mu + 1) / den
//!     kk(m1) < kk(m0): [kk(m1), m1]  else [kk(m0), m0]
//! plate_critical_stress: r = t / b;  k * (pi * pi) * e / (12 * ((1 - nu) * (1 + nu))) * r * r
//! ```
//!
//! Inputs, in this order: `alpha` finite and > 0 (`InvalidInput` `"alpha"`); `phi` finite
//! and <= 2 (`"phi"`); `k`, `e` finite and > 0; `nu` finite, > -1 and <= 0.5 (`"nu"`); `t`,
//! `b` finite and > 0. A result that is not finite gives `NotFinite`.
//!
//! Fixture rows: `args` in the order of the signature; `index` 0 (k) and 1 (m) for the two
//! coefficient functions, 0 for the stress.
//!
//! Use the crate-internal helpers `crate::error::{invalid, check_finite, check_positive,
//! check_nonnegative, finite}` for the input checks and the result check (`finite` gives
//! `NotFinite` for a result that overflows the type), and `crate::solve::bisect` for a root
//! search. No slice indexing in `src/` (the lint `indexing_slicing` is an error).
