//! Unequal eccentricities: generated O/S/X references and route P properties.
mod common;
use ricemath_stability::secant::{
    secant_max_stress, secant_max_stress_unequal, secant_yield_stress, secant_yield_stress_unequal,
};
use ricemath_stability::{Error, Float};
fn rows<T: Float>(text: &str) {
    let mut count = [0; 3];
    for line in text
        .lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("function"))
    {
        let f: Vec<_> = line.split('\t').collect();
        assert_eq!(f.len(), 10);
        let a: Vec<_> = f[3]
            .split(',')
            .map(|v| T::from_f64(v.parse().unwrap()))
            .collect();
        let inverse = f[0] == "secant_yield_stress_unequal";
        let y = if inverse {
            secant_yield_stress_unequal(a[0], a[1], a[2], a[3], a[4])
        } else {
            secant_max_stress_unequal(a[0], a[1], a[2], a[3], a[4])
        };
        if f[5] == "-" {
            count[usize::from(inverse)] += 1;
            let n = |i: usize| f[i].parse::<f64>().unwrap();
            let y = y.unwrap().to_f64();
            let bound = n(8) * T::EPSILON.to_f64() * n(7);
            assert!((y - n(6)).abs() <= bound, "{line}: {y}");
            assert!((y - n(9)).abs() <= bound + (n(9) - n(6)).abs(), "{line}: X");
        } else {
            count[2] += 1;
            match y.unwrap_err() {
                Error::InvalidInput { name, .. } => {
                    assert_eq!(f[5], format!("InvalidInput:{name}"));
                }
                error => panic!("unexpected {error}"),
            }
        }
    }
    assert!(count[0] >= 180 && count[1] >= 45 && count[2] >= 5);
}
#[test]
fn generated_rows_f64_and_f32() {
    rows::<f64>(include_str!("data/secant_unequal.tsv"));
    rows::<f32>(include_str!("data/secant_unequal_f32.tsv"));
}
fn properties<T: Float>() {
    let e = T::from_f64(200_000.0);
    for length in [20.0, 80.0, 200.0] {
        let l = T::from_f64(length);
        let sigma = ricemath_stability::euler_stress(e, l).unwrap() * T::from_f64(0.3);
        for b in [1e-6, 0.3, 2.0] {
            let b = T::from_f64(b);
            assert_eq!(
                secant_max_stress_unequal(sigma, e, l, b, b),
                secant_max_stress(sigma, e, l, b)
            );
            let sy = T::from_f64(250.0);
            assert_eq!(
                secant_yield_stress_unequal(sy, e, l, b, b),
                secant_yield_stress(sy, e, l, b)
            );
            let mut previous = T::ZERO;
            for beta in [-1.0, -0.5, 0.0, 0.5, 1.0] {
                let a = T::from_f64(beta) * b;
                let stress = secant_max_stress_unequal(sigma, e, l, a, b).unwrap();
                assert!(stress >= previous);
                previous = stress;
                let back = secant_yield_stress_unequal(stress, e, l, a, b).unwrap();
                assert!((back - sigma).abs() <= T::from_f64(32.0) * T::EPSILON * sigma);
            }
        }
        assert_eq!(
            secant_max_stress_unequal(sigma, e, l, T::ZERO, T::ZERO),
            Ok(sigma)
        );
        assert_eq!(
            secant_yield_stress_unequal(sigma, e, l, T::ZERO, T::ZERO),
            Ok(sigma)
        );
    }
}
#[test]
fn route_p_equal_ends_round_trip_and_monotonicity() {
    properties::<f64>();
    properties::<f32>();
    assert!(
        common::replay::<f64, _>("secant_max_stress", "-", |c| {
            Ok(vec![secant_max_stress(
                c.arg(0),
                c.arg(1),
                c.arg(2),
                c.arg(3),
            )?])
        })
        .rows
            > 0
    );
}
