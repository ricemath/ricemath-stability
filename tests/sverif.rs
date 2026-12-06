//! Independent verification of fresh rounded oracle inputs and contract regressions.
mod common;
use ricemath_stability::{self as r, Error, Float};

fn call<T: Float>(name: &str, args: &[T]) -> Result<Vec<T>, Error> {
    let mut a = args.iter().copied();
    let mut next = || a.next().expect("argument");
    match name {
        "euler_load" => Ok(vec![r::euler_load(next(), next(), next())?]),
        "euler_stress" => Ok(vec![r::euler_stress(next(), next())?]),
        "euler_slenderness" => Ok(vec![r::euler_slenderness(next(), next())?]),
        "secant_max_stress" => Ok(vec![r::secant_max_stress(next(), next(), next(), next())?]),
        "secant_yield_stress" => Ok(vec![r::secant_yield_stress(
            next(),
            next(),
            next(),
            next(),
        )?]),
        "johnson_transition" => Ok(vec![r::johnson_transition(next(), next())?]),
        "johnson_stress" => Ok(vec![r::johnson_stress(next(), next(), next())?]),
        "rankine_stress" => Ok(vec![r::rankine_stress(next(), next(), next())?]),
        "k_braced" => Ok(vec![r::k_braced(next(), next())?]),
        "k_sway" => Ok(vec![r::k_sway(next(), next())?]),
        "torsional_load" => Ok(vec![r::torsional_load(
            next(),
            next(),
            next(),
            next(),
            next(),
            next(),
        )?]),
        "flexural_torsional_symmetric" => Ok(vec![r::flexural_torsional_symmetric(
            next(),
            next(),
            next(),
        )?]),
        "flexural_torsional_load" => Ok(vec![r::flexural_torsional_load(
            next(),
            next(),
            next(),
            next(),
            next(),
            next(),
        )?]),
        "ltb_moment" => Ok(vec![r::ltb_moment(
            next(),
            next(),
            next(),
            next(),
            next(),
            next(),
            next(),
            next(),
        )?]),
        "ltb_length" => Ok(vec![r::ltb_length(
            next(),
            next(),
            next(),
            next(),
            next(),
            next(),
        )?]),
        "plate_k_compression" => Ok(r::plate_k_compression(next())?.to_vec()),
        "plate_k_biaxial" => Ok(r::plate_k_biaxial(next(), next())?.to_vec()),
        "plate_critical_stress" => Ok(vec![r::plate_critical_stress(
            next(),
            next(),
            next(),
            next(),
            next(),
        )?]),
        "amplification_uniform_load" => Ok(vec![r::amplification_uniform_load(next())?]),
        "amplification_point_load" => Ok(vec![r::amplification_point_load(next())?]),
        "amplification_end_moments" => Ok(vec![r::amplification_end_moments(next(), next())?]),
        _ => panic!("unknown function {name}"),
    }
}

#[test]
fn original_fixture_replay() {
    for (name, method) in common::PLAN {
        common::replay::<f64, _>(name, method, |c| {
            call(
                &c.function,
                &(0..c.arg_count()).map(|i| c.arg(i)).collect::<Vec<_>>(),
            )
        });
        common::replay::<f32, _>(name, method, |c| {
            call(
                &c.function,
                &(0..c.arg_count()).map(|i| c.arg(i)).collect::<Vec<_>>(),
            )
        });
    }
}

fn fresh<T: Float>(precision: &str) {
    let mut count = 0;
    for line in include_str!("sverif/generated/fresh_points.tsv")
        .lines()
        .filter(|l| !l.starts_with('#'))
        .skip(1)
    {
        let f: Vec<_> = line.split('\t').collect();
        if f[1] != precision {
            continue;
        }
        let args: Vec<T> = f[3]
            .split(',')
            .map(|v| T::from_f64(v.parse().unwrap()))
            .collect();
        let values = call(f[0], &args).unwrap();
        let index: usize = f[2].parse().unwrap();
        let y = values[index].to_f64();
        let o: f64 = f[4].parse().unwrap();
        let k: f64 = f[6].parse().unwrap();
        let bound = k * T::EPSILON.to_f64() * o.abs();
        assert!(
            y.is_finite() && (y - o).abs() <= bound,
            "{line}: actual={y:e} bound={bound:e}"
        );
        if f[5] != "-" {
            let x: f64 = f[5].parse().unwrap();
            assert!(
                (y - x).abs() <= bound + (x - o).abs(),
                "{line}: actual={y:e}"
            );
        }
        count += 1;
    }
    assert!(count >= 90);
}

#[test]
fn fresh_f64() {
    fresh::<f64>("f64");
}
#[test]
fn fresh_f32() {
    fresh::<f32>("f32");
}

#[test]
#[ignore = "SVERIF F1: inverse alignment checks gb before invalid k"]
fn f1_inverse_alignment_argument_order() {
    assert!(matches!(
        r::alignment::g_for_k_braced(0.0_f64, 0.0),
        Err(Error::InvalidInput { name: "k", .. })
    ));
}

#[test]
#[ignore = "SVERIF F2: Johnson transition loses a representable result to overflow"]
fn f2_johnson_transition_intermediate_overflow() {
    let value = r::johnson_transition(f32::MAX, f32::MAX).unwrap();
    let expected = core::f64::consts::PI * 2.0_f64.sqrt();
    assert!((f64::from(value) - expected).abs() <= 16.0 * f64::from(f32::EPSILON) * expected);
}
