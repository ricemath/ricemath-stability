//! Tests of the plate buckling coefficients: the replay of every fixture row with the
//! routes O and X, and route P properties.

mod common;

use common::Case;
use ricemath_stability::plate::{plate_critical_stress, plate_k_biaxial, plate_k_compression};
use ricemath_stability::{Error, Float};

/// One `plate_k_compression` row: `args` = `alpha`; the result is `[k, m]`.
fn compression<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(plate_k_compression(c.arg(0))?.to_vec())
}

/// One `plate_k_biaxial` row: `args` = `alpha, phi`; the result is `[k, m]`.
fn biaxial<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(plate_k_biaxial(c.arg(0), c.arg(1))?.to_vec())
}

/// One `plate_critical_stress` row: `args` = `k, e, nu, t, b`.
fn stress<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(vec![plate_critical_stress(
        c.arg(0),
        c.arg(1),
        c.arg(2),
        c.arg(3),
        c.arg(4),
    )?])
}

#[test]
fn plate_rows_f64_and_f32() {
    let a = common::replay::<f64, _>("plate_k_compression", "-", compression);
    let b = common::replay::<f32, _>("plate_k_compression", "-", compression);
    assert_eq!((a.rows, a.error_rows, b.rows, b.error_rows), (25, 3, 24, 4));
    let a = common::replay::<f64, _>("plate_k_biaxial", "-", biaxial);
    let b = common::replay::<f32, _>("plate_k_biaxial", "-", biaxial);
    assert_eq!((a.rows, a.error_rows, b.rows, b.error_rows), (73, 3, 73, 3));
    let a = common::replay::<f64, _>("plate_critical_stress", "-", stress);
    let b = common::replay::<f32, _>("plate_critical_stress", "-", stress);
    assert_eq!((a.rows, a.error_rows, b.rows, b.error_rows), (12, 4, 12, 4));
}

/// Whole `alpha` has `k = 4` and that half-wave number (route P).
#[test]
fn whole_numbers_have_coefficient_four() {
    for m in 1_u32..=5 {
        let alpha = f64::from(m);
        let [k, waves] = plate_k_compression(alpha).unwrap();
        let tol = 8.0 * f64::EPSILON;
        assert!((k - 4.0).abs() <= tol, "{m} {k}");
        assert!((waves - alpha).abs() <= tol, "{m} {waves}");
    }
}

/// `k` stays at or above 4 on 50 ratios from 0.2 to 20 (route P).
#[test]
fn coefficient_is_at_least_four() {
    for step in 0_u32..50 {
        let alpha = 0.2 + (20.0 - 0.2) * f64::from(step) / 49.0;
        let [k, _] = plate_k_compression(alpha).unwrap();
        assert!(k >= 4.0, "{alpha} {k}");
    }
}

/// The coefficient is continuous across `alpha = sqrt(m (m + 1))` (route P).
#[test]
fn continuous_across_a_crossing() {
    for m in 1_u32..=5 {
        let waves = f64::from(m);
        let cross = (waves * (waves + 1.0)).sqrt();
        // A relative step of 1e-12 stays on each side of the crossing (MSRV 1.85 has no
        // `next_down`) and is close enough that the two coefficients still agree.
        let step = 1.0e-12;
        let [below, _] = plate_k_compression(cross * (1.0 - step)).unwrap();
        let [above, _] = plate_k_compression(cross * (1.0 + step)).unwrap();
        assert!((below - above).abs() < 1.0e-9, "{m} {below} {above}");
    }
}

/// `phi = 0` is compression in one direction (route P).
#[test]
fn biaxial_with_phi_zero_matches_compression() {
    for alpha in [0.5_f64, 1.0, 1.5, 2.0, 3.0, 7.5, 10.0, 20.0] {
        let [kc, mc] = plate_k_compression(alpha).unwrap();
        let [kb, mb] = plate_k_biaxial(alpha, 0.0).unwrap();
        let tol = 8.0 * f64::EPSILON;
        assert!((kb - kc).abs() <= tol * kc.abs(), "{alpha} {kb} {kc}");
        assert!((mb - mc).abs() <= tol * mc.abs(), "{alpha} {mb} {mc}");
    }
}

/// The input checks name the argument that fails (route P).
#[test]
fn bad_inputs_name_the_argument() {
    assert!(matches!(
        plate_k_compression(0.0_f64),
        Err(Error::InvalidInput { name: "alpha", .. })
    ));
    assert!(matches!(
        plate_k_compression(f64::NAN),
        Err(Error::InvalidInput { name: "alpha", .. })
    ));
    assert!(matches!(
        plate_k_compression(-1.0_f64),
        Err(Error::InvalidInput { name: "alpha", .. })
    ));
    assert!(matches!(
        plate_k_biaxial(1.0_f64, 2.5),
        Err(Error::InvalidInput { name: "phi", .. })
    ));
    assert!(matches!(
        plate_k_biaxial(1.0_f64, f64::NAN),
        Err(Error::InvalidInput { name: "phi", .. })
    ));
    assert!(matches!(
        plate_critical_stress(4.0_f64, 2.0e5, -1.0, 1.0, 1.0),
        Err(Error::InvalidInput { name: "nu", .. })
    ));
    assert!(matches!(
        plate_critical_stress(4.0_f64, 2.0e5, 0.6, 1.0, 1.0),
        Err(Error::InvalidInput { name: "nu", .. })
    ));
    assert!(matches!(
        plate_critical_stress(4.0_f64, 2.0e5, 0.3, 0.0, 1.0),
        Err(Error::InvalidInput { name: "t", .. })
    ));
    assert!(matches!(
        plate_critical_stress(-4.0_f64, 2.0e5, 0.3, 1.0, 1.0),
        Err(Error::InvalidInput { name: "k", .. })
    ));
}

/// The closed ends of the input ranges are accepted.
#[test]
fn bounds_of_phi_and_nu_are_accepted() {
    assert!(plate_k_biaxial(1.0_f64, 2.0).is_ok());
    assert!(plate_k_biaxial(1.0_f64, -1.0).is_ok());
    assert!(plate_critical_stress(4.0_f64, 2.0e5, 0.5, 1.0, 1.0).is_ok());
    assert!(plate_critical_stress(4.0_f64, 2.0e5, -0.5, 1.0, 1.0).is_ok());
}
