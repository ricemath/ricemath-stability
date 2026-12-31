//! Independent verification of fresh rounded oracle inputs and contract regressions.
mod common;
#[path = "sverif/audit.rs"]
mod audit;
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

fn one(name: &str, args: &[f64]) -> f64 {
    call::<f64>(name, args).unwrap()[0]
}
fn rejects(name: &str, args: &[f64], input: &str) -> bool {
    matches!(call::<f64>(name, args), Err(Error::InvalidInput { name: n, .. }) if n == input)
}
fn up(x: f64) -> f64 {
    f64::from_bits(x.to_bits() + 1)
}
fn down(x: f64) -> f64 {
    f64::from_bits(x.to_bits() - 1)
}
/// Independent f64 bisection of `f` on a sign-change bracket.
fn root(f: impl Fn(f64) -> f64, mut lo: f64, mut hi: f64) -> f64 {
    let positive = f(lo) > 0.0;
    for _ in 0..200 {
        let mid = f64::midpoint(lo, hi);
        if (f(mid) > 0.0) == positive {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    f64::midpoint(lo, hi)
}
/// Clamped-edge symmetric equation z sin z + R tanh R cos z, R = sqrt(z^2 + 2 q^2).
fn clamped_equation(z: f64, q: f64) -> (f64, f64) {
    let r = (z * z + 2.0 * q * q).sqrt();
    let (a, b) = (z * z.sin(), r * r.tanh() * z.cos());
    (a + b, a.abs() + b.abs())
}

// D2.19: residuals of the returned roots, evaluated with independent closed forms.
#[test]
fn probe_root_residuals() {
    for (sy, ecc, lam) in [(250.0, 0.3, 80.0), (345.0, 1.2, 40.0), (410.0, 0.05, 150.0)] {
        let sigma = one("secant_yield_stress", &[sy, 2.0e5, lam, ecc]);
        let peak = one("secant_max_stress", &[sigma, 2.0e5, lam, ecc]);
        assert!(
            rel_close(peak, sy, 1e-10),
            "secant inverse residual: {peak} vs {sy}"
        );
        assert!(sigma < core::f64::consts::PI.powi(2) * 2.0e5 / (lam * lam));
    }
    for (px, py, pz, x0, y0, r0) in [
        (1000.0, 1500.0, 2000.0, 0.3, 0.2, 1.1),
        (500.0, 800.0, 1300.0, 0.6, -0.1, 0.62),
    ] {
        let p: f64 = one("flexural_torsional_load", &[px, py, pz, x0, y0, r0]);
        let cubic = |p: f64| {
            r0 * r0 * (p - px) * (p - py) * (p - pz)
                - p * p * x0 * x0 * (p - py)
                - p * p * y0 * y0 * (p - px)
        };
        let lowest = root(cubic, 0.0, px.min(py).min(pz));
        assert!(
            rel_close(p, lowest, 1e-10),
            "flexural-torsional: {p} vs lowest root {lowest}"
        );
    }
}

// D3.11: inverse alignment and stability function range ends and adjacent values.
#[test]
fn probe_alignment_inverse_range_ends() {
    for (name, k) in [
        ("g_for_k_braced", 0.5),
        ("g_for_k_braced", 1.0),
        ("g_for_k_sway", 1.0),
    ] {
        assert!(rejects(name, &[k, 2.0], "k"), "{name} k={k}");
        assert!(rejects(
            name,
            &[if name.contains("sway") { 2.0 } else { 0.8 }, 0.0],
            "gb"
        ));
    }
    for (name, k) in [
        ("g_for_k_braced", up(0.5)),
        ("g_for_k_braced", down(1.0)),
        ("g_for_k_sway", up(1.0)),
    ] {
        for gb in [1e-3, 2.0, 1e3] {
            match call::<f64>(name, &[k, gb]) {
                Ok(v) => assert!(
                    v[0].is_finite() && v[0] >= 0.0,
                    "{name} k={k} gb={gb}: {v:?}"
                ),
                Err(e) => assert!(
                    matches!(
                        e,
                        Error::InvalidInput {
                            name: "k",
                            reason: "no positive end restraint gives this K"
                        }
                    ),
                    "{name} k={k} gb={gb}: {e:?}"
                ),
            }
        }
    }
    assert!(rejects("stability_functions", &[4.0], "p"));
    assert!(rejects("stability_functions", &[-1e-300], "p"));
    let zero = call::<f64>("stability_functions", &[0.0]).unwrap();
    assert!(
        rel_close(zero[0], 4.0, 1e-15) && rel_close(zero[1], 2.0, 1e-15),
        "{zero:?}"
    );
    let top = call::<f64>("stability_functions", &[down(4.0)]).unwrap();
    assert!(top.iter().all(|v| v.is_finite()));
    let mut p = 1e-6;
    while p < 3.99 {
        let a = call::<f64>("stability_functions", &[p]).unwrap();
        let b = call::<f64>("stability_functions", &[p * (1.0 + 1e-10)]).unwrap();
        assert!(
            rel_close(a[0], b[0], 1e-6) && rel_close(a[1], b[1], 1e-6),
            "p={p}"
        );
        p *= 1.01;
    }
}

// D3.12, D4.7: foundation zero stiffness, ordering and long-column limit.
#[test]
fn probe_foundation() {
    let (e, i, l) = (2.0e5, 3.0e6, 5000.0);
    let zero = call::<f64>("euler_load_foundation", &[e, i, l, 0.0]).unwrap();
    assert!(rel_close(zero[0], one("euler_load", &[e, i, l]), 1e-14));
    assert_eq!(zero[1], 1.0);
    assert!(rejects("euler_load_foundation", &[e, i, l, -1e-9], "k_f"));
    let mut last = zero[0];
    for kf in [1e-6, 1e-3, 1e-1, 1.0, 10.0] {
        let v = call::<f64>("euler_load_foundation", &[e, i, l, kf]).unwrap();
        let m = v[1];
        let mf = |m: f64| {
            core::f64::consts::PI.powi(2) * e * i * m * m / (l * l)
                + kf * l * l / (m * m * core::f64::consts::PI.powi(2))
        };
        let best = (1..=200)
            .map(|m| mf(f64::from(m)))
            .fold(f64::INFINITY, f64::min);
        assert!(
            rel_close(v[0], best, 1e-13) && rel_close(v[0], mf(m), 1e-13),
            "kf={kf}: {v:?}"
        );
        assert!(v[0] > last && v[0] >= 2.0 * (e * i * kf).sqrt() * (1.0 - 1e-14));
        last = v[0];
    }
    let limit = 2.0 * (e * i * 1.0f64).sqrt();
    let long = one("euler_load_foundation", &[e, i, 2.0e5, 1.0]);
    assert!(
        long >= limit * (1.0 - 1e-14) && long < limit * 1.01,
        "{long} vs {limit}"
    );
}

// D3.13, D3.17, D3.18: range ends and special cases of the later APIs.
#[test]
fn probe_later_range_ends() {
    let stepped = [1.7, 2.3, 0.71, 1.0, 2.3, 1.31, 1.0];
    for (index, name) in arguments("stepped_column_factor").iter().enumerate() {
        let mut args = stepped;
        args[index] = 0.0;
        assert!(
            rejects("stepped_column_factor", &args, name),
            "stepped {name}"
        );
        args[index] = f64::from_bits(1);
        assert!(call::<f64>("stepped_column_factor", &args).map_or(true, |v| v[0].is_finite()));
    }
    let et = one("tangent_modulus", &[2e5, 347.1, 4.7, 0.0]);
    assert!(
        rel_close(et, 2e5, 1e-15),
        "tangent modulus at zero stress: {et}"
    );
    assert!(rejects("tangent_modulus", &[2e5, 347.1, 1.0, 100.0], "n"));
    assert!(call::<f64>("tangent_modulus", &[2e5, 347.1, up(1.0), 100.0]).is_ok());
    let section = [2e5, 7.7e4, 1.3e7, 2.9e5, 3.3e11];
    let mono = one(
        "ltb_moment_monosymmetric",
        &[
            section[0], section[1], section[2], section[3], section[4], 0.0, 4301.0,
        ],
    );
    let plain = one(
        "ltb_moment",
        &[
            section[0], section[1], section[2], section[3], section[4], 4301.0, 1.0, 1.0,
        ],
    );
    assert!(rel_close(mono, plain, 1e-12), "beta_x=0: {mono} vs {plain}");
    let cw0 = one(
        "ltb_moment_monosymmetric",
        &[2e5, 7.7e4, 1.3e7, 2.9e5, 0.0, 31.7, 4301.0],
    );
    assert!(cw0.is_finite() && cw0 > 0.0);
}

// D3.14: equal ends delegate to the equal-end secant functions; inverse capped by Euler.
#[test]
fn probe_secant_unequal_ends() {
    for ecc in [0.0, 0.31, 1.7] {
        let a = one("secant_max_stress_unequal", &[31.7, 2e5, 71.3, ecc, ecc]);
        let b = one("secant_max_stress", &[31.7, 2e5, 71.3, ecc]);
        assert!(rel_close(a, b, 1e-14), "forward ecc={ecc}: {a} vs {b}");
        if ecc == 0.0 {
            // The equal-end inverse requires ecc > 0, so zero has no counterpart.
            continue;
        }
        let a = one("secant_yield_stress_unequal", &[347.1, 2e5, 71.3, ecc, ecc]);
        let b = one("secant_yield_stress", &[347.1, 2e5, 71.3, ecc]);
        assert!(rel_close(a, b, 1e-12), "inverse ecc={ecc}: {a} vs {b}");
    }
    assert!(rejects(
        "secant_max_stress_unequal",
        &[31.7, 2e5, 71.3, 0.0, -1e-9],
        "ecc_b"
    ));
    let euler = core::f64::consts::PI.powi(2) * 2e5 / (71.3f64 * 71.3);
    let capped = one("secant_yield_stress_unequal", &[1e9, 2e5, 71.3, 0.0, 0.713]);
    assert!(capped <= euler * (1.0 + 1e-14), "{capped} vs Euler {euler}");
}

// D3.15, D3.16, D4.16: exact one at zero, explicit series-join neighbours, pole order one.
#[test]
fn probe_beamcolumn_joins_and_poles() {
    for name in [
        "amplification_fixed_uniform_end",
        "amplification_fixed_uniform_mid",
        "amplification_fixed_point_load",
        "deflection_amplification_uniform_load",
        "deflection_amplification_point_load",
        "deflection_amplification_fixed_uniform_load",
        "deflection_amplification_fixed_point_load",
    ] {
        let fixed = name.contains("fixed");
        let end = if fixed { 4.0 } else { 1.0 };
        assert_eq!(one(name, &[0.0]), 1.0, "{name}");
        assert!(
            rejects(name, &[end], "p") && rejects(name, &[-1e-300], "p"),
            "{name}"
        );
        assert!(one(name, &[down(end)]).is_finite(), "{name}");
        let pi2 = core::f64::consts::PI.powi(2);
        for join in [4.0 / pi2, 16.0 / pi2] {
            if join < end {
                let (a, b) = (
                    one(name, &[join * (1.0 - 1e-12)]),
                    one(name, &[join * (1.0 + 1e-12)]),
                );
                assert!(rel_close(a, b, 1e-10), "{name} join {join}: {a} vs {b}");
            }
        }
        let near = |d: f64| one(name, &[end * (1.0 - d)]) * d;
        let (c1, c2) = (near(1e-5), near(1e-7));
        assert!(
            c1 > 0.0 && rel_close(c1, c2, 1e-3),
            "{name} pole: {c1} vs {c2}"
        );
    }
}

// D3.19, D4.14: clamped plate residual and lowest mode by independent enumeration.
#[test]
fn probe_clamped_plate_lowest_mode() {
    let pi = core::f64::consts::PI;
    for alpha in [0.2, 0.713, 1.317, 2.631, 5.713, 20.0] {
        let v = call::<f64>("plate_k_compression_clamped", &[alpha]).unwrap();
        let (k, m) = (v[0], v[1]);
        let q = m * pi / (2.0 * alpha);
        let z = (k.sqrt() * pi * q / 2.0 - q * q).sqrt();
        assert!(pi / 2.0 < z && z < pi, "alpha={alpha}: z={z}");
        let (residual, scale) = clamped_equation(z, q);
        assert!(
            residual.abs() <= 1e-9 * scale,
            "alpha={alpha}: residual {residual}"
        );
        let best = (1..=60)
            .map(|n| {
                let q = f64::from(n) * pi / (2.0 * alpha);
                let z = root(|z| clamped_equation(z, q).0, pi / 2.0, pi);
                ((2.0 * (z * z + q * q) / (pi * q)).powi(2), f64::from(n))
            })
            .fold((f64::INFINITY, 0.0), |a, b| if b.0 < a.0 { b } else { a });
        assert!(
            rel_close(k, best.0, 1e-12) && m.to_bits() == best.1.to_bits(),
            "alpha={alpha}: {v:?} vs {best:?}"
        );
    }
    assert!(rejects("plate_k_compression_clamped", &[0.0], "alpha"));
}

// D3.20: free-edge range ends; no root in the search interval names alpha.
#[test]
fn probe_free_edge_range_ends() {
    assert!(call::<f64>("plate_k_compression_free_edge", &[3.713, 0.5]).is_ok());
    assert!(call::<f64>("plate_k_compression_free_edge", &[3.713, 0.0]).is_ok());
    assert!(rejects(
        "plate_k_compression_free_edge",
        &[3.713, up(0.5)],
        "nu"
    ));
    assert!(rejects(
        "plate_k_compression_free_edge",
        &[3.713, -1e-300],
        "nu"
    ));
    assert!(rejects(
        "plate_k_compression_free_edge",
        &[0.173, 0.4999],
        "alpha"
    ));
}

// D3.21, D4.4, D4.12: branch boundaries are continuous; Johnson and plate properties.
#[test]
fn probe_branch_boundaries() {
    let (sy, e) = (275.5, 1.97e5);
    let lt = one("johnson_transition", &[sy, e]);
    assert!(rel_close(
        lt,
        core::f64::consts::PI * (2.0 * e / sy).sqrt(),
        1e-15
    ));
    let (below, above) = (
        one("johnson_stress", &[sy, e, lt * (1.0 - 1e-9)]),
        one("johnson_stress", &[sy, e, lt * (1.0 + 1e-9)]),
    );
    assert!(rel_close(below, sy / 2.0, 1e-8) && rel_close(above, sy / 2.0, 1e-8));
    let h = lt * 1e-6;
    let slope_j =
        (one("johnson_stress", &[sy, e, lt]) - one("johnson_stress", &[sy, e, lt - h])) / h;
    let slope_e = (one("euler_stress", &[e, lt + h]) - one("euler_stress", &[e, lt])) / h;
    assert!(
        rel_close(slope_j, slope_e, 1e-4),
        "slopes {slope_j} vs {slope_e}"
    );
    assert_eq!(one("johnson_stress", &[sy, e, 0.0]), sy);
    assert_eq!(one("rankine_stress", &[sy, e, 0.0]), sy);
    for lam in [1.0, 31.7, lt, 412.9] {
        let r = one("rankine_stress", &[sy, e, lam]);
        assert!(
            r < sy && r < one("euler_stress", &[e, lam]),
            "rankine lam={lam}"
        );
    }
    let u = core::f64::consts::PI / 2.0 * 0.5f64.sqrt();
    let bc = (2.0 * u).cos();
    let (a, b) = (
        one("amplification_end_moments", &[0.5, bc - 1e-12]),
        one("amplification_end_moments", &[0.5, bc + 1e-12]),
    );
    assert!(rel_close(a, b, 1e-9), "beta=cos(2u): {a} vs {b}");
    let (a, b) = (
        one("flexural_torsional_symmetric", &[1000.0, 1500.0, 1.0]),
        one("flexural_torsional_symmetric", &[1000.0, 1500.0, down(1.0)]),
    );
    assert!(rel_close(a, b, 1e-12), "h=1: {a} vs {b}");
    for m in 1..12 {
        let m = f64::from(m);
        let k = call::<f64>("plate_k_compression", &[m]).unwrap()[0];
        assert!(rel_close(k, 4.0, 1e-14), "alpha={m}: {k}");
        let cross = (m * (m + 1.0)).sqrt();
        let (a, b) = (
            one("plate_k_compression", &[cross * (1.0 - 1e-12)]),
            one("plate_k_compression", &[cross * (1.0 + 1e-12)]),
        );
        assert!(rel_close(a, b, 1e-10), "crossing {cross}: {a} vs {b}");
        for alpha in [m * 0.77, m * 1.23] {
            let k = call::<f64>("plate_k_compression", &[alpha]).unwrap();
            assert!(k[0] >= 4.0 * (1.0 - 1e-15));
            let b = call::<f64>("plate_k_biaxial", &[alpha, 0.0]).unwrap();
            assert!(
                rel_close(b[0], k[0], 4.0 * f64::EPSILON) && b[1].to_bits() == k[1].to_bits(),
                "phi=0 alpha={alpha}"
            );
        }
    }
}

// D4.13, D4.18: consistent change of force unit F and length unit L.
#[test]
fn probe_unit_change() {
    let (f, l) = (10.0, 3.0);
    let stress = f / (l * l);
    let k1 = one("plate_critical_stress", &[4.0, 200.0, 0.3, 2.0, 50.0]);
    let k2 = one("plate_critical_stress", &[8.0, 200.0, 0.3, 2.0, 50.0]);
    assert!(rel_close(k2, 2.0 * k1, 1e-15));
    let scaled = one(
        "plate_critical_stress",
        &[4.0, 200.0 * stress, 0.3, 2.0 * l, 50.0 * l],
    );
    assert!(rel_close(scaled, k1 * stress, 1e-14));
    let section = [2e5, 7.7e4, 1.3e7, 2.9e5, 3.3e11, 4300.0, 1.0, 1.0];
    let base = one("ltb_moment", &section);
    let units = [stress, stress, l.powi(4), l.powi(4), l.powi(6), l, 1.0, 1.0];
    let moved: Vec<f64> = section.iter().zip(units).map(|(a, b)| a * b).collect();
    assert!(rel_close(one("ltb_moment", &moved), base * f * l, 1e-13));
    let load = one("euler_load", &[2e5, 3e6, 5000.0]);
    assert!(rel_close(
        one("euler_load", &[2e5 * stress, 3e6 * l.powi(4), 5000.0 * l]),
        load * f,
        1e-14
    ));
    for alpha in [0.713, 2.631] {
        let a = call::<f64>("plate_k_compression_clamped", &[alpha]).unwrap();
        assert!(a[0].is_finite(), "dimensionless k is unit free");
    }
    let tm = one("tangent_modulus", &[2e5, 347.1, 4.7, 300.0]);
    assert!(rel_close(
        one(
            "tangent_modulus",
            &[2e5 * stress, 347.1 * stress, 4.7, 300.0 * stress]
        ),
        tm * stress,
        1e-13
    ));
}
// D5.10, D5.12, D5.13, D7.4: core error kinds, C boundary kinds 4 to 6 and fresh oracle tuples
// replayed through the cgo and Python bindings. Each output must equal the Rust core bit for bit.
// A binding whose tool or C library is absent is SKIPPED with a reason, never counted as a pass.
const BOUND: [&str; 21] = [
    "euler_load",
    "euler_stress",
    "euler_slenderness",
    "secant_max_stress",
    "secant_yield_stress",
    "johnson_transition",
    "johnson_stress",
    "rankine_stress",
    "k_braced",
    "k_sway",
    "torsional_load",
    "flexural_torsional_symmetric",
    "flexural_torsional_load",
    "ltb_moment",
    "ltb_length",
    "plate_k_compression",
    "plate_k_biaxial",
    "plate_critical_stress",
    "amplification_uniform_load",
    "amplification_point_load",
    "amplification_end_moments",
];
/// C boundary codes, the Python class and the C kind name each must give.
const BOUNDARY: [(i32, &str, &str); 4] = [
    (4, "NullPointerError", "null_pointer"),
    (5, "PanicError", "panic"),
    (6, "UnknownError", "unknown_error"),
    (7, "UnknownError", "jump"),
];
struct Row {
    id: String,
    function: &'static str,
    precision: &'static str,
    args: Vec<f64>,
}
fn widen(precision: &str, v: f64) -> f64 {
    if precision == "f32" {
        <f32 as Float>::from_f64(v).to_f64()
    } else {
        v
    }
}
fn binding_rows() -> Vec<Row> {
    let mut rows = Vec::new();
    for precision in ["f64", "f32"] {
        for (n, f) in fresh_rows(precision).enumerate() {
            if BOUND.contains(&f[0]) {
                let args = f[3]
                    .split(',')
                    .map(|v| widen(precision, v.parse().unwrap()));
                let (id, function) = (format!("fresh-{precision}-{n}"), f[0]);
                rows.push(Row {
                    id,
                    function,
                    precision,
                    args: args.collect(),
                });
            }
        }
        let max = widen(precision, f64::MAX);
        for (id, function, args) in [
            ("not-finite", "euler_load", vec![max, max, 1.0]),
            ("not-converged", "k_braced", vec![max, max]),
            ("invalid-first", "euler_load", vec![-1.0, -1.0, 1.0]),
            (
                "invalid-nan",
                "secant_max_stress",
                vec![1.0, 1.0, f64::NAN, 0.1],
            ),
            (
                "invalid-inf",
                "plate_critical_stress",
                vec![4.0, 2.0, 0.3, f64::INFINITY, 1.0],
            ),
        ] {
            let id = format!("{id}-{precision}");
            rows.push(Row {
                id,
                function,
                precision,
                args,
            });
        }
    }
    rows
}
fn render(result: Result<Vec<f64>, Error>) -> String {
    match result {
        Ok(v) => format!(
            "OK\t{}",
            v.iter()
                .map(|x| format!("{x:e}"))
                .collect::<Vec<_>>()
                .join(",")
        ),
        Err(Error::InvalidInput { name, reason }) => format!("ERR\tInvalidInput\t{name}\t{reason}"),
        Err(Error::NotFinite) => "ERR\tNotFinite".to_string(),
        Err(Error::NotConverged { steps }) => format!("ERR\tNotConverged\t{steps}"),
        Err(other) => format!("ERR\tcore kind without a binding mapping: {other:?}"),
    }
}
fn core_result(row: &Row) -> String {
    render(if row.precision == "f64" {
        call::<f64>(row.function, &row.args)
    } else {
        let args: Vec<f32> = row
            .args
            .iter()
            .map(|&a| <f32 as Float>::from_f64(a))
            .collect();
        call::<f32>(row.function, &args).map(|v| v.iter().map(|x| x.to_f64()).collect())
    })
}
/// Normalizes a binding line `SVERIF<tab>id<tab>OK<tab>values` so values compare by bits.
fn binding_output(stdout: &str) -> std::collections::BTreeMap<String, String> {
    let mut found = std::collections::BTreeMap::new();
    for line in stdout.lines().filter_map(|l| l.strip_prefix("SVERIF\t")) {
        let (id, rest) = line.split_once('\t').unwrap();
        let rest = match rest.strip_prefix("OK\t") {
            Some(values) => render(Ok(values.split(',').map(|v| v.parse().unwrap()).collect())),
            None => rest.to_string(),
        };
        assert!(
            found.insert(id.to_string(), rest).is_none(),
            "duplicate {id}"
        );
    }
    found
}
fn workspace() -> std::path::PathBuf {
    std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}
/// The C library both bindings load, or the reason for a SKIPPED binding.
fn c_library(extension: &str) -> Option<std::path::PathBuf> {
    let path = workspace().join(format!(
        "target/release/libricemath_stability_capi.{extension}"
    ));
    if path.is_file() {
        Some(path)
    } else {
        assert!(
            std::env::var("RICEMATH_REPO_TESTS").as_deref() != Ok("1"),
            "required C library is not built: {}",
            path.display()
        );
        println!(
            "SKIPPED: {} is not built (cargo build --release -p ricemath-stability-capi)",
            path.display()
        );
        None
    }
}
fn write_rows(file: &str) -> (std::path::PathBuf, Vec<Row>) {
    let rows = binding_rows();
    let mut lines = Vec::new();
    for row in &rows {
        let args: Vec<_> = row.args.iter().map(|a| format!("{a:e}")).collect();
        let (id, function, precision) = (&row.id, row.function, row.precision);
        lines.push(format!(
            "{id}\t{function}\t{precision}\t{}\n",
            args.join(",")
        ));
    }
    for (code, _, _) in BOUNDARY {
        lines.push(format!("boundary-{code}\tboundary\t-\t{code}\n"));
    }
    let path = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join(file);
    std::fs::write(&path, lines.concat()).unwrap();
    (path, rows)
}
/// Runs a binding; missing tools fail in the gate and may skip in a standalone package.
fn run_binding(label: &str, command: &mut std::process::Command) -> Option<String> {
    let output = match command.output() {
        Ok(output) => output,
        Err(error) => {
            assert!(
                std::env::var("RICEMATH_REPO_TESTS").as_deref() != Ok("1"),
                "MISSING TOOL: {label}: {error}"
            );
            println!("SKIPPED: {label}: cannot start the tool: {error}");
            return None;
        }
    };
    let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        output.status.success(),
        "{label} failed:\n{stdout}\n{stderr}"
    );
    Some(stdout)
}
fn compare_rows(label: &str, rows: &[Row], found: &std::collections::BTreeMap<String, String>) {
    let mut kinds = std::collections::BTreeSet::new();
    for row in rows {
        let expected = core_result(row);
        let actual = found
            .get(&row.id)
            .unwrap_or_else(|| panic!("{label}: no output for {}", row.id));
        assert_eq!(
            actual, &expected,
            "{label}: {} {} {:?}",
            row.id, row.function, row.args
        );
        kinds.insert(expected.split('\t').take(2).collect::<Vec<_>>().join(" "));
    }
    for kind in ["ERR InvalidInput", "ERR NotFinite", "ERR NotConverged"] {
        assert!(kinds.contains(kind), "{label}: no {kind} witness");
    }
    assert!(rows.iter().filter(|r| r.id.starts_with("fresh-")).count() >= 80);
}

const PYTHON_REPLAY: &str = r#"import dataclasses
import sys

sys.path.insert(0, sys.argv[1])
import pyrmathstability as rs
from pyrmathstability import _errors, _native


def render(error):
    kind = type(error).__name__
    if kind == "InvalidInputError":
        return f"ERR\tInvalidInput\t{error.name}\t{error.reason}"
    if kind == "NotFiniteError":
        return "ERR\tNotFinite"
    if kind == "NotConvergedError":
        return f"ERR\tNotConverged\t{getattr(error, 'found', None)}"
    return f"BOUNDARY\t{kind}\t{error.kind}\t{error.kind_name}\t{error.status}"


def run(name, precision, args):
    if name == "boundary":
        _errors.check(int(args), _native.Detail())
        return "OK\tboundary code gave no error"
    if name == "null":
        detail = _native.Detail()
        _errors.check(_native.LIB.rm_stability_euler_load(1.0, 1.0, 1.0, None, None), detail)
        return "OK\tnull pointer gave no error"
    function = getattr(rs, name + ("_f32" if precision == "f32" else ""))
    value = function(*map(float, args.split(",")))
    values = dataclasses.astuple(value) if dataclasses.is_dataclass(value) else (value,)
    return "OK\t" + ",".join(repr(float(v)) for v in values)


with open(sys.argv[2], encoding="utf-8") as rows:
    for line in rows:
        ident, name, precision, args = line.rstrip("\n").split("\t")
        try:
            out = run(name, precision, args)
        except _errors.StabilityError as error:
            out = render(error)
        print(f"SVERIF\t{ident}\t{out}")
"#;
#[test]
fn binding_replay_python() {
    let Some(library) = c_library("so") else {
        return;
    };
    let (path, rows) = write_rows("sverif-python-rows.tsv");
    let mut text = std::fs::read_to_string(&path).unwrap();
    text += "null-pointer\tnull\t-\t0\n";
    std::fs::write(&path, text).unwrap();
    let script = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("sverif_python_replay.py");
    std::fs::write(&script, PYTHON_REPLAY).unwrap();
    let Some(stdout) = run_binding(
        "Python ctypes",
        std::process::Command::new("python3")
            .arg("-I")
            .arg(&script)
            .arg(workspace().join("python"))
            .arg(&path)
            .env("RICEMATH_STABILITY_LIB", &library),
    ) else {
        return;
    };
    let found = binding_output(&stdout);
    compare_rows("Python", &rows, &found);
    for (code, class, name) in BOUNDARY {
        let expected = format!("BOUNDARY\t{class}\t{}\t{name}\t{code}", code.min(7));
        assert_eq!(found[&format!("boundary-{code}")], expected);
    }
    // A real C null-pointer failure: kind 4 at argument position 4 (the out pointer): 4 << 8 | 4.
    assert_eq!(
        found["null-pointer"],
        "BOUNDARY\tNullPointerError\t4\tnull_pointer\t1028"
    );
}

const GO_REPLAY_HEAD: &str = r#"package stabilitycgo

import (
	"bufio"
	"errors"
	"fmt"
	"os"
	"strconv"
	"strings"
	"testing"

	stability "ricemath.com/stability"
)

func sverifOut[T real](v []T, err error) ([]float64, error) {
	out := make([]float64, len(v))
	for i, x := range v {
		out[i] = float64(x)
	}
	return out, err
}

func sverifRender(v []float64, err error) string {
	var bad *stability.InvalidInputError
	var notFinite *stability.NotFiniteError
	var notConverged *stability.NotConvergedError
	switch {
	case err == nil:
		parts := make([]string, len(v))
		for i, x := range v {
			parts[i] = strconv.FormatFloat(x, 'g', -1, 64)
		}
		return "OK\t" + strings.Join(parts, ",")
	case errors.As(err, &bad):
		return "ERR\tInvalidInput\t" + bad.Name + "\t" + bad.Reason
	case errors.As(err, &notFinite):
		return "ERR\tNotFinite"
	case errors.As(err, &notConverged):
		return fmt.Sprintf("ERR\tNotConverged\t%d", notConverged.Steps)
	}
	return "BOUNDARY\t" + err.Error()
}

func TestSverifReplay(t *testing.T) {
	file, err := os.Open(os.Getenv("SVERIF_ROWS"))
	if err != nil {
		t.Fatal(err)
	}
	defer file.Close()
	scan := bufio.NewScanner(file)
	for scan.Scan() {
		f := strings.Split(scan.Text(), "\t")
		if f[1] == "boundary" {
			code, _ := strconv.Atoi(f[3])
			fmt.Printf("SVERIF\t%s\t%s\n", f[0], sverifRender(nil, fail(status(code), &detail{}, "")))
			continue
		}
		var a []float64
		for _, s := range strings.Split(f[3], ",") {
			x, err := strconv.ParseFloat(s, 64)
			if err != nil {
				t.Fatal(err)
			}
			a = append(a, x)
		}
		fn, ok := sverifFns[f[1]]
		if !ok {
			t.Fatalf("no cgo export for %s", f[1])
		}
		fmt.Printf("SVERIF\t%s\t%s\n", f[0], sverifRender(fn(a, f[2] == "f32")))
	}
}

var sverifFns = map[string]func(a []float64, f32 bool) ([]float64, error){
"#;
fn go_entry(name: &str) -> String {
    let camel: String = name
        .split('_')
        .map(|w| w[..1].to_uppercase() + &w[1..])
        .collect();
    let n = arguments(name).len();
    let args = |cast: &str| {
        (0..n)
            .map(|i| format!("{cast}(a[{i}])"))
            .collect::<Vec<_>>()
            .join(", ")
    };
    let pair = matches!(name, "plate_k_compression" | "plate_k_biaxial");
    let wrap = |t: &str| {
        if pair {
            "v[:]".to_string()
        } else {
            format!("[]{t}{{v}}")
        }
    };
    format!(
        "\t{name:?}: func(a []float64, f32 bool) ([]float64, error) {{\n\t\tif f32 {{\n\t\t\tv, err := {camel}F32({})\n\t\t\treturn sverifOut({}, err)\n\t\t}}\n\t\tv, err := {camel}({})\n\t\treturn sverifOut({}, err)\n\t}},\n",
        args("float32"),
        wrap("float32"),
        args("float64"),
        wrap("float64"),
    )
}
/// The Go toolchain folder that tools/gate.sh adds to PATH, else `go` from PATH.
fn go_tool() -> std::path::PathBuf {
    let local = std::env::var_os("HOME")
        .map(|home| std::path::PathBuf::from(home).join(".local/go/bin/go"));
    match local {
        Some(path) if path.is_file() => path,
        _ => std::path::PathBuf::from("go"),
    }
}
#[test]
fn binding_replay_cgo() {
    if c_library("a").is_none() {
        return;
    }
    let (path, rows) = write_rows("sverif-cgo-rows.tsv");
    let tmp = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"));
    let source = tmp.join("sverif_cgo_replay_test.go");
    let mut go = GO_REPLAY_HEAD.to_string();
    for name in BOUND {
        go += &go_entry(name);
    }
    go += "}\n";
    std::fs::write(&source, go).unwrap();
    let target = workspace().join("go/cgo/sverif_cgo_replay_test.go");
    let overlay = tmp.join("sverif-cgo-overlay.json");
    let json = format!(
        "{{\"Replace\":{{{:?}:{:?}}}}}",
        target.display().to_string(),
        source.display().to_string()
    );
    std::fs::write(&overlay, json).unwrap();
    let Some(stdout) = run_binding(
        "Go cgo",
        std::process::Command::new(go_tool())
            .args([
                "test",
                "-tags",
                "ricemath_capi",
                "-count=1",
                "-v",
                "-run",
                "^TestSverifReplay$",
            ])
            .arg(format!("-overlay={}", overlay.display()))
            .arg("./cgo")
            .current_dir(workspace().join("go"))
            .env("SVERIF_ROWS", &path)
            .env("CGO_ENABLED", "1")
            .env("GOTOOLCHAIN", "local")
            .env("GOPROXY", "off")
            .env("GOWORK", "off")
            .env("GOFLAGS", ""),
    ) else {
        return;
    };
    let found = binding_output(&stdout);
    compare_rows("cgo", &rows, &found);
    for (code, _, name) in BOUNDARY {
        let expected = format!("BOUNDARY\tstabilitycgo: {name} (status {code})");
        assert_eq!(found[&format!("boundary-{code}")], expected);
    }
}
