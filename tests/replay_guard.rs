//! Proof that the replay helper rejects wrong results: the oracle value passes, and a value
//! moved by more than the bound, a wrong error, and a missing error each fail.

mod common;

use core::panic::AssertUnwindSafe;
use std::panic::catch_unwind;

use common::Case;
use ricemath_stability::{Error, Float, euler_stress};

/// The oracle value of the row (and the stated error of an error row), in a vector long
/// enough for the index.
fn oracle<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    if c.error != "-" {
        return euler_stress(c.arg(0), c.arg(1)).map(|r| vec![r]);
    }
    let mut v = vec![T::ZERO; c.index + 1];
    v[c.index] = T::from_f64(c.o);
    Ok(v)
}

#[test]
fn oracle_values_pass() {
    let r = common::replay::<f64, _>("euler_stress", "-", oracle);
    assert_eq!(r.rows, 25);
    let r = common::replay::<f32, _>("euler_stress", "-", oracle);
    assert_eq!(r.rows, 25);
}

#[test]
fn moved_value_fails() {
    let res = catch_unwind(AssertUnwindSafe(|| {
        common::replay::<f64, _>("euler_stress", "-", |c: &Case| {
            let mut v = oracle::<f64>(c)?;
            if c.label == "s3" && c.index == 0 {
                v[0] = c.o * (1.0 + 1e-9);
            }
            Ok(v)
        })
    }));
    assert!(res.is_err());
}

#[test]
fn wrong_or_missing_error_fails() {
    let wrong = catch_unwind(AssertUnwindSafe(|| {
        common::replay::<f64, _>("euler_stress", "-", |c: &Case| {
            if c.error == "-" {
                oracle::<f64>(c)
            } else {
                Err(Error::NotConverged { steps: 1 })
            }
        })
    }));
    assert!(wrong.is_err());
    let missing = catch_unwind(AssertUnwindSafe(|| {
        common::replay::<f32, _>("euler_stress", "-", |c: &Case| {
            let mut v = vec![0.0_f32; c.index + 1];
            v[c.index] = <f32 as Float>::from_f64(c.o);
            Ok(v)
        })
    }));
    assert!(missing.is_err());
}
