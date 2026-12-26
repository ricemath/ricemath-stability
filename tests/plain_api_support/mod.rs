//! Shared read-only compatibility capture, also used by the explicit generator.
use ricemath_stability::{self as r, Error, Float};
macro_rules! dispatch {
    ($(($name:literal, $path:path, $shape:ident, [$($arg:ident),+]));+;) => {
        pub(crate) fn call<T: Float>(name: &str, args: &[T]) -> Result<Vec<T>, Error> {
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

pub(crate) fn rust_signatures() -> Vec<String> {
    let mut result = Vec::new();
    let mut paths: Vec<_> = std::fs::read_dir("src")
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "rs"))
        .collect();
    paths.sort();
    for path in paths {
        let text = std::fs::read_to_string(&path).unwrap();
        let module = path.file_stem().unwrap().to_str().unwrap();
        let mut lines = text.lines();
        while let Some(line) = lines.next() {
            if line.starts_with("pub fn ")
                || line.starts_with("pub use ")
                || (module == "float" && line.starts_with("    fn ") && line.ends_with(';'))
            {
                let end = if line.starts_with("pub fn ") {
                    '{'
                } else {
                    ';'
                };
                let mut signature = line.to_string();
                while !signature.contains(end) {
                    signature.push(' ');
                    signature.push_str(lines.next().unwrap());
                }
                let signature = signature
                    .split(end)
                    .next()
                    .unwrap()
                    .split_whitespace()
                    .collect::<String>();
                if let Some((prefix, members)) = signature.split_once("::{") {
                    for member in members
                        .trim_end_matches('}')
                        .split(',')
                        .filter(|m| !m.is_empty())
                    {
                        result.push(format!("rust\t{module}\t{prefix}::{member}"));
                    }
                } else {
                    result.push(format!("rust\t{module}\t{signature}"));
                }
            }
        }
    }
    result
}

pub(crate) fn signatures() -> Vec<String> {
    let mut result = rust_signatures();
    let header = std::fs::read_to_string("capi/include/ricemath_stability.h").unwrap();
    for line in header
        .lines()
        .filter(|l| l.contains("rm_stability_") && l.ends_with(");"))
    {
        result.push(format!(
            "c\t{}",
            line.split_whitespace().collect::<String>()
        ));
    }
    result
}

pub(crate) fn bits(precision: &str, function: &str, inputs: &str) -> String {
    let args: Vec<f64> = inputs.split(',').map(|v| v.parse().unwrap()).collect();
    let result: Vec<String> = if precision == "f64" {
        call::<f64>(function, &args)
            .unwrap()
            .iter()
            .map(|v| format!("{:016x}", v.to_bits()))
            .collect()
    } else {
        let args: Vec<_> = args.into_iter().map(<f32 as Float>::from_f64).collect();
        call::<f32>(function, &args)
            .unwrap()
            .iter()
            .map(|v| format!("{:08x}", v.to_bits()))
            .collect()
    };
    result.join(",")
}
