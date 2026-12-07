//! Independent verification of fresh rounded oracle inputs and contract regressions.
mod common;
use ricemath_stability::{self as r, Error, Float};
macro_rules! dispatch {
    ($(($name:literal, $path:path, $shape:ident, [$($arg:ident),+]));+;) => {
        fn arguments(name: &str) -> Vec<&'static str> {
            match name { $($name => vec![$(stringify!($arg)),+],)+ _ => unreachable!() }
        }
        fn call<T: Float>(name: &str, args: &[T]) -> Result<Vec<T>, Error> {
            match name {
                $($name => {
                    let mut values = args.iter().copied();
                    $(let $arg = values.next().unwrap();)+
                    dispatch!(@$shape $path($($arg),+))
                },)+
                _ => panic!("unknown function {name}"),
            }
        }
    };
    (@one $v:expr) => { $v.map(|v| vec![v]) };
    (@pair $v:expr) => { $v.map(|v| v.to_vec()) };
}
dispatch! {
    ("plate_k_compression", r::plate::plate_k_compression, pair, [alpha]);
    ("plate_k_biaxial", r::plate::plate_k_biaxial, pair, [alpha, phi]);
    ("plate_critical_stress", r::plate::plate_critical_stress, one, [k, e, nu, t, b]);
    ("plate_k_compression_clamped", r::plate::plate_k_compression_clamped, pair, [alpha]);
    ("plate_k_compression_free_edge", r::plate::plate_k_compression_free_edge, one, [alpha, nu]);
    ("euler_load", r::euler::euler_load, one, [e, i, l_eff]);
    ("stepped_column_factor", r::euler::stepped_column_factor, one, [e, i1, l1, n1, i2, l2, n2]);
    ("euler_load_foundation", r::euler::euler_load_foundation, pair, [e, i, l, k_f]);
    ("euler_stress", r::euler::euler_stress, one, [e, slenderness]);
    ("euler_slenderness", r::euler::euler_slenderness, one, [e, stress]);
    ("secant_max_stress", r::secant::secant_max_stress, one, [sigma, e, slenderness, ecc]);
    ("secant_yield_stress", r::secant::secant_yield_stress, one, [yield_stress, e, slenderness, ecc]);
    ("secant_max_stress_unequal", r::secant::secant_max_stress_unequal, one, [sigma, e, slenderness, ecc_a, ecc_b]);
    ("secant_yield_stress_unequal", r::secant::secant_yield_stress_unequal, one, [yield_stress, e, slenderness, ecc_a, ecc_b]);
    ("torsional_load", r::torsional::torsional_load, one, [e, g, j, cw, l_z, r0]);
    ("flexural_torsional_symmetric", r::torsional::flexural_torsional_symmetric, one, [py, pz, h]);
    ("flexural_torsional_load", r::torsional::flexural_torsional_load, one, [px, py, pz, x0, y0, r0]);
    ("amplification_uniform_load", r::beamcolumn::amplification_uniform_load, one, [p]);
    ("amplification_point_load", r::beamcolumn::amplification_point_load, one, [p]);
    ("amplification_end_moments", r::beamcolumn::amplification_end_moments, one, [p, beta]);
    ("amplification_fixed_uniform_end", r::beamcolumn::amplification_fixed_uniform_end, one, [p]);
    ("amplification_fixed_uniform_mid", r::beamcolumn::amplification_fixed_uniform_mid, one, [p]);
    ("amplification_fixed_point_load", r::beamcolumn::amplification_fixed_point_load, one, [p]);
    ("deflection_amplification_uniform_load", r::beamcolumn::deflection_amplification_uniform_load, one, [p]);
    ("deflection_amplification_point_load", r::beamcolumn::deflection_amplification_point_load, one, [p]);
    ("deflection_amplification_fixed_uniform_load", r::beamcolumn::deflection_amplification_fixed_uniform_load, one, [p]);
    ("deflection_amplification_fixed_point_load", r::beamcolumn::deflection_amplification_fixed_point_load, one, [p]);
    ("k_braced", r::alignment::k_braced, one, [ga, gb]);
    ("k_sway", r::alignment::k_sway, one, [ga, gb]);
    ("g_for_k_braced", r::alignment::g_for_k_braced, one, [k, gb]);
    ("g_for_k_sway", r::alignment::g_for_k_sway, one, [k, gb]);
    ("stability_functions", r::alignment::stability_functions, pair, [p]);
    ("ltb_moment", r::ltb::ltb_moment, one, [e, g, iy, j, cw, l, k, kw]);
    ("ltb_length", r::ltb::ltb_length, one, [e, g, iy, j, cw, m]);
    ("ltb_moment_monosymmetric", r::ltb::ltb_moment_monosymmetric, one, [e, g, iy, j, cw, beta_x, l]);
    ("johnson_transition", r::johnson::johnson_transition, one, [yield_stress, e]);
    ("johnson_stress", r::johnson::johnson_stress, one, [yield_stress, e, slenderness]);
    ("rankine_stress", r::johnson::rankine_stress, one, [yield_stress, e, slenderness]);
    ("tangent_modulus", r::johnson::tangent_modulus, one, [e, sigma_02, n, sigma]);
    ("tangent_modulus_stress", r::johnson::tangent_modulus_stress, one, [e, sigma_02, n, slenderness]);
}
fn replay_original<T: Float>() {
    for (name, method) in common::PLAN {
        common::replay::<T, _>(name, method, |c| {
            call(
                &c.function,
                &(0..c.arg_count()).map(|i| c.arg(i)).collect::<Vec<_>>(),
            )
        });
    }
}
#[test]
fn original_fixture_replay() {
    replay_original::<f64>();
    replay_original::<f32>();
}
fn fresh_rows(precision: &str) -> impl Iterator<Item = Vec<&'static str>> + '_ {
    include_str!("sverif/generated/fresh_points.tsv")
        .lines()
        .filter(|l| !l.starts_with('#'))
        .skip(1)
        .map(|line| line.split('\t').collect::<Vec<_>>())
        .filter(move |f| f[1] == precision)
}
fn inputs<T: Float>(row: &[&str]) -> Vec<T> {
    row[3]
        .split(',')
        .map(|v| T::from_f64(v.parse().unwrap()))
        .collect()
}
fn fresh<T: Float>(precision: &str) {
    let mut count = 0;
    for f in fresh_rows(precision) {
        let line = f.join("\t");
        let args = inputs::<T>(&f);
        let values = call(f[0], &args).unwrap();
        let index: usize = f[2].parse().unwrap();
        let y = values[index].to_f64();
        let o: f64 = f[4].parse().unwrap();
        let k: f64 = f[6].parse().unwrap();
        if index > 0 && f[0] != "stability_functions" {
            assert_eq!(y, o, "integer mode: {line}");
        }
        let fixture = if precision == "f64" {
            include_str!("fixtures/cases.tsv")
        } else {
            include_str!("fixtures/cases_f32.tsv")
        };
        for row in fixture.lines().filter(|l| !l.starts_with('#')).skip(1) {
            let columns: Vec<_> = row.split('\t').collect();
            let rounded: Vec<_> = columns[3]
                .split(',')
                .map(|v| T::from_f64(v.parse().unwrap()))
                .collect();
            assert!(
                columns[0] != f[0] || rounded != args,
                "existing fixture tuple: {line}"
            );
        }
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
    assert!(count >= 160);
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
fn f1_inverse_alignment_argument_order() {
    for (function, args, name) in [
        ("g_for_k_braced", [0.0, 0.0], "k"),
        ("g_for_k_sway", [0.0, 0.0], "k"),
        ("g_for_k_braced", [0.75, 0.0], "gb"),
        ("g_for_k_sway", [2.0, 0.0], "gb"),
    ] {
        for result in [
            call::<f64>(function, &args).map(|_| ()),
            call::<f32>(function, &args.map(<f32 as Float>::from_f64)).map(|_| ()),
        ] {
            assert!(
                matches!(result, Err(Error::InvalidInput { name: actual, .. })
                if actual == name),
                "{function}: {result:?}"
            );
        }
    }
    let ga = r::alignment::g_for_k_braced(0.75_f64, 5.0).unwrap();
    let k = r::alignment::k_braced(ga, 5.0).unwrap();
    assert!((k - 0.75).abs() < 1e-9);
}
#[test]
fn f2_johnson_transition_intermediate_overflow() {
    let value = r::johnson_transition(f32::MAX, f32::MAX).unwrap();
    let expected = core::f64::consts::PI * 2.0_f64.sqrt();
    assert!((f64::from(value) - expected).abs() <= 16.0 * f64::from(f32::EPSILON) * expected);
}
const SOURCES: [(&str, &str); 9] = [
    ("alignment", include_str!("../src/alignment.rs")),
    ("beamcolumn", include_str!("../src/beamcolumn.rs")),
    ("euler", include_str!("../src/euler.rs")),
    ("johnson", include_str!("../src/johnson.rs")),
    ("ltb", include_str!("../src/ltb.rs")),
    ("plate", include_str!("../src/plate.rs")),
    ("secant", include_str!("../src/secant.rs")),
    ("torsional", include_str!("../src/torsional.rs")),
    ("lib", include_str!("../src/lib.rs")),
];
/// Each public function with the text of its rustdoc block.
fn documented_functions() -> Vec<(String, String)> {
    let mut found = Vec::new();
    for (module, text) in SOURCES {
        let lines: Vec<&str> = text.lines().collect();
        for (n, line) in lines.iter().enumerate() {
            let Some(rest) = line.strip_prefix("pub fn ") else {
                continue;
            };
            let name = rest.split(['<', '(']).next().unwrap();
            let mut start = n;
            while start > 0 && lines[start - 1].starts_with("///") {
                start -= 1;
            }
            found.push((format!("{module}::{name}"), lines[start..n].join("\n")));
        }
    }
    found
}
#[test]
fn f3_every_public_function_documents_arithmetic_policy() {
    let functions = documented_functions();
    assert!(functions.len() >= 40, "found {}", functions.len());
    for (name, doc) in functions {
        assert!(
            doc.contains("# Arithmetic"),
            "{name}: no Arithmetic section"
        );
        let lower = doc.to_lowercase();
        assert!(
            lower.contains("caller-type arithmetic") || lower.contains("f64 evaluation"),
            "{name}: no caller-type or f64 evaluation statement"
        );
        assert!(
            lower.contains("rounded"),
            "{name}: no final rounding statement"
        );
    }
}
#[test]
fn f3_every_public_function_has_an_f32_doc_example() {
    for (name, doc) in documented_functions() {
        let short = name.rsplit("::").next().unwrap();
        assert!(
            doc.lines()
                .any(|l| l.contains(&format!("{short}(")) && l.contains("_f32")),
            "{name}: no f32 rustdoc example"
        );
    }
}

// Domains below come from the API contracts, independently of the validation helpers.
fn in_domain(function: &str, name: &str, value: f64) -> bool {
    match name {
        "n" => value > 1.0,
        "k" if function == "g_for_k_braced" => value > 0.5 && value < 1.0,
        "k" if function == "g_for_k_sway" => value > 1.0,
        "p" if function.contains("fixed") || function == "stability_functions" => {
            (0.0..4.0).contains(&value)
        }
        "p" => (0.0..1.0).contains(&value),
        "beta" => (-1.0..=1.0).contains(&value),
        "nu" if function == "plate_k_compression_free_edge" => (0.0..=0.5).contains(&value),
        "nu" => value > -1.0 && value <= 0.5,
        "phi" => value <= 2.0,
        "h" => value > 0.0 && value <= 1.0,
        "x0" | "y0" | "beta_x" | "ecc_a" => true,
        "cw" | "k_f" | "sigma" | "ecc_b" => value >= 0.0,
        "ecc" if function == "secant_max_stress" => value >= 0.0,
        "slenderness" if function == "johnson_stress" || function == "rankine_stress" => {
            value >= 0.0
        }
        _ => value > 0.0,
    }
}

// Given every API and type, nonfinite values fail at the substituted argument.
// Finite extremes must either produce finite values or an explicit core error.
fn special_values<T: Float>(precision: &str, tiny: f64, normal: f64, max: f64) {
    let mut seen = std::collections::BTreeSet::new();
    for f in fresh_rows(precision) {
        if !seen.insert(f[0]) {
            continue;
        }
        let base = inputs::<T>(&f);
        for (index, name) in arguments(f[0]).iter().enumerate() {
            for v in [
                f64::NAN,
                f64::INFINITY,
                f64::NEG_INFINITY,
                0.0,
                -0.0,
                tiny,
                -tiny,
                normal,
                max,
            ] {
                let mut args = base.clone();
                args[index] = T::from_f64(v);
                let result = call(f[0], &args);
                if !v.is_finite() {
                    assert_eq!(
                        result,
                        Err(Error::InvalidInput {
                            name,
                            reason: match (f[0], *name) {
                                ("g_for_k_braced", "k") => "must be finite and in (1/2, 1)",
                                ("g_for_k_sway", "k") => "must be finite and greater than 1",
                                ("stability_functions", "p") => "must be finite and in [0, 4)",
                                _ => "must be finite",
                            },
                        }),
                        "{} argument {index}: {v}",
                        f[0]
                    );
                } else if !in_domain(f[0], name, v) {
                    assert!(
                        matches!(result, Err(Error::InvalidInput { name: actual, .. })
                        if actual == *name),
                        "{} argument {index}: {v}: {result:?}",
                        f[0]
                    );
                } else if let Ok(values) = result {
                    assert!(values.iter().all(|x| x.is_finite()), "{}: {v}", f[0]);
                }
            }
        }
    }
    assert_eq!(seen.len(), 40);
}
#[test]
fn special_value_matrix_f64() {
    special_values::<f64>("f64", f64::from_bits(1), f64::MIN_POSITIVE, f64::MAX);
}
#[test]
fn special_value_matrix_f32() {
    special_values::<f32>(
        "f32",
        f64::from(f32::from_bits(1)),
        f64::from(f32::MIN_POSITIVE),
        f64::from(f32::MAX),
    );
}
fn error_payloads<T: Float>(maximum: T) {
    assert_eq!(
        r::euler_load(T::from_f64(-1.0), T::ONE, T::ONE),
        Err(Error::InvalidInput {
            name: "e",
            reason: "must be finite and greater than 0",
        })
    );
    assert_eq!(
        r::euler_load(maximum, maximum, T::ONE),
        Err(Error::NotFinite)
    );
    assert_eq!(
        r::plate::plate_k_compression_clamped(T::from_f64(1e20)),
        Err(Error::NotConverged { steps: 0 })
    );
}
#[test]
fn reachable_error_payloads() {
    error_payloads(f64::MAX);
    error_payloads(f32::MAX);
}

#[test]
fn infeasible_inverse_payloads() {
    for (name, args) in [
        ("g_for_k_braced", [0.7001, 0.001]),
        ("g_for_k_sway", [13.1, 2.31]),
    ] {
        let expected = Error::InvalidInput {
            name: "k",
            reason: "no positive end restraint gives this K",
        };
        assert_eq!(call::<f64>(name, &args), Err(expected));
        assert_eq!(
            call::<f32>(name, &args.map(<f32 as Float>::from_f64)),
            Err(expected)
        );
    }
}

#[test]
fn overflowed_alignment_root_payloads() {
    // The pole-free equation has infinite opposite endpoints in f64, then NaN
    // at the second midpoint. Rounded f32 pi instead gives NaN at the endpoint.
    assert_eq!(
        r::k_braced(f64::MAX, f64::MAX),
        Err(Error::NotConverged { steps: 1 })
    );
    assert_eq!(
        r::k_braced(f32::MAX, f32::MAX),
        Err(Error::NotConverged { steps: 0 })
    );
}

// D2.19, D3.11 to D3.21, D4.x: independent probes that use only identities of the mathematics.
fn rel_close(a: f64, b: f64, tol: f64) -> bool {
    (a - b).abs() <= tol * a.abs().max(b.abs())
}
#[test]
fn probe_endpoint_and_series_join_continuity() {
    for name in [
        "amplification_uniform_load",
        "amplification_point_load",
        "amplification_fixed_uniform_end",
        "amplification_fixed_uniform_mid",
        "amplification_fixed_point_load",
        "deflection_amplification_uniform_load",
        "deflection_amplification_point_load",
        "deflection_amplification_fixed_uniform_load",
        "deflection_amplification_fixed_point_load",
    ] {
        let top = if name.contains("fixed") { 3.5 } else { 0.95 };
        let at_zero = call::<f64>(name, &[0.0]).unwrap()[0];
        assert!(
            rel_close(at_zero, 1.0, 1e-15),
            "{name}: p=0 gives {at_zero}"
        );
        let mut p = 1e-7;
        while p < top {
            let a = call::<f64>(name, &[p]).unwrap()[0];
            let b = call::<f64>(name, &[p * (1.0 + 1e-9)]).unwrap()[0];
            assert!(a.is_finite() && b.is_finite(), "{name}: p={p}");
            assert!(rel_close(a, b, 1e-5), "{name}: jump near p={p}: {a} vs {b}");
            p *= 1.07;
        }
    }
}
#[test]
fn probe_dimensional_scaling() {
    let s = 3.0;
    let base = call::<f64>("euler_load", &[2.0, 5.0, 7.0]).unwrap()[0];
    let e2 = call::<f64>("euler_load", &[2.0 * s, 5.0, 7.0]).unwrap()[0];
    let l2 = call::<f64>("euler_load", &[2.0, 5.0, 7.0 * s]).unwrap()[0];
    assert!(rel_close(e2, base * s, 1e-14));
    assert!(rel_close(l2, base / (s * s), 1e-14));
    let j = call::<f64>("johnson_stress", &[250.0, 200.0, 60.0]).unwrap()[0];
    let js = call::<f64>("johnson_stress", &[250.0 * s, 200.0 * s, 60.0]).unwrap()[0];
    assert!(rel_close(js, j * s, 1e-14));
    let plate = call::<f64>("plate_critical_stress", &[4.0, 200.0, 0.3, 2.0, 50.0]).unwrap()[0];
    let thick = call::<f64>("plate_critical_stress", &[4.0, 200.0, 0.3, 2.0 * s, 50.0]).unwrap()[0];
    assert!(rel_close(thick, plate * s * s, 1e-14));
    let stiff = call::<f64>("plate_critical_stress", &[4.0, 200.0 * s, 0.3, 2.0, 50.0]).unwrap()[0];
    assert!(rel_close(stiff, plate * s, 1e-14));
}
#[test]
fn probe_inverse_round_trip_and_not_converged_payload() {
    for gb in [5.0, 10.0, 50.0] {
        let ga = call::<f64>("g_for_k_braced", &[0.8, gb]).unwrap()[0];
        let k = call::<f64>("k_braced", &[ga, gb]).unwrap()[0];
        assert!((k - 0.8).abs() < 1e-8, "braced gb={gb}: {k}");
        let target = call::<f64>("k_sway", &[2.0, gb]).unwrap()[0];
        let ga = call::<f64>("g_for_k_sway", &[target, gb]).unwrap()[0];
        let k = call::<f64>("k_sway", &[ga, gb]).unwrap()[0];
        assert!((k - target).abs() < 1e-8, "sway gb={gb}: {k}");
    }
    for alpha in [1e20, 1e30] {
        assert_eq!(
            call::<f64>("plate_k_compression_clamped", &[alpha]),
            Err(Error::NotConverged { steps: 0 })
        );
    }
}
