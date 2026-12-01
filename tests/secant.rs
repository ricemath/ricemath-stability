//! Tests of the secant formula and its inverse (seed): the replay of every fixture row with
//! the routes O and X, and route P properties.

mod common;

use common::Case;
use ricemath_stability::{Error, Float, euler_stress, secant_max_stress, secant_yield_stress};

/// One `secant_max_stress` row: `args` = `sigma,e,slenderness,ecc`.
fn max<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(vec![secant_max_stress(
        c.arg(0),
        c.arg(1),
        c.arg(2),
        c.arg(3),
    )?])
}

/// One `secant_yield_stress` row: `args` = `yield_stress,e,slenderness,ecc`.
fn yield_stress<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(vec![secant_yield_stress(
        c.arg(0),
        c.arg(1),
        c.arg(2),
        c.arg(3),
    )?])
}

#[test]
fn secant_rows_f64_and_f32() {
    let a = common::replay::<f64, _>("secant_max_stress", "-", max);
    let b = common::replay::<f32, _>("secant_max_stress", "-", max);
    assert_eq!(
        (a.rows, a.error_rows, b.rows, b.error_rows),
        (101, 5, 101, 5)
    );
    let a = common::replay::<f64, _>("secant_yield_stress", "-", yield_stress);
    let b = common::replay::<f32, _>("secant_yield_stress", "-", yield_stress);
    assert_eq!((a.rows, a.error_rows, b.rows, b.error_rows), (64, 4, 64, 4));
}

#[test]
fn inverse_gives_the_yield_stress_back() {
    for lam in [10.0_f64, 60.0, 88.0, 150.0] {
        for ecc in [0.01, 0.2, 1.5] {
            let s = secant_yield_stress(250.0, 2e5, lam, ecc).unwrap();
            let top = secant_max_stress(s, 2e5, lam, ecc).unwrap();
            assert!((top - 250.0).abs() <= 1e-9 * 250.0, "{lam} {ecc}");
            assert!(s < euler_stress(2e5, lam).unwrap() && s < 250.0);
        }
    }
}

#[test]
fn stress_rises_with_load_and_eccentricity() {
    let at = |s: f64, ecc: f64| secant_max_stress(s, 2e5, 120.0, ecc).unwrap();
    assert!(at(50.0, 0.1) < at(60.0, 0.1));
    assert!(at(50.0, 0.1) < at(50.0, 0.2));
    // Small load: the secant tends to 1, the stress to sigma (1 + ecc) (here 1 + 9e-9).
    let s = at(1e-6, 0.3);
    assert!((s - 1.3e-6).abs() < 1e-14);
}
