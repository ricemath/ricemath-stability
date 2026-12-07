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
            &[
                if name.contains("sway") {
                    2.0
                } else {
                    0.8
                },
                0.0
            ],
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
