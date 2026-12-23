//! Uncertainty contracts and plain Euler fixture replay.
mod common;
use ricemath_stability::{Error, Float, euler, uncertain::{Measured, UncertainError, WarningKind}};

#[test]
fn measured_contract_and_euler_exactness() {
    assert!(matches!(Measured::new(1.0, -1.0), Err(UncertainError::BadStdDev { input: "" })));
    assert!(Measured::new(f64::NAN, 0.0).is_ok());
    let e = Measured::new(200_000.0_f64, 100.0).unwrap();
    let i = Measured::exact(8.0);
    let l = Measured::new(4.0, 0.01).unwrap();
    let result = euler::euler_load_u(e, i, l).unwrap();
    assert_eq!(result.value.to_bits(), euler::euler_load(e.value(), i.value(), l.value()).unwrap().to_bits());
    let exact = euler::euler_load_u(Measured::exact(2.0), i, Measured::exact(4.0)).unwrap();
    assert_eq!(exact.std_dev, 0.0);
    let near = euler::euler_load_u(Measured::new(1.0, 0.6).unwrap(), i, l).unwrap();
    assert_eq!(near.warning.unwrap().kind, WarningKind::NearLimit);
}

#[test]
fn covariance_contract() {
    let values = [200_000.0, 8.0, 4.0];
    let deviations = [100.0, 0.1, 0.01];
    let identity = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    let independent = euler::euler_load_propagate(values, deviations, None).unwrap();
    let explicit = euler::euler_load_propagate(values, deviations, Some(identity)).unwrap();
    assert_eq!(independent, explicit);
    for bad in [
        [[1.0, 0.2, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
        [[2.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
        [[1.0, 0.9, 0.9], [0.9, 1.0, -0.9], [0.9, -0.9, 1.0]],
    ] {
        assert!(matches!(euler::euler_load_propagate(values, deviations, Some(bad)), Err(UncertainError::BadCorrelation { .. })));
    }
}

fn replay<T: Float>(c: &common::Case) -> Result<Vec<T>, Error> {
    euler::euler_load(c.arg(0), c.arg(1), c.arg(2)).map(|x| vec![x])
}
#[test]
fn plain_euler_fixtures() {
    common::replay::<f64, _>("euler_load", "-", replay);
    common::replay::<f32, _>("euler_load", "-", replay);
}
