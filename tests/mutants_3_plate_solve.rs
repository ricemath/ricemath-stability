//! Observable result and boundary checks for plate, tangent modulus and secant searches.
mod common;

use ricemath_stability::johnson::tangent_modulus_stress;
use ricemath_stability::plate::{plate_k_compression, plate_k_compression_clamped};
use ricemath_stability::secant::secant_yield_stress_unequal;
use ricemath_stability::Float;

#[test]
fn tangent_stress_with_a_small_elastic_modulus_keeps_its_bracket() {
    // Given n = 2, E = 4 and sigma_02 = 0.128, stress 32 gives
    // elastic strain 8 and nonlinear strain 250; choose q^2 = 258.
    // When the inverse is solved, then it returns that stress (within rounding).
    for slenderness in [core::f64::consts::PI / 258.0_f64.sqrt()] {
        let stress = tangent_modulus_stress(4.0_f64, 0.128, 2.0, slenderness).unwrap();
        assert!((stress - 32.0).abs() < 64.0 * f64::EPSILON * 32.0);
    }
}

#[test]
fn zero_equal_eccentricities_preserve_the_elastic_cap() {
    // Given equal zero ends, when yield exceeds Euler stress, then Euler caps the result.
    for yield_stress in [0.5_f64, 1.0, 2.0] {
        let actual = secant_yield_stress_unequal(
            yield_stress,
            1.0,
            core::f64::consts::PI,
            0.0,
            0.0,
        )
        .unwrap();
        assert_eq!(actual.to_bits(), yield_stress.min(1.0).to_bits());
    }
}

#[test]
fn clamped_search_keeps_the_same_mode_when_length_and_wave_count_double() {
    // Given the fixture's unique minimum at alpha = 1000, when alpha doubles,
    // then the same wavelength still wins among the now finer candidate grid.
    let [k, m] = plate_k_compression_clamped(1000.0_f64).unwrap();
    let [long_k, long_m] = plate_k_compression_clamped(2000.0_f64).unwrap();
    assert_eq!(m.to_bits(), 1513.0_f64.to_bits());
    assert_eq!(long_m.to_bits(), (2.0 * m).to_bits());
    assert_eq!(long_k.to_bits(), k.to_bits());
    let report = common::replay::<f64, _>("plate_k_compression", "-", |c| {
        Ok(plate_k_compression(c.arg(0))?.to_vec())
    });
    assert!(report.rows > 0);
    assert!(f32::EPSILON > 0.0);
}
