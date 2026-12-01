//! Clamped unloaded edges: generated O/S/X rows and route P mechanics checks.
mod common;

use ricemath_stability::plate::{plate_k_compression, plate_k_compression_clamped};
use ricemath_stability::{Error, Float};

fn replay<T: Float>(text: &str) {
    let mut counts = [0; 3];
    for line in text
        .lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("function"))
    {
        let f: Vec<_> = line.split('\t').collect();
        assert_eq!(f.len(), 10, "{line}");
        assert_eq!(f[0], "plate_k_compression_clamped");
        let alpha = T::from_f64(f[3].parse().unwrap());
        let result = plate_k_compression_clamped(alpha);
        if f[5] != "-" {
            counts[2] += 1;
            match result.unwrap_err() {
                Error::InvalidInput { name, .. } => {
                    assert_eq!(f[5], format!("InvalidInput:{name}"));
                }
                Error::NotFinite => assert_eq!(f[5], "NotFinite"),
                Error::NotConverged { .. } => assert_eq!(f[5], "NotConverged"),
                error => panic!("unexpected error {error}"),
            }
            continue;
        }
        let index: usize = f[4].parse().unwrap();
        counts[index] += 1;
        let y = result.unwrap()[index].to_f64();
        let number = |i: usize| f[i].parse::<f64>().unwrap();
        let bound = number(8) * T::EPSILON.to_f64() * number(7);
        assert!((y - number(6)).abs() <= bound, "{line}: {y}");
        assert!(
            (y - number(9)).abs() <= bound + (number(9) - number(6)).abs(),
            "{line}: X"
        );
    }
    assert!(counts.iter().all(|n| *n >= 7));
}

#[test]
fn generated_rows_f64_and_f32() {
    replay::<f64>(include_str!("data/plate_clamped.tsv"));
    replay::<f32>(include_str!("data/plate_clamped_f32.tsv"));
}

fn properties<T: Float>() {
    for a in [0.2, 0.4, 0.66, 1.0, 1.5, 2.0, 5.0, 10.0, 20.0, 1000.0] {
        let alpha = T::from_f64(a);
        let [k, m] = plate_k_compression_clamped(alpha).unwrap();
        assert!(k >= T::from_f64(6.97));
        let [simple, simple_m] = plate_k_compression(alpha).unwrap();
        assert!(k > simple);
        // Replacing the clamped root by pi/2 recovers the simply supported formula.
        let q = T::FRAC_PI_2 / (alpha / simple_m);
        let z = T::FRAC_PI_2;
        let v = T::TWO * (z * z + q * q) / (T::PI * q);
        assert!((v * v - simple).abs() <= T::from_f64(32.0) * T::EPSILON * simple);
        assert!(m >= T::ONE && m.floor().to_f64().to_bits() == m.to_f64().to_bits());
    }
    let [long, _] = plate_k_compression_clamped(T::from_f64(1000.0)).unwrap();
    let [square, _] = plate_k_compression_clamped(T::ONE).unwrap();
    assert!(long < square && long < T::from_f64(6.98));
}

#[test]
fn route_p_lower_bounds_and_long_plate_limit() {
    properties::<f64>();
    properties::<f32>();
    assert!(
        common::replay::<f64, _>("plate_k_compression", "-", |c| {
            Ok(plate_k_compression(c.arg(0))?.to_vec())
        })
        .rows
            > 0
    );
}

#[test]
fn extreme_aspect_ratios_terminate() {
    assert!(matches!(
        plate_k_compression_clamped(2.0 / f64::EPSILON),
        Err(Error::NotConverged { .. })
    ));
    assert!(matches!(
        plate_k_compression_clamped(2.0 / f32::EPSILON),
        Err(Error::NotConverged { .. })
    ));
    for alpha in [f64::from_bits(1), f64::MIN_POSITIVE, f64::MAX] {
        assert_eq!(plate_k_compression_clamped(alpha), Err(Error::NotFinite));
    }
    for alpha in [f32::from_bits(1), f32::MIN_POSITIVE, f32::MAX] {
        assert_eq!(plate_k_compression_clamped(alpha), Err(Error::NotFinite));
    }
    // Exercise interval narrowing as well as the scan used for ordinary plates.
    let [k, m] = plate_k_compression_clamped(10_000.0_f64).unwrap();
    assert!((6.97..6.98).contains(&k) && m >= 10_000.0 / 0.7);
}
