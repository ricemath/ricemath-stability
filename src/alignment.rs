//! Effective length factors `K` of a column in a frame from the alignment chart equations:
//! the braced frame (no sway) and the sway frame.
//!
//! Status: planned. Row `ALIGNMENT-CHART-K` writes this module and its test file
//! `tests/alignment.rs`, and sets `status: implemented` in `spec/alignment.yaml`. Nothing else
//! is in this file yet.
//!
//! Items to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn k_braced<T: Float>(ga: T, gb: T) -> Result<T, Error>
//! pub fn k_sway<T: Float>(ga: T, gb: T) -> Result<T, Error>
//! ```
//!
//! `ga` and `gb` are the end restraint ratios `G = sum(E I / L) of the columns / sum(E I / L)
//! of the beams` at the two ends. With `x = pi / K` the equations of the chart are
//!
//! ```text
//! braced:  (ga gb / 4) x^2 + ((ga + gb) / 2) (1 - x / tan x) + 2 tan(x / 2) / x - 1 = 0,  K in (1/2, 1)
//! sway:    (ga gb x^2 - 36) / (6 (ga + gb)) - x / tan x = 0,                            K > 1
//! ```
//!
//! Both are written without poles before the root search. Method (this order; the fixtures
//! were measured with it):
//!
//! ```text
//! k_braced: a = ga * gb * 0.25; b = (ga + gb) * 0.5
//!     f(x) = -(a * x * x * xs + b * (xs - x * x * c) + 2 * (1 - c) - xs),  s = sin x, c = cos x, xs = x * s
//!     (f is the braced equation times -x sin x > 0; f(pi) < 0 < f(2 pi))
//!     x = bisect(f, pi, 2 * pi);  K = pi / x
//! k_sway: f(x) = (ga * gb * x * x - 36) * sc - 6 * (ga + gb) * cos x,  sc = sin x / x for x > 0, 1 for x = 0
//!     (f is the sway equation times 6 (ga + gb) sin x / x > 0; f(0) < 0 < f(pi))
//!     x = bisect(f, 0, pi);  K = pi / x
//! ```
//!
//! Inputs, in this order: `ga` finite and > 0 (`InvalidInput` `"ga"`), `gb` the same
//! (`"gb"`). A fixed end (`G = 0`) and a pinned end (`G` infinite) are limits: the caller
//! gives a small or a large finite value (the fixtures hold `1e-6` and `1e6`). The results
//! are the elastic values of the stated model; the crate adds no recommended value of a design
//! code.
//!
//! Fixture rows: `args` = `ga,gb`, `index` 0.
//!
//! Use the crate-internal helpers `crate::error::{invalid, check_finite, check_positive,
//! check_nonnegative, finite}` for the input checks and the result check (`finite` gives
//! `NotFinite` for a result that overflows the type), and `crate::solve::bisect` for a root
//! search. No slice indexing in `src/` (the lint `indexing_slicing` is an error).
