//! Monosymmetric lateral-torsional buckling replay and mechanics properties.
mod common;

use ricemath_stability::ltb::{ltb_moment, ltb_moment_monosymmetric};
use ricemath_stability::{Error, Float};

fn replay<T: Float>(text: &str) {
    let mut rows = 0;
    for line in text
        .lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("function"))
    {
        let f: Vec<_> = line.split('\t').collect();
        assert_eq!(f.len(), 10, "{line}");
        let a: Vec<T> = f[3]
            .split(',')
            .map(|v| T::from_f64(v.parse().unwrap()))
            .collect();
        let got = ltb_moment_monosymmetric(a[0], a[1], a[2], a[3], a[4], a[5], a[6]);
        if f[5] == "-" {
            let y = got.unwrap().to_f64();
            let n = |i: usize| f[i].parse::<f64>().unwrap();
            assert!(
                (y - n(6)).abs() <= n(8) * T::EPSILON.to_f64() * n(7),
                "{line}: {y}"
            );
            assert!(
                (y - n(9)).abs() <= n(8) * T::EPSILON.to_f64() * n(7) + (n(9) - n(6)).abs(),
                "{line}: X"
            );
        } else {
            match got.unwrap_err() {
                Error::InvalidInput { name, .. } => {
                    assert_eq!(f[5], format!("InvalidInput:{name}"));
                }
                Error::NotFinite => assert_eq!(f[5], "NotFinite"),
                e => panic!("unexpected {e}"),
            }
        }
        rows += 1;
    }
    assert!(rows > 50);
}

#[test]
fn generated_rows_f64_and_f32() {
    replay::<f64>(include_str!("data/ltb_mono.tsv"));
    replay::<f32>(include_str!("data/ltb_mono_f32.tsv"));
    let _ = common::replay::<f64, _>("ltb_moment", "-", |c| {
        Ok(vec![ltb_moment(
            c.arg(0),
            c.arg(1),
            c.arg(2),
            c.arg(3),
            c.arg(4),
            c.arg(5),
            c.arg(6),
            c.arg(7),
        )?])
    });
}

#[test]
fn route_p_properties() {
    for l in [100.0_f64, 1000.0, 3000.0] {
        let args = (2e5, 8e4, 1e6, 1e4, 1e10);
        let zero =
            ltb_moment_monosymmetric(args.0, args.1, args.2, args.3, args.4, 0.0, l).unwrap();
        let plain = ltb_moment(args.0, args.1, args.2, args.3, args.4, l, 1.0, 1.0).unwrap();
        assert!((zero - plain).abs() <= 16.0 * f64::EPSILON * plain);
        let p = core::f64::consts::PI.powi(2) * args.0 * args.2 / (l * l);
        let c = args.4 / args.2 + args.1 * args.3 / p;
        for b in [0.01, 0.1, 1.0] {
            let plus =
                ltb_moment_monosymmetric(args.0, args.1, args.2, args.3, args.4, b, l).unwrap();
            let minus =
                ltb_moment_monosymmetric(args.0, args.1, args.2, args.3, args.4, -b, l).unwrap();
            assert!(plus > zero);
            assert!(
                (plus * minus - p * p * c).abs() <= 512.0 * f64::EPSILON * (plus * minus).abs()
            );
        }
    }
}
