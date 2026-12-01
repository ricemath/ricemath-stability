//! Tests of the alignment chart effective length factors: the replay of every fixture row
//! with the routes O and X, and route P properties.

mod common;

use common::Case;
use ricemath_stability::alignment::{k_braced, k_sway};
use ricemath_stability::{Error, Float};

/// One `k_braced` row: `args` = `ga,gb`.
fn braced<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(vec![k_braced(c.arg(0), c.arg(1))?])
}

/// One `k_sway` row: `args` = `ga,gb`.
fn sway<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(vec![k_sway(c.arg(0), c.arg(1))?])
}

#[test]
fn alignment_rows_f64_and_f32() {
    let a = common::replay::<f64, _>("k_braced", "-", braced);
    let b = common::replay::<f32, _>("k_braced", "-", braced);
    assert_eq!((a.rows, a.error_rows, b.rows, b.error_rows), (40, 4, 40, 4));
    let a = common::replay::<f64, _>("k_sway", "-", sway);
    let b = common::replay::<f32, _>("k_sway", "-", sway);
    assert_eq!((a.rows, a.error_rows, b.rows, b.error_rows), (40, 4, 40, 4));
}

#[test]
fn symmetric_in_the_two_ends() {
    for (ga, gb) in [(0.3_f64, 4.0), (1.0, 9.0)] {
        let braced_ab = k_braced(ga, gb).unwrap();
        let braced_ba = k_braced(gb, ga).unwrap();
        assert!(
            (braced_ab - braced_ba).abs() <= 4.0 * f64::EPSILON,
            "{ga} {gb} braced {braced_ab} {braced_ba}"
        );
        let sway_ab = k_sway(ga, gb).unwrap();
        let sway_ba = k_sway(gb, ga).unwrap();
        assert!(
            (sway_ab - sway_ba).abs() <= 4.0 * f64::EPSILON,
            "{ga} {gb} sway {sway_ab} {sway_ba}"
        );
    }
}

#[test]
fn factor_rises_with_equal_end_restraint() {
    let mut prev_braced = k_braced(0.1_f64, 0.1).unwrap();
    let mut prev_sway = k_sway(0.1_f64, 0.1).unwrap();
    for g in [0.5_f64, 1.0, 2.0, 5.0, 10.0] {
        let braced = k_braced(g, g).unwrap();
        let sway = k_sway(g, g).unwrap();
        assert!(prev_braced < braced, "{g} braced {prev_braced} {braced}");
        assert!(prev_sway < sway, "{g} sway {prev_sway} {sway}");
        prev_braced = braced;
        prev_sway = sway;
    }
}

#[test]
fn end_limits() {
    let braced_fixed = k_braced(1e-9_f64, 1e-9).unwrap();
    assert!(
        (braced_fixed - 0.5).abs() <= 1e-6,
        "braced small {braced_fixed}"
    );
    let braced_pinned = k_braced(1e9_f64, 1e9).unwrap();
    assert!(
        (braced_pinned - 1.0).abs() <= 1e-6,
        "braced large {braced_pinned}"
    );
    let sway_small = k_sway(1e-9_f64, 1e-9).unwrap();
    assert!((sway_small - 1.0).abs() <= 1e-6, "sway small {sway_small}");
    let sway_split = k_sway(1e-9_f64, 1e9).unwrap();
    assert!((sway_split - 2.0).abs() <= 1e-3, "sway split {sway_split}");
}

#[test]
fn bad_inputs_name_the_argument() {
    for call in [k_braced, k_sway] {
        assert!(matches!(
            call(0.0_f64, 1.0),
            Err(Error::InvalidInput { name: "ga", .. })
        ));
        assert!(matches!(
            call(f64::NAN, 1.0),
            Err(Error::InvalidInput { name: "ga", .. })
        ));
        assert!(matches!(
            call(-2.0, 1.0),
            Err(Error::InvalidInput { name: "ga", .. })
        ));
        assert!(matches!(
            call(1.0, f64::INFINITY),
            Err(Error::InvalidInput { name: "gb", .. })
        ));
    }
}
