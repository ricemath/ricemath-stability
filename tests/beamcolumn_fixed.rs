//! Fixed-ended amplification: generated O/S/X rows and route P checks.
mod common;
use ricemath_stability::beamcolumn::{
    amplification_fixed_point_load, amplification_fixed_uniform_end,
    amplification_fixed_uniform_mid,
};
use ricemath_stability::{Error, Float};

fn evaluate<T: Float>(name: &str, p: T) -> Result<T, Error> {
    match name {
        "amplification_fixed_uniform_end" => amplification_fixed_uniform_end(p),
        "amplification_fixed_uniform_mid" => amplification_fixed_uniform_mid(p),
        "amplification_fixed_point_load" => amplification_fixed_point_load(p),
        _ => panic!("unknown function {name}"),
    }
}
fn replay<T: Float>(text: &str) {
    let mut values = 0;
    let mut errors = 0;
    for line in text
        .lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("function"))
    {
        let f: Vec<_> = line.split('\t').collect();
        assert_eq!(f.len(), 10);
        let result = evaluate(f[0], T::from_f64(f[3].parse().unwrap()));
        if f[5] == "-" {
            let number = |i: usize| f[i].parse::<f64>().unwrap();
            let y = result.unwrap().to_f64();
            let bound = number(8) * T::EPSILON.to_f64() * number(7);
            assert!((y - number(6)).abs() <= bound, "{line}: {y}");
            assert!(
                (y - number(9)).abs() <= bound + (number(9) - number(6)).abs(),
                "{line}: X"
            );
            values += 1;
        } else {
            assert!(
                matches!(result, Err(Error::InvalidInput { name: "p", .. })),
                "{line}"
            );
            errors += 1;
        }
    }
    assert_eq!((values, errors), (36, 12));
}
#[test]
fn generated_rows_f64_and_f32() {
    replay::<f64>(include_str!("data/beamcolumn_fixed.tsv"));
    replay::<f32>(include_str!("data/beamcolumn_fixed_f32.tsv"));
}
fn properties<T: Float>() {
    for name in [
        "amplification_fixed_uniform_end",
        "amplification_fixed_uniform_mid",
        "amplification_fixed_point_load",
    ] {
        assert_eq!(evaluate(name, T::ZERO).unwrap(), T::ONE);
        assert_eq!(evaluate(name, -T::ZERO).unwrap(), T::ONE);
        for p in [T::MIN_POSITIVE, T::MIN_POSITIVE * T::EPSILON] {
            assert_eq!(evaluate(name, p).unwrap(), T::ONE);
        }
        let mut previous = T::ONE;
        for p in [
            0.01, 0.4, 0.405, 0.406, 0.5, 0.999, 1.0, 1.001, 2.0, 3.5, 3.9999,
        ] {
            let value = evaluate(name, T::from_f64(p)).unwrap();
            assert!(value.is_finite() && value > previous, "{name}: {p}");
            previous = value;
        }
        assert!(evaluate(name, T::from_u32(4) - T::TWO * T::EPSILON).unwrap() > previous);
    }
    let p = T::from_f64(1e-6);
    let first = T::ONE + p * T::PI * T::PI / T::from_u32(60);
    assert!(
        (amplification_fixed_uniform_end(p).unwrap() - first).abs()
            <= p * p / T::from_u32(20) + T::from_u32(4) * T::EPSILON
    );
}
#[test]
fn route_p_limits_monotonicity_and_regular_pinned_euler_load() {
    properties::<f64>();
    properties::<f32>();
    let report = common::replay::<f64, _>("amplification_point_load", "-", |c| {
        Ok(vec![
            ricemath_stability::beamcolumn::amplification_point_load(c.arg(0))?,
        ])
    });
    assert!(report.rows > 0);
}
