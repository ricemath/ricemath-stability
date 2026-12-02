//! Two-segment column reference rows and mechanics properties.

use ricemath_stability::euler::{euler_load, stepped_column_factor};
use ricemath_stability::{Error, Float};

fn replay<T: Float>(text: &str) {
    let mut counts = (0, 0);
    for line in text.lines().filter(|s| !s.starts_with('#')).skip(1) {
        let fields: Vec<_> = line.split('\t').collect();
        let [function, _, case, args, _, error, oracle, scale, k, x] = fields.as_slice() else {
            panic!("invalid row: {line}");
        };
        assert_eq!(*function, "stepped_column_factor");
        let args: Vec<T> = args
            .split(',')
            .map(|v| T::from_f64(v.parse().unwrap()))
            .collect();
        let &[e, i1, l1, n1, i2, l2, n2] = args.as_slice() else {
            panic!("invalid arguments: {line}");
        };
        let result = stepped_column_factor(e, i1, l1, n1, i2, l2, n2);
        if let Some(name) = error.strip_prefix("InvalidInput:") {
            assert!(matches!(result, Err(Error::InvalidInput { name: got, .. }) if got == name));
            counts.1 += 1;
        } else if *error == "NotFinite" {
            assert_eq!(result, Err(Error::NotFinite));
            counts.1 += 1;
        } else {
            assert_eq!(*error, "-");
            let oracle: f64 = oracle.parse().unwrap();
            let bound =
                k.parse::<f64>().unwrap() * T::EPSILON.to_f64() * scale.parse::<f64>().unwrap();
            let got = result.unwrap().to_f64();
            assert!(
                (got - oracle).abs() <= bound,
                "{case}: {got} vs {oracle}, bound {bound}"
            );
            let x: f64 = x.parse().unwrap();
            assert!(
                (x - oracle).abs() <= 1e-12 * oracle.abs(),
                "route X: {case}"
            );
            counts.0 += 1;
        }
    }
    assert_eq!(counts, (18, 8));
}

#[test]
fn fixture_rows_f64_and_f32() {
    replay::<f64>(include_str!("data/stepped_column.tsv"));
    replay::<f32>(include_str!("data/stepped_column_f32.tsv"));
}

fn properties<T: Float>() {
    let f = T::from_f64;
    for split in [0.25, 1.0, 4.0] {
        let factor =
            stepped_column_factor(f(200.0), f(3.0), f(split), T::ONE, f(3.0), T::ONE, T::ONE)
                .unwrap();
        let uniform = euler_load(f(200.0), f(3.0), f(2.0 * (split + 1.0))).unwrap();
        assert!((factor - uniform).abs() <= f(16.0) * T::EPSILON * uniform);
    }
    let base =
        stepped_column_factor(f(200.0), T::ONE, T::ONE, T::ONE, T::ONE, T::ONE, f(0.2)).unwrap();
    let stiff_base =
        stepped_column_factor(f(200.0), T::TWO, T::ONE, T::ONE, T::ONE, T::ONE, f(0.2)).unwrap();
    let stiff_top =
        stepped_column_factor(f(200.0), T::ONE, T::ONE, T::ONE, T::TWO, T::ONE, f(0.2)).unwrap();
    assert!(stiff_base > base && stiff_top > base);
    for (index, name) in ["e", "i1", "l1", "n1", "i2", "l2", "n2"]
        .into_iter()
        .enumerate()
    {
        for bad in [T::ZERO, -T::ONE, T::NAN, T::INFINITY] {
            let mut args = [T::ONE; 7];
            *args.get_mut(index).unwrap() = bad;
            let [e, i1, l1, n1, i2, l2, n2] = args;
            assert!(
                matches!(stepped_column_factor(e, i1, l1, n1, i2, l2, n2), Err(Error::InvalidInput { name: got, .. }) if got == name)
            );
        }
    }
}

#[test]
fn uniform_limit_monotonicity_and_input_errors() {
    properties::<f64>();
    properties::<f32>();
}
