//! The validation report: replays every pair of the plan in f64 and f32 and compares the
//! measured counts and worst errors with the committed `docs/validation-report.json`.
//! `STAB_WRITE_REPORT=1` writes that file instead.

mod common;

use std::env;
use std::fs;
use std::path::PathBuf;

use common::Case;
use ricemath_stability::{
    Error, Float, amplification_end_moments, amplification_point_load, amplification_uniform_load,
    euler_load, euler_slenderness, euler_stress, flexural_torsional_load,
    flexural_torsional_symmetric, johnson_stress, johnson_transition, k_braced, k_sway, ltb_length,
    ltb_moment, plate_critical_stress, plate_k_biaxial, plate_k_compression, rankine_stress,
    secant_max_stress, secant_yield_stress, torsional_load,
};

fn replay_euler_load<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(vec![euler_load(c.arg(0), c.arg(1), c.arg(2))?])
}

fn replay_euler_stress<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(vec![euler_stress(c.arg(0), c.arg(1))?])
}

fn replay_euler_slenderness<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(vec![euler_slenderness(c.arg(0), c.arg(1))?])
}

fn replay_secant_max_stress<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(vec![secant_max_stress(
        c.arg(0),
        c.arg(1),
        c.arg(2),
        c.arg(3),
    )?])
}

fn replay_secant_yield_stress<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(vec![secant_yield_stress(
        c.arg(0),
        c.arg(1),
        c.arg(2),
        c.arg(3),
    )?])
}

fn replay_johnson_transition<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(vec![johnson_transition(c.arg(0), c.arg(1))?])
}

fn replay_johnson_stress<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(vec![johnson_stress(c.arg(0), c.arg(1), c.arg(2))?])
}

fn replay_rankine_stress<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(vec![rankine_stress(c.arg(0), c.arg(1), c.arg(2))?])
}

fn replay_k_braced<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(vec![k_braced(c.arg(0), c.arg(1))?])
}

fn replay_k_sway<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(vec![k_sway(c.arg(0), c.arg(1))?])
}

fn replay_torsional_load<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(vec![torsional_load(
        c.arg(0),
        c.arg(1),
        c.arg(2),
        c.arg(3),
        c.arg(4),
        c.arg(5),
    )?])
}

fn replay_flexural_torsional_symmetric<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(vec![flexural_torsional_symmetric(
        c.arg(0),
        c.arg(1),
        c.arg(2),
    )?])
}

fn replay_flexural_torsional_load<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(vec![flexural_torsional_load(
        c.arg(0),
        c.arg(1),
        c.arg(2),
        c.arg(3),
        c.arg(4),
        c.arg(5),
    )?])
}

fn replay_ltb_moment<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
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
}

fn replay_ltb_length<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(vec![ltb_length(
        c.arg(0),
        c.arg(1),
        c.arg(2),
        c.arg(3),
        c.arg(4),
        c.arg(5),
    )?])
}

fn replay_plate_k_compression<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(plate_k_compression(c.arg(0))?.to_vec())
}

fn replay_plate_k_biaxial<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(plate_k_biaxial(c.arg(0), c.arg(1))?.to_vec())
}

fn replay_plate_critical_stress<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(vec![plate_critical_stress(
        c.arg(0),
        c.arg(1),
        c.arg(2),
        c.arg(3),
        c.arg(4),
    )?])
}

fn replay_amplification_uniform_load<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(vec![amplification_uniform_load(c.arg(0))?])
}

fn replay_amplification_point_load<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(vec![amplification_point_load(c.arg(0))?])
}

fn replay_amplification_end_moments<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(vec![amplification_end_moments(c.arg(0), c.arg(1))?])
}

/// Replays one pair in one type and gives its line of the report.
fn line<T: Float>(function: &str, method: &str, kind: &str) -> String {
    let adapter: fn(&Case) -> Result<Vec<T>, Error> = match function {
        "euler_load" => replay_euler_load,
        "euler_stress" => replay_euler_stress,
        "euler_slenderness" => replay_euler_slenderness,
        "secant_max_stress" => replay_secant_max_stress,
        "secant_yield_stress" => replay_secant_yield_stress,
        "johnson_transition" => replay_johnson_transition,
        "johnson_stress" => replay_johnson_stress,
        "rankine_stress" => replay_rankine_stress,
        "k_braced" => replay_k_braced,
        "k_sway" => replay_k_sway,
        "torsional_load" => replay_torsional_load,
        "flexural_torsional_symmetric" => replay_flexural_torsional_symmetric,
        "flexural_torsional_load" => replay_flexural_torsional_load,
        "ltb_moment" => replay_ltb_moment,
        "ltb_length" => replay_ltb_length,
        "plate_k_compression" => replay_plate_k_compression,
        "plate_k_biaxial" => replay_plate_k_biaxial,
        "plate_critical_stress" => replay_plate_critical_stress,
        "amplification_uniform_load" => replay_amplification_uniform_load,
        "amplification_point_load" => replay_amplification_point_load,
        "amplification_end_moments" => replay_amplification_end_moments,
        _ => panic!("unknown report function: {function}"),
    };
    let r = common::replay::<T, _>(function, method, adapter);
    format!(
        "{{\"function\":\"{function}\",\"method\":\"{method}\",\"type\":\"{kind}\",\
         \"rows\":{},\"error_rows\":{},\"x_rows\":{},\"worst\":{:.3e}}}\n",
        r.rows, r.error_rows, r.x_rows, r.worst
    )
}

#[test]
fn report_equals_the_committed_file() {
    let lines: Vec<String> = common::PLAN
        .iter()
        .flat_map(|&(function, method)| {
            [
                line::<f64>(function, method, "f64"),
                line::<f32>(function, method, "f32"),
            ]
        })
        .collect();
    assert_eq!(lines.len(), 42);
    let report = lines.concat();
    let path: PathBuf = [env!("CARGO_MANIFEST_DIR"), "docs", "validation-report.json"]
        .iter()
        .collect();
    if env::var("STAB_WRITE_REPORT").is_ok_and(|v| v == "1") {
        fs::write(&path, report).unwrap();
        return;
    }
    let committed = fs::read_to_string(&path).unwrap();
    assert_eq!(
        report, committed,
        "the report differs from docs/validation-report.json"
    );
}
