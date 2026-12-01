//! Elastic stability of structural members for `f32` and `f64`: pure mechanics, no design code.
//!
//! The seed holds the shared API ([`Float`], [`Error`]), the private root search, the Euler
//! buckling of an ideal column ([`euler_load`], [`euler_stress`], [`euler_slenderness`]) and
//! the secant formula of an eccentrically loaded column with its inverse
//! ([`secant_max_stress`], [`secant_yield_stress`]). The rows of `PLAN.md` add the Johnson
//! parabola and the Rankine-Gordon formula, the effective length factors of the alignment
//! chart equations, torsional and flexural-torsional buckling loads, the elastic
//! lateral-torsional buckling moment, plate buckling coefficients and the moment amplification
//! of beam-columns.
//!
//! The crate is unit-neutral: the caller gives every value in one consistent unit system (for
//! example newtons and millimetres, or newtons and metres); angles are in radians. It holds no
//! factor, table or clause of a design code (owner decision D13): the results are the elastic
//! values of the mechanics, not design strengths. It allocates nothing and is `no_std` without
//! the default feature `std`. All transcendental math goes through `libm`, so results are the
//! same bits on every platform.
//!
//! This crate is at its start: `PLAN.md` in the repository lists the rows that build it. The
//! modules of the rows hold the description of what a row writes.
//!
//! ```
//! use ricemath_stability::{euler_stress, secant_max_stress, secant_yield_stress};
//! // E = 200 000 MPa, lambda = L_eff / r = 100: the Euler stress is 197.4 MPa.
//! let se = euler_stress(200_000.0_f64, 100.0).unwrap();
//! assert!((se - 197.392_088_021_787_2).abs() < 1e-11);
//! // With the eccentricity ratio e c / r^2 = 0.25, the largest stress reaches 250 MPa at an
//! // average stress below both 250 MPa and the Euler stress.
//! let s = secant_yield_stress(250.0_f64, 200_000.0, 100.0, 0.25).unwrap();
//! assert!(s < se && s < 250.0);
//! let top = secant_max_stress(s, 200_000.0, 100.0, 0.25).unwrap();
//! assert!((top - 250.0).abs() < 1e-12);
//! ```
#![cfg_attr(not(feature = "std"), no_std)]
#![forbid(unsafe_code)]

mod error;
mod float;
mod solve;

pub mod euler;
pub mod secant;

pub mod alignment;
pub mod beamcolumn;
pub mod johnson;
pub mod ltb;
pub mod plate;
pub mod torsional;

pub use error::Error;
pub use float::Float;

// Root-level re-exports of the functions. A function row adds nothing here: the report row of
// release 0.1 adds the re-exports of the items that the other rows wrote.
pub use euler::{euler_load, euler_slenderness, euler_stress};
pub use secant::{secant_max_stress, secant_yield_stress};

/// The crate version, from `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert!(super::VERSION.starts_with("0."));
    }
}
