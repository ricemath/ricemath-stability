//! Lateral-torsional buckling fixture replays (routes O and X) and mechanics properties (P).

mod common;

use common::Case;
use ricemath_stability::ltb::{ltb_length, ltb_moment};
use ricemath_stability::{Error, Float};

fn moment<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(vec![ltb_moment(
        c.arg(0),
        c.arg(1),
        c.arg(2),
        c.arg(3),
        c.arg(4),
        c.arg(5),
        c.arg(6),
        c.arg(7),
    )?])
}

fn length<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(vec![ltb_length(
        c.arg(0),
        c.arg(1),
        c.arg(2),
        c.arg(3),
        c.arg(4),
        c.arg(5),
    )?])
}

#[test]
fn ltb_rows_f64_and_f32() {
    let a = common::replay::<f64, _>("ltb_moment", "-", moment);
    let b = common::replay::<f32, _>("ltb_moment", "-", moment);
    assert_eq!((a.rows, a.error_rows, b.rows, b.error_rows), (68, 4, 68, 4));
    let a = common::replay::<f64, _>("ltb_length", "-", length);
    let b = common::replay::<f32, _>("ltb_length", "-", length);
    assert_eq!((a.rows, a.error_rows, b.rows, b.error_rows), (22, 2, 22, 2));
}

#[test]
fn length_inverts_moment() {
    for l in [100.0_f64, 1000.0, 3000.0, 10_000.0] {
        let m = ltb_moment(2e5, 8e4, 1e6, 1e4, 1e10, l, 1.0, 1.0).unwrap();
        let back = ltb_length(2e5, 8e4, 1e6, 1e4, 1e10, m).unwrap();
        assert!((back - l).abs() <= 1e-12 * l, "span {l}");
    }
}

#[test]
fn moment_falls_with_span() {
    let at = |l| ltb_moment(2e5_f64, 8e4, 1e6, 1e4, 1e10, l, 1.0, 1.0).unwrap();
    let mut previous = at(100.0);
    for l in [1000.0, 3000.0, 10_000.0] {
        let next = at(l);
        assert!(next < previous);
        previous = next;
    }
}

#[test]
fn zero_warping_has_the_torsional_limit() {
    for l in [100.0_f64, 1000.0, 3000.0, 10_000.0] {
        let m = ltb_moment(2e5, 8e4, 1e6, 1e4, 0.0, l, 1.0, 1.0).unwrap();
        let expected = core::f64::consts::PI / l * libm::sqrt(2e5 * 1e6 * 8e4 * 1e4);
        assert!((m - expected).abs() <= 8.0 * f64::EPSILON * expected);
    }
}

#[test]
fn effective_factors_scale_the_span() {
    let factored = ltb_moment(2e5_f64, 8e4, 1e6, 1e4, 1e10, 3000.0, 0.5, 0.5).unwrap();
    let shorter = ltb_moment(2e5_f64, 8e4, 1e6, 1e4, 1e10, 1500.0, 1.0, 1.0).unwrap();
    assert_eq!(factored.to_bits(), shorter.to_bits());
}

#[test]
fn invalid_inputs_name_the_argument() {
    let cases = [
        (
            ltb_moment(2e5_f64, 8e4, 1e6, 0.0, 0.0, 3000.0, 1.0, 1.0),
            "j",
        ),
        (
            ltb_moment(2e5_f64, 8e4, 1e6, 1e4, -1.0, 3000.0, 1.0, 1.0),
            "cw",
        ),
        (
            ltb_moment(2e5_f64, 8e4, 1e6, 1e4, 0.0, 3000.0, 1.0, 0.0),
            "kw",
        ),
        (
            ltb_moment(2e5_f64, 8e4, 1e6, 1e4, 0.0, f64::NAN, 1.0, 1.0),
            "l",
        ),
        (ltb_length(2e5_f64, 8e4, 1e6, 1e4, 0.0, 0.0), "m"),
        (ltb_length(2e5_f64, 8e4, -1.0, 1e4, 0.0, 1e6), "iy"),
    ];
    for (got, expected) in cases {
        assert!(matches!(got, Err(Error::InvalidInput { name, .. }) if name == expected));
    }
}
