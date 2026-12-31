//! Exact input forms preserve plain results, input errors and native f32 evaluation.
mod common;

use common::Case;
use ricemath_stability::{Error, Float, Fraction, euler_load_ratio, euler_stress_ratio};

fn replay<T: Float>(case: &Case) -> Result<Vec<T>, Error> {
    Ok(vec![ricemath_stability::euler_load(
        case.arg(0),
        case.arg(1),
        case.arg(2),
    )?])
}

#[test]
fn mixed_exact_inputs_match_plain_bits() {
    // Given mixed exact inputs, when a root export runs, then its bits match the plain call.
    let ratio = euler_load_ratio(200_000_i32, Fraction::new(1, 2).unwrap(), 3_u64).unwrap();
    let plain = ricemath_stability::euler_load(200_000.0_f64, 0.5, 3.0).unwrap();
    assert_eq!(ratio.to_bits(), plain.to_bits());
    let ratio = euler_stress_ratio(200_000_u32, (201_i64, 2_i64)).unwrap();
    let plain = ricemath_stability::euler_stress(200_000.0_f64, 100.5).unwrap();
    assert_eq!(ratio.to_bits(), plain.to_bits());
}

#[test]
fn invalid_exact_inputs_name_the_argument() {
    // Given an invalid ratio or integer, when converted, then the original input name is kept.
    for (e, i, length, expected) in [
        ((1, 0), (1, 1), (1, 1), "e"),
        ((1, 1), (1, 0), (1, 1), "i"),
        ((1, 1), (1, 1), (1, 0), "l_eff"),
    ] {
        assert!(matches!(
            euler_load_ratio(e, i, length),
            Err(Error::InvalidInput { name, .. }) if name == expected
        ));
    }
    assert!(matches!(
        euler_load_ratio(1_i32, 9_007_199_254_740_993_i64, 1_u64),
        Err(Error::InvalidInput { name: "i", .. })
    ));
    assert_eq!(
        euler_load_ratio(-1_i32, 1_u32, 1_i64),
        ricemath_stability::euler_load(-1.0_f64, 1.0, 1.0)
    );
}

#[test]
fn native_f32_forms_replay_the_original_fixtures() {
    // Given native f32 inputs, when the plain generic form runs, then original fixtures pass.
    common::replay::<f32, _>("euler_load", "-", replay::<f32>);
}
