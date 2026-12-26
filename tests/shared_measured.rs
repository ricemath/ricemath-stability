//! The measured-value types are the shared types of ricemath-core.
use num_core::{Fraction, measured::Measured};
use ricemath_stability::{euler, uncertain::UncertainError};

#[test]
fn shared_measured_goes_into_a_u_function() {
    let e = Measured::new(200_000.0_f64, 100.0).unwrap();
    let i = Measured::exact(8.0_f64);
    let l = Measured::new(4.0_f64, 0.01).unwrap();
    let result = euler::euler_load_u(e, i, l).unwrap();
    let plain = euler::euler_load(200_000.0_f64, 8.0, 4.0).unwrap();
    assert_eq!(result.value.to_bits(), plain.to_bits());
}

#[test]
fn from_fraction_gives_no_uncertainty() {
    let m = Measured::<f64>::from_fraction(Fraction::new(1, 3).unwrap()).unwrap();
    assert_eq!(m.std_dev(), 0.0);
    let e = Measured::new(200_000.0_f64, 100.0).unwrap();
    let l = Measured::new(4.0_f64, 0.01).unwrap();
    assert!(euler::euler_load_u(e, m, l).is_ok());
    let same = ricemath_stability::uncertain::Fraction::new(1, 3).unwrap();
    assert!(Measured::<f64>::from_fraction(same).is_some());
}

fn convert(sd: f64) -> Result<Measured<f64>, UncertainError> {
    Ok(Measured::new(1.0, sd)?)
}

#[test]
fn shared_error_text_is_unchanged() {
    let error = convert(-1.0).unwrap_err();
    assert!(matches!(error, UncertainError::BadStdDev { input: "" }));
    assert_eq!(error.to_string(), "std_dev is negative, infinite or NaN");
}
