//! Tests that catch mutants of the free-edge plate root search.
//!
//! For `nu = 0` and a very short plate the lowest root lies between `1/alpha^2` and
//! `(alpha + 1/alpha)^2`, two bounds that differ by a relative `2 alpha^2`, less than the
//! spacing of the type. The rounded residual then changes sign from negative to positive, the
//! direction that ordinary inputs do not reach.

mod common;

use common::{Case, replay};
use ricemath_stability::{Error, Float};

use ricemath_stability::plate::plate_k_compression_free_edge;

fn free<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(vec![plate_k_compression_free_edge(c.arg(0), c.arg(1))?])
}

#[test]
fn free_edge_fixtures_replay() {
    replay("plate_free", free::<f64>);
    replay("plate_free_f32", free::<f32>);
}

#[test]
fn short_plate_with_a_rising_residual_gives_the_limit_root_f32() {
    // Given a rounded residual that rises through zero, when the search runs, then it
    // returns the coefficient, which is 1/alpha^2 to the precision of the type.
    for alpha in [
        2.703_958_3e-5_f32,
        2.128_139_2e-6,
        1.836_538_3e-6,
        1.445_439_8e-7,
    ] {
        let k = plate_k_compression_free_edge(alpha, 0.0).unwrap();
        let scaled = f64::from(k) * f64::from(alpha) * f64::from(alpha);
        assert!(
            (scaled - 1.0).abs() <= 4.0 * f64::from(f32::EPSILON),
            "alpha {alpha:e}: k {k:e}"
        );
    }
}

#[test]
fn short_plate_with_a_rising_residual_gives_the_limit_root_f64() {
    let alpha = 1.137_627_285_823_431e-8_f64;
    let k = plate_k_compression_free_edge(alpha, 0.0).unwrap();
    assert!(
        (k * alpha * alpha - 1.0).abs() <= 4.0 * f64::EPSILON,
        "k {k:e}"
    );
}
