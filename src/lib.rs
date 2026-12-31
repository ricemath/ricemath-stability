//! Elastic stability of structural members for `f32` and `f64`: pure mechanics, no design code.
//!
//! Every function is generic over [`Float`], returns [`Error`] on bad input and is exported at
//! the crate root:
//!
//! - Euler buckling of an ideal column: [`euler_load`], [`euler_stress`],
//!   [`euler_slenderness`].
//! - The secant formula of an eccentrically loaded column and its inverse:
//!   [`secant_max_stress`], [`secant_yield_stress`].
//! - The Johnson parabola, its transition slenderness and the Rankine-Gordon formula:
//!   [`johnson_stress`], [`johnson_transition`], [`rankine_stress`].
//! - Effective length factors of the alignment chart equations: [`k_braced`], [`k_sway`].
//! - Torsional and flexural-torsional buckling loads: [`torsional_load`],
//!   [`flexural_torsional_symmetric`], [`flexural_torsional_load`].
//! - The elastic lateral-torsional buckling moment and its inverse in the span:
//!   [`ltb_moment`], [`ltb_length`].
//! - Plate buckling coefficients and the critical plate stress: [`plate_k_compression`],
//!   [`plate_k_biaxial`], [`plate_critical_stress`].
//! - Moment amplification of beam-columns: [`amplification_uniform_load`],
//!   [`amplification_point_load`], [`amplification_end_moments`].
//!
//! The crate is unit-neutral: the caller gives every value in one consistent unit system (for
//! example newtons and millimetres, or newtons and metres); angles are in radians. It holds no
//! factor, table or clause of a design code (owner decision D13): the results are the elastic
//! values of the mechanics, not design strengths. It allocates nothing and is `no_std` without
//! the default feature `std`. All transcendental math goes through `libm`, so results are the
//! same bits on every platform.
//!
//! The module docs hold the method of each function.
//!
//! The `_f32` forms take `f32`. The `_ratio` forms take integers and exact ratios ([`ExactNumber`]).
//!
//! ```
//! use ricemath_stability::{
//!     amplification_end_moments, euler_load, flexural_torsional_load, johnson_stress, k_braced,
//!     k_sway, ltb_moment, plate_k_compression, secant_yield_stress,
//! };
//! assert!(euler_load(200_000.0_f64, 1.0e6, 3000.0).unwrap() > 0.0);
//! assert!(secant_yield_stress(250.0_f64, 200_000.0, 100.0, 0.25).unwrap() < 250.0);
//! assert!((johnson_stress(250.0_f64, 200_000.0, 0.0).unwrap() - 250.0).abs() < 1e-12);
//! assert!(k_braced(1.0_f64, 1.0).unwrap() < 1.0);
//! assert!(k_sway(1.0_f64, 1.0).unwrap() > 1.0);
//! let p = flexural_torsional_load(3.0_f64, 1.0, 2.0, 0.0, 0.0, 1.0).unwrap();
//! assert!((p - 1.0).abs() < 1e-12);
//! let m = ltb_moment(2e5_f64, 8e4, 1e6, 1e4, 1e10, 3000.0, 1.0, 1.0).unwrap();
//! assert!(m > 0.0);
//! let [k, half_waves] = plate_k_compression(1.0_f64).unwrap();
//! assert!((k - 4.0).abs() < 1e-12 && (half_waves - 1.0).abs() < 1e-12);
//! assert!((amplification_end_moments(0.0_f64, 1.0).unwrap() - 1.0).abs() < 1e-12);
//! ```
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
// The unsafe code of the `simd` feature is in the architecture modules of `src/simd/` only.
#![cfg_attr(not(feature = "simd"), forbid(unsafe_code))]

mod batch;
mod dual;
mod error;
mod float;
mod number;
mod simd;
mod solve;

pub mod euler;
pub mod secant;
pub mod uncertain;

pub mod alignment;
pub mod beamcolumn;
pub mod johnson;
pub mod ltb;
pub mod plate;
pub mod torsional;

pub use batch::{
    BatchError, batch_force_scalar, batch_kernel, euler_load_batch, euler_load_batch_ratio,
    euler_slenderness_batch, euler_slenderness_batch_ratio, euler_stress_batch,
    euler_stress_batch_ratio,
};
pub use error::Error;
pub use float::Float;
pub use number::{ExactNumber, Fraction};

// Root-level re-exports of every function of the modules.
pub use alignment::{
    g_for_k_braced_ratio, g_for_k_sway_ratio, k_braced, k_braced_ratio, k_sway, k_sway_ratio,
    stability_functions_ratio,
};
pub use beamcolumn::{
    amplification_end_moments, amplification_end_moments_ratio,
    amplification_fixed_point_load_ratio, amplification_fixed_uniform_end_ratio,
    amplification_fixed_uniform_mid_ratio, amplification_point_load,
    amplification_point_load_ratio, amplification_uniform_load, amplification_uniform_load_ratio,
    deflection_amplification_fixed_point_load_ratio,
    deflection_amplification_fixed_uniform_load_ratio, deflection_amplification_point_load_ratio,
    deflection_amplification_uniform_load_ratio,
};
pub use euler::{
    euler_load, euler_load_foundation_ratio, euler_load_ratio, euler_slenderness,
    euler_slenderness_ratio, euler_stress, euler_stress_ratio, stepped_column_factor_ratio,
};
pub use johnson::{
    johnson_stress, johnson_stress_ratio, johnson_transition, johnson_transition_ratio,
    rankine_stress, rankine_stress_ratio, tangent_modulus_ratio, tangent_modulus_stress_ratio,
};
pub use ltb::{
    ltb_length, ltb_length_ratio, ltb_moment, ltb_moment_monosymmetric_ratio, ltb_moment_ratio,
};
pub use plate::{
    plate_critical_stress, plate_critical_stress_ratio, plate_k_biaxial, plate_k_biaxial_ratio,
    plate_k_compression, plate_k_compression_clamped_ratio, plate_k_compression_free_edge_ratio,
    plate_k_compression_ratio,
};
pub use secant::{
    secant_max_stress, secant_max_stress_ratio, secant_max_stress_unequal_ratio,
    secant_yield_stress, secant_yield_stress_ratio, secant_yield_stress_unequal_ratio,
};
pub use torsional::{
    flexural_torsional_load, flexural_torsional_load_ratio, flexural_torsional_symmetric,
    flexural_torsional_symmetric_ratio, torsional_load, torsional_load_ratio,
};

/// The crate version, from `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert!(super::VERSION.starts_with("0."));
    }
}
