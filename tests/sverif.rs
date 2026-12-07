//! Independent verification of fresh rounded oracle inputs and contract regressions.
mod common;
use ricemath_stability::{self as r, Error, Float};
macro_rules! dispatch {
    ($(($name:literal, $path:path, $shape:ident, [$($arg:ident),+]));+;) => {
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
    assert!(matches!(
        r::alignment::g_for_k_braced(0.0_f64, 0.0),
        Err(Error::InvalidInput { name: "k", .. })
    ));
    assert!(matches!(
        r::alignment::g_for_k_braced(0.0_f32, 0.0),
        Err(Error::InvalidInput { name: "k", .. })
    ));
    assert!(matches!(
        r::alignment::g_for_k_sway(0.0_f64, 0.0),
        Err(Error::InvalidInput { name: "k", .. })
    ));
    assert!(matches!(
        r::alignment::g_for_k_sway(0.0_f32, 0.0),
        Err(Error::InvalidInput { name: "k", .. })
    ));
    assert!(matches!(
        r::alignment::g_for_k_braced(0.75_f64, 0.0),
        Err(Error::InvalidInput { name: "gb", .. })
    ));
    assert!(matches!(
        r::alignment::g_for_k_sway(2.0_f64, 0.0),
        Err(Error::InvalidInput { name: "gb", .. })
    ));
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
