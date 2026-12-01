//! Tests of the Johnson parabola, its transition slenderness and the Rankine-Gordon formula:
//! the replay of every fixture row with the routes O and X, and route P properties.

mod common;

use common::Case;
use ricemath_stability::euler_stress;
use ricemath_stability::johnson::{johnson_stress, johnson_transition, rankine_stress};
use ricemath_stability::{Error, Float};

/// One `johnson_transition` row: `args` = `yield_stress,e`.
fn transition<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(vec![johnson_transition(c.arg(0), c.arg(1))?])
}

/// One `johnson_stress` row: `args` = `yield_stress,e,slenderness`.
fn stress<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(vec![johnson_stress(c.arg(0), c.arg(1), c.arg(2))?])
}

/// One `rankine_stress` row: `args` = `yield_stress,e,slenderness`.
fn rankine<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(vec![rankine_stress(c.arg(0), c.arg(1), c.arg(2))?])
}

#[test]
fn johnson_rows_f64_and_f32() {
    let a = common::replay::<f64, _>("johnson_transition", "-", transition);
    let b = common::replay::<f32, _>("johnson_transition", "-", transition);
    assert_eq!((a.rows, a.error_rows, b.rows, b.error_rows), (8, 2, 8, 3));
    let a = common::replay::<f64, _>("johnson_stress", "-", stress);
    let b = common::replay::<f32, _>("johnson_stress", "-", stress);
    assert_eq!((a.rows, a.error_rows, b.rows, b.error_rows), (19, 3, 19, 3));
    let a = common::replay::<f64, _>("rankine_stress", "-", rankine);
    let b = common::replay::<f32, _>("rankine_stress", "-", rankine);
    assert_eq!((a.rows, a.error_rows, b.rows, b.error_rows), (19, 3, 19, 3));
}

#[test]
fn stress_at_zero_slenderness_is_the_yield_stress() {
    for sy in [1.0_f64, 250.0, 355.0, 240.0e6] {
        let s = johnson_stress(sy, 200_000.0, 0.0).unwrap();
        assert_eq!(s.to_bits(), sy.to_bits(), "{sy}");
    }
}

#[test]
fn parabola_meets_euler_at_the_transition() {
    for (sy, e) in [(250.0_f64, 200_000.0), (355.0, 210_000.0), (1.0, 1.0)] {
        let lt = johnson_transition(sy, e).unwrap();
        let at = johnson_stress(sy, e, lt).unwrap();
        assert!(
            (at - sy / 2.0).abs() <= 8.0 * f64::EPSILON * sy,
            "{sy} {at}"
        );
        // Adjacent floats: `next_down` and `next_up` are newer than the 1.85 MSRV.
        let below = f64::from_bits(lt.to_bits() - 1);
        let above = f64::from_bits(lt.to_bits() + 1);
        let left = johnson_stress(sy, e, below).unwrap();
        let right = euler_stress(e, above).unwrap();
        assert!((left - right).abs() < 1e-9 * sy, "{sy} {left} {right}");
        // Same slope: both one-sided differences match `-sy / lambda_t`.
        let h = lt * 1.0e-4;
        let slope_j = (at - johnson_stress(sy, e, lt - h).unwrap()) / h;
        let slope_e = (euler_stress(e, lt + h).unwrap() - euler_stress(e, lt).unwrap()) / h;
        let expect = -sy / lt;
        assert!(
            (slope_j - expect).abs() <= 1.0e-3 * expect.abs(),
            "{slope_j}"
        );
        assert!(
            (slope_e - expect).abs() <= 1.0e-3 * expect.abs(),
            "{slope_e}"
        );
    }
}

#[test]
fn rankine_is_below_yield_and_euler() {
    let sy = 250.0_f64;
    let e = 200_000.0_f64;
    for lambda in [1.0, 50.0, 100.0, 300.0] {
        let s = rankine_stress(sy, e, lambda).unwrap();
        let se = euler_stress(e, lambda).unwrap();
        assert!(s < sy && s < se, "{lambda} {s} {se}");
    }
}

#[test]
fn input_errors_name_the_argument() {
    assert!(matches!(
        johnson_stress(250.0_f64, 200_000.0, -1.0),
        Err(Error::InvalidInput {
            name: "slenderness",
            ..
        })
    ));
    assert!(matches!(
        rankine_stress(250.0_f64, 200_000.0, -1.0),
        Err(Error::InvalidInput {
            name: "slenderness",
            ..
        })
    ));
    assert!(matches!(
        johnson_stress(f64::NAN, 200_000.0, 50.0),
        Err(Error::InvalidInput {
            name: "yield_stress",
            ..
        })
    ));
    assert!(matches!(
        rankine_stress(f64::NAN, 200_000.0, 50.0),
        Err(Error::InvalidInput {
            name: "yield_stress",
            ..
        })
    ));
    assert!(matches!(
        johnson_transition(f64::NAN, 200_000.0),
        Err(Error::InvalidInput {
            name: "yield_stress",
            ..
        })
    ));
    assert!(matches!(
        johnson_stress(250.0_f64, 0.0, 50.0),
        Err(Error::InvalidInput { name: "e", .. })
    ));
    assert!(matches!(
        rankine_stress(250.0_f64, 0.0, 50.0),
        Err(Error::InvalidInput { name: "e", .. })
    ));
    assert!(matches!(
        johnson_transition(250.0_f64, 0.0),
        Err(Error::InvalidInput { name: "e", .. })
    ));
}
