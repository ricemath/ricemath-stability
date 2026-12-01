//! Tangent modulus: generated O/S/X replay, input errors and route P properties.
mod common;

use ricemath_stability::johnson::{tangent_modulus, tangent_modulus_stress};
use ricemath_stability::{Error, Float, euler_stress};

fn replay<T: Float>(text: &str) {
    let mut counts = [0; 2];
    for line in text
        .lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("function"))
    {
        let f: Vec<_> = line.split('\t').collect();
        assert_eq!(f.len(), 10, "{line}");
        let args: Vec<T> = f[3]
            .split(',')
            .map(|v| T::from_f64(v.parse().unwrap()))
            .collect();
        let result = match f[0] {
            "tangent_modulus" => {
                counts[0] += 1;
                tangent_modulus(args[0], args[1], args[2], args[3])
            }
            "tangent_modulus_stress" => {
                counts[1] += 1;
                tangent_modulus_stress(args[0], args[1], args[2], args[3])
            }
            name => panic!("unknown function {name}"),
        };
        if f[5] != "-" {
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
        let y = result.unwrap().to_f64();
        let number = |i: usize| f[i].parse::<f64>().unwrap();
        let bound = number(8) * T::EPSILON.to_f64() * number(7);
        assert!((y - number(6)).abs() <= bound, "{line}: {y}");
        if f[9] != "-" {
            assert!(
                (y - number(9)).abs() <= bound + (number(9) - number(6)).abs(),
                "{line}: X"
            );
        }
    }
    assert!(counts.iter().all(|n| *n > 50));
}

#[test]
fn generated_rows_f64_and_f32() {
    replay::<f64>(include_str!("data/tangent_modulus.tsv"));
    replay::<f32>(include_str!("data/tangent_modulus_f32.tsv"));
}

fn properties<T: Float>() {
    let e = T::from_f64(200_000.0);
    let sy = T::from_f64(250.0);
    for exponent in [1.01, 2.0, 5.0, 10.0, 25.0, 50.0] {
        let n = T::from_f64(exponent);
        assert_eq!(
            tangent_modulus(e, sy, n, T::ZERO).unwrap().to_f64(),
            e.to_f64()
        );
        let mut previous = T::MAX;
        for lambda in [5.0, 10.0, 30.0, 50.0, 100.0, 200.0, 300.0] {
            let lambda = T::from_f64(lambda);
            let stress = tangent_modulus_stress(e, sy, n, lambda).unwrap();
            assert!(stress > T::ZERO && stress < previous);
            assert!(stress <= euler_stress(e, lambda).unwrap());
            let et = tangent_modulus(e, sy, n, stress).unwrap();
            let q = T::PI / lambda;
            assert!((stress - q * q * et).abs() <= T::from_f64(256.0) * T::EPSILON * stress);
            previous = stress;
        }
    }
}

#[test]
fn route_p_limits_monotonicity_and_equilibrium() {
    properties::<f64>();
    properties::<f32>();
    // Replay the existing module API to guard the additive change.
    let report = common::replay::<f64, _>("johnson_stress", "-", |c| {
        Ok(vec![ricemath_stability::johnson::johnson_stress(
            c.arg(0),
            c.arg(1),
            c.arg(2),
        )?])
    });
    assert!(report.rows > 0);
}
