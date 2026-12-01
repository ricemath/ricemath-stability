//! Beam-column fixture replays (routes O and X) and route P properties.

mod common;

use common::Case;
use ricemath_stability::beamcolumn::{
    amplification_end_moments, amplification_point_load, amplification_uniform_load,
};
use ricemath_stability::{Error, Float};

fn uniform<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(vec![amplification_uniform_load(c.arg(0))?])
}

fn point<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(vec![amplification_point_load(c.arg(0))?])
}

fn end_moments<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(vec![amplification_end_moments(c.arg(0), c.arg(1))?])
}

#[test]
fn uniform_rows_f64_and_f32() {
    let a = common::replay::<f64, _>("amplification_uniform_load", "-", uniform);
    let b = common::replay::<f32, _>("amplification_uniform_load", "-", uniform);
    assert_eq!((a.rows, a.error_rows, b.rows, b.error_rows), (14, 3, 14, 3));
}

#[test]
fn point_rows_f64_and_f32() {
    let a = common::replay::<f64, _>("amplification_point_load", "-", point);
    let b = common::replay::<f32, _>("amplification_point_load", "-", point);
    assert_eq!((a.rows, a.error_rows, b.rows, b.error_rows), (14, 3, 14, 3));
}

#[test]
fn end_moment_rows_f64_and_f32() {
    let a = common::replay::<f64, _>("amplification_end_moments", "-", end_moments);
    let b = common::replay::<f32, _>("amplification_end_moments", "-", end_moments);
    assert_eq!((a.rows, a.error_rows, b.rows, b.error_rows), (59, 3, 59, 3));
}

fn properties<T: Float>() {
    for zero in [T::ZERO, -T::ZERO] {
        assert_eq!(amplification_uniform_load(zero), Ok(T::ONE));
        assert_eq!(amplification_point_load(zero), Ok(T::ONE));
        for beta in [-T::ONE, T::ZERO, T::ONE] {
            assert_eq!(amplification_end_moments(zero, beta), Ok(T::ONE));
        }
    }
    let mut previous = [T::ONE; 4];
    for p in [0.1, 0.3, 0.5, 0.7, 0.9].map(T::from_f64) {
        let values = [
            amplification_uniform_load(p).unwrap(),
            amplification_point_load(p).unwrap(),
            amplification_end_moments(p, T::ONE).unwrap(),
            amplification_end_moments(p, T::ZERO).unwrap(),
        ];
        for (value, old) in values.into_iter().zip(previous) {
            assert!(value > old, "p={p}, value={value}, previous={old}");
        }
        previous = values;
    }
    assert_eq!(
        amplification_end_moments(T::from_f64(0.05), -T::ONE),
        Ok(T::ONE)
    );
}

#[test]
fn zero_load_monotonicity_and_end_maximum() {
    properties::<f64>();
    properties::<f32>();
}

#[test]
fn equal_end_moments_give_the_secant() {
    for p in [0.2_f64, 0.6] {
        let expected = 1.0 / Float::cos(core::f64::consts::FRAC_PI_2 * Float::sqrt(p));
        let actual = amplification_end_moments(p, 1.0).unwrap();
        assert!((actual - expected).abs() <= 16.0 * f64::EPSILON * expected);
    }
}

fn input_errors<T: Float>() {
    for p in [T::ONE, T::from_f64(-0.1), T::NAN, T::INFINITY, -T::INFINITY] {
        for result in [
            amplification_uniform_load(p),
            amplification_point_load(p),
            amplification_end_moments(p, T::ONE),
            amplification_end_moments(p, T::NAN),
        ] {
            assert!(matches!(result, Err(Error::InvalidInput { name: "p", .. })));
        }
    }
    for beta in [
        T::from_f64(1.5), T::from_f64(-1.5), T::NAN, T::INFINITY, -T::INFINITY,
    ] {
        assert!(matches!(
            amplification_end_moments(T::from_f64(0.5), beta),
            Err(Error::InvalidInput { name: "beta", .. })
        ));
    }
}

#[test]
fn invalid_inputs_name_the_first_argument() {
    input_errors::<f64>();
    input_errors::<f32>();
}
