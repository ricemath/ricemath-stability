//! Tests of the stability functions and the end restraint for a target K.

use ricemath_stability::alignment::{
    g_for_k_braced, g_for_k_sway, stability_functions,
};
use ricemath_stability::{Error, Float, k_braced, k_sway};

fn run<T: Float>(text: &str) -> (usize, usize) {
    let mut rows = 0;
    let mut errors = 0;
    for line in text.lines().filter(|line| !line.starts_with('#')).skip(1) {
        let fields: Vec<&str> = line.split('\t').collect();
        assert_eq!(fields.len(), 10, "{line}");
        let args: Vec<T> = fields[3]
            .split(',')
            .map(|v| T::from_f64(v.parse().unwrap()))
            .collect();
        let idx: usize = fields[4].parse().unwrap();
        let got: Result<Vec<T>, Error> = match fields[0] {
            "g_for_k_braced" => g_for_k_braced(args[0], args[1]).map(|v| vec![v]),
            "g_for_k_sway" => g_for_k_sway(args[0], args[1]).map(|v| vec![v]),
            "stability_functions" => stability_functions(args[0]).map(|v| v.to_vec()),
            other => panic!("unknown function {other}"),
        };
        if fields[5] != "-" {
            errors += 1;
            let name = fields[5].trim_start_matches("InvalidInput:");
            assert!(
                matches!(got, Err(Error::InvalidInput { name: n, .. }) if n == name),
                "{line}"
            );
            continue;
        }
        let values = got.unwrap();
        let oracle: f64 = fields[6].parse().unwrap();
        let scale: f64 = fields[7].parse().unwrap();
        let k: f64 = fields[8].parse().unwrap();
        let value = values.get(idx).unwrap().to_f64();
        assert!(
            (value - oracle).abs() <= k * T::EPSILON.to_f64() * scale,
            "{line}: {value}"
        );
        rows += 1;
    }
    (rows, errors)
}

#[test]
fn fixture_rows_f64_and_f32() {
    for (rows, errors) in [
        run::<f64>(include_str!("data/alignment_inverse.tsv")),
        run::<f32>(include_str!("data/alignment_inverse_f32.tsv")),
    ] {
        assert!(rows > 10);
        assert!(errors > 5);
    }
}

#[test]
fn round_trips_and_properties() {
    for (k, gb) in [(0.6_f64, 0.1), (0.7, 2.0), (0.8, 5.0), (0.9, 10.0)] {
        let ga = g_for_k_braced(k, gb).unwrap();
        assert!((k_braced(ga, gb).unwrap() - k).abs() < 1e-9, "{k} {gb}");
    }
    for (k, gb) in [(1.1_f64, 0.1), (1.3, 1.0), (2.0, 5.0), (2.5, 10.0)] {
        let ga = g_for_k_sway(k, gb).unwrap();
        assert!((k_sway(ga, gb).unwrap() - k).abs() < 1e-9, "{k} {gb}");
    }
    assert_eq!(stability_functions(0.0_f64).unwrap(), [4.0, 2.0]);
    let mut last = f64::INFINITY;
    for i in 0..20 {
        let s = stability_functions(f64::from(i) * 0.19).unwrap()[0];
        assert!(s < last);
        last = s;
    }
}
