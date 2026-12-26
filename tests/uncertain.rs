//! Uncertainty contracts and plain Euler fixture replay.
mod common;
use ricemath_stability::{
    Error, Float, beamcolumn, euler, johnson, ltb, plate, torsional,
    uncertain::{Measured, UncertainError, WarningKind},
};

#[test]
fn measured_contract_and_euler_exactness() {
    assert!(matches!(
        Measured::new(1.0, -1.0).map_err(UncertainError::from),
        Err(UncertainError::BadStdDev { input: "" })
    ));
    assert!(Measured::new(f64::NAN, 0.0).is_ok());
    let e = Measured::new(200_000.0_f64, 100.0).unwrap();
    let i = Measured::exact(8.0);
    let l = Measured::new(4.0, 0.01).unwrap();
    let result = euler::euler_load_u(e, i, l).unwrap();
    assert_eq!(
        result.value.to_bits(),
        euler::euler_load(e.value(), i.value(), l.value())
            .unwrap()
            .to_bits()
    );
    let exact = euler::euler_load_u(Measured::exact(2.0), i, Measured::exact(4.0)).unwrap();
    assert_eq!(exact.std_dev, 0.0);
    let near = euler::euler_load_u(Measured::new(1.0, 0.6).unwrap(), i, l).unwrap();
    assert_eq!(near.warning.unwrap().kind, WarningKind::NearLimit);
}

#[test]
fn covariance_contract() {
    let values = [200_000.0, 8.0, 4.0];
    let deviations = [100.0, 0.1, 0.01];
    let identity = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    let independent = euler::euler_load_propagate(values, deviations, None).unwrap();
    let explicit = euler::euler_load_propagate(values, deviations, Some(identity)).unwrap();
    assert_eq!(independent, explicit);
    for bad in [
        [[1.0, 0.2, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
        [[2.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
        [[1.0, 0.9, 0.9], [0.9, 1.0, -0.9], [0.9, -0.9, 1.0]],
    ] {
        assert!(matches!(
            euler::euler_load_propagate(values, deviations, Some(bad)),
            Err(UncertainError::BadCorrelation { .. })
        ));
    }
}

fn replay<T: Float>(c: &common::Case) -> Result<Vec<T>, Error> {
    euler::euler_load(c.arg(0), c.arg(1), c.arg(2)).map(|x| vec![x])
}
#[test]
fn plain_euler_fixtures() {
    common::replay::<f64, _>("euler_load", "-", replay);
    common::replay::<f32, _>("euler_load", "-", replay);
}

/// The functions with two outputs `[k, m]`: the reference is `k`.
fn reference_pair(name: &str, x: &[f64], u: &[f64], linked: bool) -> Option<(f64, Vec<f64>)> {
    macro_rules! call_k {
        ($function:path, $n:literal) => {{
            let values: [f64; $n] = x.try_into().unwrap();
            let deviations: [f64; $n] = u.try_into().unwrap();
            let correlation = linked.then_some([[1.0; $n]; $n]);
            let [k, _m] = $function(values, deviations, correlation).unwrap();
            Some((k.output.std_dev, k.gradient.to_vec()))
        }};
    }
    match name {
        "plate_k_compression" => call_k!(plate::plate_k_compression_propagate, 1),
        "plate_k_biaxial" => call_k!(plate::plate_k_biaxial_propagate, 2),
        "plate_k_compression_clamped" => call_k!(plate::plate_k_compression_clamped_propagate, 1),
        _ => None,
    }
}

fn reference_call(name: &str, x: &[f64], u: &[f64], linked: bool) -> (f64, Vec<f64>) {
    if let Some(pair) = reference_pair(name, x, u, linked) {
        return pair;
    }
    macro_rules! call {
        ($function:path, $n:literal) => {{
            let values: [f64; $n] = x.try_into().unwrap();
            let deviations: [f64; $n] = u.try_into().unwrap();
            let correlation = linked.then_some([[1.0; $n]; $n]);
            let result = $function(values, deviations, correlation).unwrap();
            (result.output.std_dev, result.gradient.to_vec())
        }};
    }
    match name {
        "euler_load" => call!(euler::euler_load_propagate, 3),
        "euler_stress" => call!(euler::euler_stress_propagate, 2),
        "euler_slenderness" => call!(euler::euler_slenderness_propagate, 2),
        "stepped_column_factor" => call!(euler::stepped_column_factor_propagate, 7),
        "euler_load_foundation" => {
            let result = euler::euler_load_foundation_propagate(
                x.try_into().unwrap(),
                u.try_into().unwrap(),
                linked.then_some([[1.0; 4]; 4]),
            )
            .unwrap()
            .load
            .unwrap();
            (result.output.std_dev, result.gradient.to_vec())
        }
        "amplification_uniform_load" => call!(beamcolumn::amplification_uniform_load_propagate, 1),
        "amplification_point_load" => call!(beamcolumn::amplification_point_load_propagate, 1),
        "amplification_fixed_uniform_end" => {
            call!(beamcolumn::amplification_fixed_uniform_end_propagate, 1)
        }
        "amplification_fixed_uniform_mid" => {
            call!(beamcolumn::amplification_fixed_uniform_mid_propagate, 1)
        }
        "amplification_fixed_point_load" => {
            call!(beamcolumn::amplification_fixed_point_load_propagate, 1)
        }
        "deflection_amplification_uniform_load" => call!(
            beamcolumn::deflection_amplification_uniform_load_propagate,
            1
        ),
        "deflection_amplification_point_load" => {
            call!(beamcolumn::deflection_amplification_point_load_propagate, 1)
        }
        "deflection_amplification_fixed_uniform_load" => call!(
            beamcolumn::deflection_amplification_fixed_uniform_load_propagate,
            1
        ),
        "deflection_amplification_fixed_point_load" => call!(
            beamcolumn::deflection_amplification_fixed_point_load_propagate,
            1
        ),
        "amplification_end_moments" => call!(beamcolumn::amplification_end_moments_propagate, 2),
        "johnson_transition" => call!(johnson::johnson_transition_propagate, 2),
        "johnson_stress" => call!(johnson::johnson_stress_propagate, 3),
        "rankine_stress" => call!(johnson::rankine_stress_propagate, 3),
        "tangent_modulus" => call!(johnson::tangent_modulus_propagate, 4),
        "ltb_moment" => call!(ltb::ltb_moment_propagate, 8),
        "ltb_length" => call!(ltb::ltb_length_propagate, 6),
        "ltb_moment_monosymmetric" => call!(ltb::ltb_moment_monosymmetric_propagate, 7),
        "torsional_load" => call!(torsional::torsional_load_propagate, 6),
        "plate_critical_stress" => call!(plate::plate_critical_stress_propagate, 5),
        "tangent_modulus_stress" => call!(johnson::tangent_modulus_stress_propagate, 4),
        "plate_k_compression_free_edge" => {
            call!(plate::plate_k_compression_free_edge_propagate, 2)
        }
        "flexural_torsional_symmetric" => {
            call!(torsional::flexural_torsional_symmetric_propagate, 3)
        }
        "flexural_torsional_load" => call!(torsional::flexural_torsional_load_propagate, 6),
        _ => panic!("unexpected reference function: {name}"),
    }
}
#[test]
fn fifty_digit_derivatives_and_covariance() {
    let parse = |s: &str| {
        s.split(',')
            .map(|v| v.parse::<f64>().unwrap())
            .collect::<Vec<_>>()
    };
    let mut rows = 0;
    for line in include_str!("data/uncertain_reference.tsv")
        .lines()
        .filter(|l| !l.starts_with('#'))
        .skip(1)
    {
        let fields: Vec<_> = line.split('\t').collect();
        let values = parse(fields[1]);
        let deviations = parse(fields[2]);
        let expected_gradient = parse(fields[4]);
        let expected = fields[5].parse::<f64>().unwrap();
        let (std_dev, gradient) =
            reference_call(fields[0], &values, &deviations, fields[3] == "linked");
        for (actual, expected) in gradient.iter().zip(&expected_gradient) {
            assert!(
                (actual - expected).abs() <= 1e-9 * expected.abs().max(1e-200),
                "{}: {actual} != {expected}",
                fields[0]
            );
        }
        // Linked inputs can cancel exactly. Use the sum of contribution magnitudes
        // as the relative scale in that case, rather than divide by zero.
        let scale = expected_gradient
            .iter()
            .zip(&deviations)
            .map(|(g, u)| (g * u).abs())
            .sum::<f64>();
        assert!(
            (std_dev - expected).abs() <= 1e-9 * scale.max(expected),
            "{}: {std_dev} != {expected}",
            fields[0]
        );
        rows += 1;
    }
    assert_eq!(rows, 162);
}

fn normal(seed: &mut u64) -> f64 {
    (0..12)
        .map(|_| {
            *seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
            f64::from(u32::try_from(*seed >> 32).unwrap()) / 4_294_967_296.0
        })
        .sum::<f64>()
        - 6.0
}
fn monte_carlo<const N: usize>(
    x: [f64; N],
    u: [f64; N],
    linked: bool,
    mut call: impl FnMut([f64; N]) -> f64,
) -> f64 {
    let mut seed = 71;
    let mut mean = 0.0;
    let mut sum = 0.0;
    for count in 1..=4000 {
        let shared = normal(&mut seed);
        let sample =
            core::array::from_fn(|i| x[i] + u[i] * if linked { shared } else { normal(&mut seed) });
        let value = call(sample);
        let delta = value - mean;
        mean += delta / f64::from(count);
        sum += delta * (value - mean);
    }
    (sum / 3999.0).sqrt()
}
#[test]
fn fixed_seed_monte_carlo_five_functions() {
    let samples = [
        (
            "euler_load",
            vec![200_000.0, 8.0, 4.0],
            vec![10.0, 0.001, 0.0001],
        ),
        ("euler_stress", vec![200_000.0, 100.0], vec![10.0, 0.01]),
        (
            "euler_slenderness",
            vec![200_000.0, 100.0],
            vec![10.0, 0.01],
        ),
        (
            "stepped_column_factor",
            vec![200.0, 3.0, 1.0, 1.0, 3.0, 2.0, 1.0],
            vec![0.01; 7],
        ),
        (
            "euler_load_foundation",
            vec![200.0, 3.0, 2.0, 5.0],
            vec![0.01; 4],
        ),
    ];
    for (name, x, u) in samples {
        let linked = name == "euler_load";
        let (analytic, _) = reference_call(name, &x, &u, linked);
        let observed = match name {
            "euler_load" => monte_carlo(
                x.as_slice().try_into().unwrap(),
                u.as_slice().try_into().unwrap(),
                linked,
                |[e, i, l]| euler::euler_load(e, i, l).unwrap(),
            ),
            "euler_stress" => monte_carlo(
                x.as_slice().try_into().unwrap(),
                u.as_slice().try_into().unwrap(),
                linked,
                |[e, l]| euler::euler_stress(e, l).unwrap(),
            ),
            "euler_slenderness" => monte_carlo(
                x.as_slice().try_into().unwrap(),
                u.as_slice().try_into().unwrap(),
                linked,
                |[e, s]| euler::euler_slenderness(e, s).unwrap(),
            ),
            "stepped_column_factor" => monte_carlo(
                x.as_slice().try_into().unwrap(),
                u.as_slice().try_into().unwrap(),
                linked,
                |[e, i1, l1, n1, i2, l2, n2]| {
                    euler::stepped_column_factor(e, i1, l1, n1, i2, l2, n2).unwrap()
                },
            ),
            _ => monte_carlo(
                x.as_slice().try_into().unwrap(),
                u.as_slice().try_into().unwrap(),
                linked,
                |[e, i, l, k]| euler::euler_load_foundation(e, i, l, k).unwrap()[0],
            ),
        };
        assert!(
            (observed / analytic - 1.0).abs() < 0.05,
            "{name}: {observed} versus {analytic}"
        );
    }
}

#[test]
fn foundation_crossings_warn_and_only_mode_is_unavailable() {
    let pi4 = core::f64::consts::PI.powi(4);
    for side in [-1.0, 1.0] {
        for linked in [false, true] {
            for multiple in [false, true] {
                let values = [1.0, 1.0, 1.0, 4.0 * pi4 + side * 0.001];
                let deviations = if multiple {
                    [0.0001, 0.0002, 0.0001, 0.1]
                } else {
                    [0.0, 0.0, 0.0, 0.1]
                };
                let result = euler::euler_load_foundation_propagate(
                    values,
                    deviations,
                    linked.then_some([[1.0; 4]; 4]),
                )
                .unwrap();
                assert!(result.mode.is_err());
                let load = result.load.unwrap();
                assert!(load.output.warning.is_some());
                let observed = monte_carlo(values, deviations, linked, |[e, i, l, k]| {
                    euler::euler_load_foundation(e, i, l, k).unwrap()[0]
                });
                assert!(
                    load.output.std_dev >= 0.99 * observed,
                    "{} versus {observed}",
                    load.output.std_dev
                );
                let reproduced = if linked {
                    load.gradient
                        .iter()
                        .zip(deviations)
                        .map(|(g, u)| g * u)
                        .sum::<f64>()
                        .abs()
                } else {
                    load.gradient
                        .iter()
                        .zip(deviations)
                        .map(|(g, u)| (g * u).powi(2))
                        .sum::<f64>()
                        .sqrt()
                };
                assert!((reproduced - load.output.std_dev).abs() < 1e-12);
            }
        }
    }
}

#[test]
fn all_euler_limits_name_the_input_and_nominal_errors_survive() {
    fn check<const N: usize>(
        names: [&str; N],
        values: [f64; N],
        mut run: impl FnMut(
            [f64; N],
            [f64; N],
        )
            -> Result<ricemath_stability::uncertain::Uncertain<f64>, UncertainError>,
    ) {
        for (index, name) in names.iter().enumerate() {
            let mut deviations = [0.0; N];
            deviations[index] = values[index] * 0.6;
            let result = run(values, deviations).unwrap();
            assert_eq!(result.warning.unwrap().input, *name);
            deviations[index] = f64::NAN;
            assert!(
                matches!(run(values, deviations), Err(UncertainError::BadStdDev { input }) if input == *name)
            );
            let mut invalid = values;
            invalid[index] = -1.0;
            assert!(
                matches!(run(invalid, [0.0; N]), Err(UncertainError::Plain(Error::InvalidInput { name: input, .. })) if input == *name)
            );
        }
    }
    check(["e", "i", "l_eff"], [200.0, 3.0, 2.0], |v, u| {
        euler::euler_load_propagate(v, u, None).map(|p| p.output)
    });
    check(["e", "slenderness"], [200.0, 3.0], |v, u| {
        euler::euler_stress_propagate(v, u, None).map(|p| p.output)
    });
    check(["e", "stress"], [200.0, 3.0], |v, u| {
        euler::euler_slenderness_propagate(v, u, None).map(|p| p.output)
    });
    check(
        ["e", "i1", "l1", "n1", "i2", "l2", "n2"],
        [200.0, 3.0, 1.0, 1.0, 3.0, 2.0, 1.0],
        |v, u| euler::stepped_column_factor_propagate(v, u, None).map(|p| p.output),
    );
    check(["e", "i", "l", "k_f"], [200.0, 3.0, 2.0, 1.0], |v, u| {
        euler::euler_load_foundation_propagate(v, u, None).map(|p| p.load.unwrap().output)
    });
}

#[test]
fn displays_invalid_deviations_and_unused_slopes() {
    use ricemath_stability::uncertain::{Unavailable, Uncertain, Warning};
    for bad in [-1.0, f64::NEG_INFINITY, f64::INFINITY, f64::NAN] {
        let error = Measured::new(1.0, bad).unwrap_err();
        assert_eq!(error.to_string(), "std_dev is negative, infinite or NaN");
    }
    let output = Uncertain {
        value: 2.0,
        std_dev: 0.1,
        warning: Some(Warning {
            kind: WarningKind::NearLimit,
            input: "e",
        }),
    };
    assert_eq!(output.to_string(), "2 +/- 0.1 (warning: near_limit: e)");
    assert_eq!(
        Unavailable { reason: "seam" }.to_string(),
        "unavailable: seam"
    );
    assert_eq!(
        UncertainError::BadStdDev { input: "e" }.to_string(),
        "std_dev of input `e` is negative, infinite or NaN"
    );
    assert_eq!(
        UncertainError::BadCorrelation {
            reason: "is invalid"
        }
        .to_string(),
        "correlation matrix is invalid"
    );
    let e = Measured::exact(1e-310_f64);
    let i = Measured::new(1e110, 1e100).unwrap();
    let length = Measured::exact(1e-100);
    assert!(euler::euler_load_u(e, i, length).is_ok());
    assert!(matches!(
        euler::euler_load_propagate(
            [e.value(), i.value(), length.value()],
            [0.0, i.std_dev(), 0.0],
            None
        ),
        Err(UncertainError::Unavailable(_))
    ));
}

fn exact_replay<T: Float>(c: &common::Case) -> Result<Vec<T>, Error> {
    let result = match c.function.as_str() {
        "euler_load" => euler::euler_load_u(
            Measured::exact(c.arg(0)),
            Measured::exact(c.arg(1)),
            Measured::exact(c.arg(2)),
        )
        .map(|p| vec![p]),
        "euler_stress" => {
            euler::euler_stress_u(Measured::exact(c.arg(0)), Measured::exact(c.arg(1)))
                .map(|p| vec![p])
        }
        "euler_slenderness" => {
            euler::euler_slenderness_u(Measured::exact(c.arg(0)), Measured::exact(c.arg(1)))
                .map(|p| vec![p])
        }
        "stepped_column_factor" => euler::stepped_column_factor_u(
            Measured::exact(c.arg(0)),
            Measured::exact(c.arg(1)),
            Measured::exact(c.arg(2)),
            Measured::exact(c.arg(3)),
            Measured::exact(c.arg(4)),
            Measured::exact(c.arg(5)),
            Measured::exact(c.arg(6)),
        )
        .map(|p| vec![p]),
        "euler_load_foundation" => euler::euler_load_foundation_u(
            Measured::exact(c.arg(0)),
            Measured::exact(c.arg(1)),
            Measured::exact(c.arg(2)),
            Measured::exact(c.arg(3)),
        )
        .map(|p| vec![p.load.unwrap(), p.mode.unwrap()]),
        _ => panic!("unexpected Euler case"),
    };
    match result {
        Ok(values) => Ok(values
            .into_iter()
            .map(|p| {
                assert_eq!(p.std_dev, T::ZERO);
                p.value
            })
            .collect()),
        Err(UncertainError::Plain(error)) => Err(error),
        Err(other) => panic!("unexpected uncertain error {other}"),
    }
}
#[test]
fn exact_uncertain_replays_every_euler_fixture_in_both_precisions() {
    for (name, method) in common::PLAN.iter().filter(|(name, _)| {
        [
            "euler_load",
            "euler_stress",
            "euler_slenderness",
            "stepped_column_factor",
            "euler_load_foundation",
        ]
        .contains(name)
    }) {
        common::replay::<f32, _>(name, method, exact_replay);
        common::replay::<f64, _>(name, method, exact_replay);
    }
}
