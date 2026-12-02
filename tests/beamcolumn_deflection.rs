//! Deflection amplification: generated O/S/X replay and route P properties.
mod common;
use ricemath_stability::beamcolumn::{
    amplification_point_load as moment, deflection_amplification_fixed_point_load as fixed_point,
    deflection_amplification_fixed_uniform_load as fixed_uniform,
    deflection_amplification_point_load as point, deflection_amplification_uniform_load as uniform,
};
use ricemath_stability::{Error, Float};

fn replay<T: Float>(text: &str) {
    let mut values = 0;
    let mut errors = 0;
    for line in text
        .lines()
        .filter(|l| l.contains('\t') && !l.starts_with("function"))
    {
        let f: Vec<_> = line.split('\t').collect();
        assert_eq!(f.len(), 10);
        let p = T::from_f64(f[3].parse().unwrap());
        let result = match f[0] {
            "deflection_amplification_uniform_load" => uniform(p),
            "deflection_amplification_point_load" => point(p),
            "deflection_amplification_fixed_uniform_load" => fixed_uniform(p),
            "deflection_amplification_fixed_point_load" => fixed_point(p),
            name => panic!("unknown function {name}"),
        };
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
            assert!(matches!(result, Err(Error::InvalidInput { name: "p", .. })));
            errors += 1;
        }
    }
    assert_eq!((values, errors), (20, 16));
}
#[test]
fn generated_rows_f64_and_f32() {
    replay::<f64>(include_str!("data/beamcolumn_deflection.tsv"));
    replay::<f32>(include_str!("data/beamcolumn_deflection_f32.tsv"));
}
fn properties<T: Float>() {
    let functions: [fn(T) -> Result<T, Error>; 4] = [uniform, point, fixed_uniform, fixed_point];
    for (i, f) in functions.into_iter().enumerate() {
        for p in [T::ZERO, T::MIN_POSITIVE, T::MIN_POSITIVE * T::EPSILON] {
            assert_eq!(f(p).unwrap(), T::ONE);
        }
        let mut previous = T::ONE;
        let limit = if i < 2 { 1.0 } else { 4.0 };
        for p in [0.01, 0.405, 0.406, 0.5, 0.999] {
            let value = f(T::from_f64(p * limit)).unwrap();
            assert!(value.is_finite() && value > previous);
            previous = value;
        }
        assert!(f(T::from_f64(limit) - T::TWO * T::EPSILON).unwrap() > previous);
        let p = T::from_f64(1e-4);
        let z = T::FRAC_PI_2 * T::FRAC_PI_2 * p;
        let coefficient = T::from_f64(match i {
            0 => 61.0 / 150.0,
            1 => 0.4,
            _ => 0.1,
        });
        assert!(
            (f(p).unwrap() - (T::ONE + coefficient * z)).abs()
                <= z * z + T::from_u32(4) * T::EPSILON
        );
    }
}
#[test]
fn route_p_limits_monotonicity_and_small_load() {
    properties::<f64>();
    properties::<f32>();
    let report = common::replay::<f64, _>("amplification_point_load", "-", |c| {
        Ok(vec![moment(c.arg(0))?])
    });
    assert!(report.rows > 0);
}
