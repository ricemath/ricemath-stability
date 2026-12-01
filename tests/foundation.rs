//! Tests of pinned-column buckling on an elastic foundation.

use ricemath_stability::euler::euler_load_foundation;
use ricemath_stability::{Error, Float};

fn run<T: Float>(text: &str) -> (usize, usize) {
    let mut rows = 0;
    let mut errors = 0;
    for line in text.lines().filter(|line| !line.starts_with('#')).skip(1) {
        let fields: Vec<&str> = line.split('\t').collect();
        assert_eq!(fields.len(), 10, "{line}");
        assert_eq!(fields[0], "euler_load_foundation");
        let args: Vec<T> = fields[3]
            .split(',')
            .map(|v| T::from_f64(v.parse().unwrap()))
            .collect();
        let idx: usize = fields[4].parse().unwrap();
        let got = euler_load_foundation(args[0], args[1], args[2], args[3]);
        if fields[5] != "-" {
            errors += 1;
            assert!(
                matches!(got, Err(Error::InvalidInput { .. }) | Err(Error::NotFinite)),
                "{line}"
            );
            continue;
        }
        let values = got.unwrap();
        let oracle: f64 = fields[6].parse().unwrap();
        let scale: f64 = fields[7].parse().unwrap();
        let k: f64 = fields[8].parse().unwrap();
        assert!(
            (values[idx].to_f64() - oracle).abs() <= k * T::EPSILON.to_f64() * scale,
            "{line}: {}",
            values[idx]
        );
        rows += 1;
    }
    (rows, errors)
}

#[test]
fn fixture_rows_f64_and_f32() {
    assert_eq!(run::<f64>(include_str!("data/foundation.tsv")), (0, 0));
    assert_eq!(run::<f32>(include_str!("data/foundation_f32.tsv")), (0, 0));
}

#[test]
fn foundation_properties_and_input_errors() {
    let e = 200e9_f64;
    let i = 8e-6;
    let l = 4.0;
    assert_eq!(
        euler_load_foundation(e, i, l, 0.0).unwrap(),
        [ricemath_stability::euler::euler_load(e, i, l).unwrap(), 1.0]
    );
    let low = euler_load_foundation(e, i, l, 1e5).unwrap()[0];
    let high = euler_load_foundation(e, i, l, 1e6).unwrap()[0];
    assert!(high >= low);
    let long = euler_load_foundation(e, i, 1e8, 1e6).unwrap()[0];
    let limit = 2.0 * (1e6 * e * i).sqrt();
    assert!(long >= limit * (1.0 - 1e-12));
    assert!((long - limit).abs() / limit < 1e-7);
    assert!(matches!(
        euler_load_foundation(0.0_f64, 1.0, 1.0, 0.0),
        Err(Error::InvalidInput { name: "e", .. })
    ));
    assert!(matches!(
        euler_load_foundation(1.0_f64, 1.0, 1.0, -1.0),
        Err(Error::InvalidInput { name: "k_f", .. })
    ));
}
