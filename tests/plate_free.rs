//! Free unloaded edge: generated O/S/X rows and route P mechanics checks.
mod common;
use ricemath_stability::plate::{plate_k_compression, plate_k_compression_free_edge};
use ricemath_stability::{Error, Float};

fn replay<T: Float>(text: &str) {
    let mut counts = [0; 2];
    for line in text
        .lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("function"))
    {
        let f: Vec<_> = line.split('\t').collect();
        assert_eq!(f.len(), 10, "{line}");
        assert_eq!(f[0], "plate_k_compression_free_edge");
        let args: Vec<T> = f[3]
            .split(',')
            .map(|v| T::from_f64(v.parse().unwrap()))
            .collect();
        let result = plate_k_compression_free_edge(args[0], args[1]);
        if f[5] != "-" {
            counts[1] += 1;
            match result.unwrap_err() {
                Error::InvalidInput { name, .. } => {
                    assert_eq!(f[5], format!("InvalidInput:{name}"), "{line}");
                }
                Error::NotFinite => assert_eq!(f[5], "NotFinite"),
                Error::NotConverged { .. } => assert_eq!(f[5], "NotConverged"),
                error => panic!("unexpected error {error}"),
            }
            continue;
        }
        counts[0] += 1;
        let y = result.unwrap().to_f64();
        let number = |i: usize| f[i].parse::<f64>().unwrap();
        let bound = number(8) * T::EPSILON.to_f64() * number(7);
        assert!((y - number(6)).abs() <= bound, "{line}: {y}");
        assert!(
            (y - number(9)).abs() <= bound + (number(9) - number(6)).abs(),
            "{line}: X"
        );
    }
    assert!(counts.iter().all(|n| *n >= 4));
}

#[test]
fn generated_rows_f64_and_f32() {
    replay::<f64>(include_str!("data/plate_free.tsv"));
    replay::<f32>(include_str!("data/plate_free_f32.tsv"));
}

fn properties<T: Float>() {
    for nu in [0.0, 0.3, 0.5] {
        let nu = T::from_f64(nu);
        let mut previous = T::INFINITY;
        for a in [1.0, 2.0, 5.0, 20.0, 1000.0, 1.0e6] {
            let alpha = T::from_f64(a);
            let k = plate_k_compression_free_edge(alpha, nu).unwrap();
            assert!(
                k < previous,
                "k falls with alpha: alpha={a}, nu={}, k={}, previous={}",
                nu.to_f64(),
                k.to_f64(),
                previous.to_f64()
            );
            previous = k;
            assert!(k > T::ONE / (alpha * alpha));
            assert!(k < plate_k_compression(alpha).unwrap()[0]);
        }
        let long = plate_k_compression_free_edge(T::from_f64(1.0e6), nu).unwrap();
        let limit = 6.0 * (1.0 - nu.to_f64()) / (core::f64::consts::PI * core::f64::consts::PI);
        assert!((long.to_f64() - limit).abs() < 0.05 * limit);
    }
}

#[test]
fn route_p_monotone_bounded_and_long_plate_limit() {
    properties::<f64>();
    properties::<f32>();
    let report = common::replay::<f64, _>("plate_k_compression", "-", |c| {
        Ok(plate_k_compression(c.arg(0))?.to_vec())
    });
    assert!(report.rows > 0);
}

#[test]
fn negative_poisson_ratio_is_rejected() {
    for alpha in [0.1, 1.0, 1.0e6] {
        for nu in [-0.5, -f64::EPSILON] {
            assert!(matches!(
                plate_k_compression_free_edge(alpha, nu),
                Err(Error::InvalidInput { name: "nu", .. })
            ));
            assert!(matches!(
                plate_k_compression_free_edge(f32::from_f64(alpha), f32::from_f64(nu)),
                Err(Error::InvalidInput { name: "nu", .. })
            ));
        }
    }
}
