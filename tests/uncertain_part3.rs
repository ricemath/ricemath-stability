//! Part 3 contracts: value bits, exact inputs and `near_limit` names for the ltb, torsional and
//! plate uncertain forms.
use ricemath_stability::{
    ltb, plate, torsional,
    uncertain::{Measured, UncertainError},
};

fn x(v: f64) -> Measured<f64> {
    Measured::exact(v)
}
fn m(v: f64, u: f64) -> Measured<f64> {
    Measured::new(v, u).unwrap()
}

#[test]
fn value_bits_equal_plain_and_exact_inputs_give_zero() {
    let r = ltb::ltb_moment_u(
        x(2e5),
        x(8e4),
        x(1e6),
        x(1e4),
        x(1e10),
        x(3000.0),
        x(1.0),
        x(1.0),
    )
    .unwrap();
    let p = ltb::ltb_moment::<f64>(2e5, 8e4, 1e6, 1e4, 1e10, 3000.0, 1.0, 1.0).unwrap();
    assert_eq!((r.value.to_bits(), r.std_dev), (p.to_bits(), 0.0));
    let r = ltb::ltb_length_u(x(2e5), x(8e4), x(1e6), x(1e4), x(1e10), x(1e8)).unwrap();
    let p = ltb::ltb_length::<f64>(2e5, 8e4, 1e6, 1e4, 1e10, 1e8).unwrap();
    assert_eq!((r.value.to_bits(), r.std_dev), (p.to_bits(), 0.0));
    for beta in [-50.0, 0.0, 50.0] {
        let r = ltb::ltb_moment_monosymmetric_u(
            x(2e5),
            x(8e4),
            x(1e6),
            x(1e4),
            x(1e10),
            x(beta),
            x(3000.0),
        )
        .unwrap();
        let p =
            ltb::ltb_moment_monosymmetric::<f64>(2e5, 8e4, 1e6, 1e4, 1e10, beta, 3000.0).unwrap();
        assert_eq!((r.value.to_bits(), r.std_dev), (p.to_bits(), 0.0));
    }
    let r =
        torsional::torsional_load_u(x(2e5), x(8e4), x(1e4), x(1e10), x(3000.0), x(50.0)).unwrap();
    let p = torsional::torsional_load::<f64>(2e5, 8e4, 1e4, 1e10, 3000.0, 50.0).unwrap();
    assert_eq!((r.value.to_bits(), r.std_dev), (p.to_bits(), 0.0));
    let r = plate::plate_critical_stress_u(x(4.0), x(2e5), x(0.3), x(10.0), x(200.0)).unwrap();
    let p = plate::plate_critical_stress::<f64>(4.0, 2e5, 0.3, 10.0, 200.0).unwrap();
    assert_eq!((r.value.to_bits(), r.std_dev), (p.to_bits(), 0.0));
}

#[test]
fn near_limit_names_the_input_and_nominal_errors_survive() {
    let r = ltb::ltb_moment_u(
        x(2e5),
        x(8e4),
        x(1e6),
        x(1e4),
        m(1.0, 1.0),
        x(3000.0),
        x(1.0),
        x(1.0),
    )
    .unwrap();
    assert_eq!(r.warning.unwrap().input, "cw");
    let r = ltb::ltb_length_u(x(2e5), x(8e4), m(1e6, 6e5), x(1e4), x(1e10), x(1e8)).unwrap();
    assert_eq!(r.warning.unwrap().input, "iy");
    let r = torsional::torsional_load_u(x(2e5), x(8e4), x(1e4), m(0.0, 1.0), x(3000.0), x(50.0))
        .unwrap();
    assert_eq!(r.warning.unwrap().input, "cw");
    let r =
        plate::plate_critical_stress_u(x(4.0), x(2e5), m(0.49, 0.01), x(10.0), x(200.0)).unwrap();
    assert_eq!(r.warning.unwrap().input, "nu");
    let r = plate::plate_critical_stress_u(x(4.0), x(2e5), x(0.3), m(1.0, 0.6), x(200.0)).unwrap();
    assert_eq!(r.warning.unwrap().input, "t");
    assert!(plate::plate_critical_stress_u(x(4.0), x(2e5), x(0.6), x(10.0), x(200.0)).is_err());
    assert!(matches!(
        torsional::torsional_load_propagate(
            [2e5, 8e4, 1e4, 1e10, 3000.0, 50.0],
            [-1.0, 0.0, 0.0, 0.0, 0.0, 0.0],
            None
        ),
        Err(UncertainError::BadStdDev { input: "e" })
    ));
}
