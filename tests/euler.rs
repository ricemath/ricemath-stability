//! Tests of the Euler buckling functions (seed): the replay of every fixture row with the
//! routes O and X, and route P properties.

mod common;

use common::Case;
use ricemath_stability::{Error, Float, euler_load, euler_slenderness, euler_stress};

/// One `euler_load` row: `args` = `e,i,l_eff`.
fn load<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(vec![euler_load(c.arg(0), c.arg(1), c.arg(2))?])
}

/// One `euler_stress` row: `args` = `e,slenderness`.
fn stress<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(vec![euler_stress(c.arg(0), c.arg(1))?])
}

/// One `euler_slenderness` row: `args` = `e,stress`.
fn slenderness<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(vec![euler_slenderness(c.arg(0), c.arg(1))?])
}

#[test]
fn euler_rows_f64_and_f32() {
    let a = common::replay::<f64, _>("euler_load", "-", load);
    let b = common::replay::<f32, _>("euler_load", "-", load);
    assert_eq!((a.rows, a.error_rows, b.rows, b.error_rows), (12, 4, 12, 5));
    let a = common::replay::<f64, _>("euler_stress", "-", stress);
    let b = common::replay::<f32, _>("euler_stress", "-", stress);
    assert_eq!((a.rows, a.error_rows, b.rows, b.error_rows), (25, 3, 25, 4));
    let a = common::replay::<f64, _>("euler_slenderness", "-", slenderness);
    let b = common::replay::<f32, _>("euler_slenderness", "-", slenderness);
    assert_eq!((a.rows, a.error_rows, b.rows, b.error_rows), (9, 3, 9, 3));
}

#[test]
fn slenderness_inverts_stress() {
    for s in [1.0_f64, 100.0, 250.0, 1e4] {
        let lam = euler_slenderness(2e5, s).unwrap();
        let back = euler_stress(2e5, lam).unwrap();
        assert!((back - s).abs() <= 4.0 * f64::EPSILON * s, "{s}");
    }
}

#[test]
fn doubling_the_length_quarters_the_load() {
    let p1 = euler_load(2e5_f64, 1e6, 3000.0).unwrap();
    let p2 = euler_load(2e5_f64, 1e6, 6000.0).unwrap();
    assert!((p1 - 4.0 * p2).abs() <= 4.0 * f64::EPSILON * p1);
    let s1 = euler_stress(2e5_f32, 50.0).unwrap();
    let s2 = euler_stress(2e5_f32, 100.0).unwrap();
    assert!((s1 - 4.0 * s2).abs() <= 4.0 * f32::EPSILON * s1);
}
