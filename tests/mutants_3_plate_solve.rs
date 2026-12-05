//! Observable result and boundary checks for plate, tangent modulus and secant searches.
mod common;

use ricemath_stability::johnson::tangent_modulus_stress;
use ricemath_stability::plate::{plate_k_compression, plate_k_compression_clamped};
use ricemath_stability::secant::secant_yield_stress_unequal;

#[test]
fn tangent_stress_with_a_small_elastic_modulus_keeps_its_bracket() {
    // Given n = 2, E = 4 and sigma_02 = 0.5, stress 25 gives
    // elastic strain 6.25 and nonlinear strain 10, hence q^2 = 16.25.
    // When the inverse is solved, then it returns that stress within rounding.
    let slenderness = core::f64::consts::PI / 16.25_f64.sqrt();
    let stress = tangent_modulus_stress(4.0_f64, 0.5, 2.0, slenderness).unwrap();
    assert!((stress - 25.0).abs() < 64.0 * f64::EPSILON * 25.0);
}

#[test]
fn zero_equal_eccentricities_preserve_the_elastic_cap() {
    // Given equal zero ends, when yield exceeds Euler stress, then Euler caps the result.
    for yield_stress in [0.5_f64, 1.0, 2.0] {
        let actual =
            secant_yield_stress_unequal(yield_stress, 1.0, core::f64::consts::PI, 0.0, 0.0)
                .unwrap();
        assert_eq!(actual.to_bits(), yield_stress.min(1.0).to_bits());
    }
}

#[test]
fn clamped_search_starts_at_a_positive_mode() {
    // Given a short plate, when only mode one can govern, then its mode is one.
    let [_, m] = plate_k_compression_clamped(0.2_f64).unwrap();
    assert_eq!(m.to_bits(), 1.0_f64.to_bits());
    let report = common::replay::<f64, _>("plate_k_compression", "-", |c| {
        Ok(plate_k_compression(c.arg(0))?.to_vec())
    });
    assert!(report.rows > 0);
}

#[test]
fn unequal_secant_at_the_endpoint_to_interior_maximum_boundary() {
    // Given end eccentricities at the boundary where the maximum leaves the end,
    // when the yield stress is twice the axial stress, then stress one is an exact root.
    for i in 1..=16_u32 {
        let slenderness = f64::from(i) / 8.0;
        let u = slenderness / 2.0;
        let c = libm::cos(u);
        let sn = libm::sin(u);
        let beta = c * c - sn * sn;
        let actual = secant_yield_stress_unequal(2.0, 1.0, slenderness, beta, 1.0).unwrap();
        assert_eq!(
            actual.to_bits(),
            1.0_f64.to_bits(),
            "slenderness {slenderness}"
        );
    }
}

#[test]
fn free_edge_f32_roots_match_the_rounded_oracle() {
    // Given generated f32 roots, when evaluated, then their rounded oracle bits agree.
    let mut rows = 0;
    for line in include_str!("data/plate_free_f32.tsv").lines() {
        let fields: Vec<_> = line.split('\t').collect();
        if fields.first() != Some(&"plate_k_compression_free_edge") || fields.get(5) != Some(&"-") {
            continue;
        }
        rows += 1;
        let args: Vec<f32> = fields[3].split(',').map(|x| x.parse().unwrap()).collect();
        let expected: f32 = fields[6].parse().unwrap();
        let actual =
            ricemath_stability::plate::plate_k_compression_free_edge(args[0], args[1]).unwrap();
        assert_eq!(actual.to_bits(), expected.to_bits(), "{line}");
    }
    assert!(rows >= 20);
}

#[test]
fn free_edge_square_plate_matches_the_rounded_f64_oracle() {
    // Given the generated square-plate reference, when evaluated, then its result bits agree.
    let mut rows = 0;
    for line in include_str!("data/plate_free.tsv").lines() {
        let fields: Vec<_> = line.split('\t').collect();
        if fields.get(2) != Some(&"a1n0.3") {
            continue;
        }
        rows += 1;
        let args: Vec<f64> = fields[3].split(',').map(|x| x.parse().unwrap()).collect();
        let expected: f64 = fields[6].parse().unwrap();
        let actual =
            ricemath_stability::plate::plate_k_compression_free_edge(args[0], args[1]).unwrap();
        assert_eq!(actual.to_bits(), expected.to_bits());
    }
    assert_eq!(rows, 1);
}
