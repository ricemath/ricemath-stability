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

/// A result of one value as the result vector of a replay closure.
fn one<T: Float>(r: Result<T, Error>) -> Result<Vec<T>, Error> {
    r.map(|v| vec![v])
}

/// The column rows: Euler, secant, Johnson, Rankine and the effective length factors.
fn column<T: Float>(function: &str, c: &Case) -> Result<Vec<T>, Error> {
    let a = |i| c.arg::<T>(i);
    match function {
        "euler_load" => one(euler_load(a(0), a(1), a(2))),
        "euler_stress" => one(euler_stress(a(0), a(1))),
        "euler_slenderness" => one(euler_slenderness(a(0), a(1))),
        "secant_max_stress" => one(secant_max_stress(a(0), a(1), a(2), a(3))),
        "secant_yield_stress" => one(secant_yield_stress(a(0), a(1), a(2), a(3))),
        "johnson_transition" => one(johnson_transition(a(0), a(1))),
        "johnson_stress" => one(johnson_stress(a(0), a(1), a(2))),
        "rankine_stress" => one(rankine_stress(a(0), a(1), a(2))),
        "k_braced" => one(k_braced(a(0), a(1))),
        "k_sway" => one(k_sway(a(0), a(1))),
        _ => member(function, c),
    }
}

/// The torsional, lateral-torsional, plate and beam-column rows. An unknown name gives an
/// error, so its replay fails.
fn member<T: Float>(function: &str, c: &Case) -> Result<Vec<T>, Error> {
    let a = |i| c.arg::<T>(i);
    match function {
        "torsional_load" => one(torsional_load(a(0), a(1), a(2), a(3), a(4), a(5))),
        "flexural_torsional_symmetric" => one(flexural_torsional_symmetric(a(0), a(1), a(2))),
        "flexural_torsional_load" => {
            one(flexural_torsional_load(a(0), a(1), a(2), a(3), a(4), a(5)))
        }
        "ltb_moment" => one(ltb_moment(
            a(0),
            a(1),
            a(2),
            a(3),
            a(4),
            a(5),
            a(6),
            a(7),
        )),
        "ltb_length" => one(ltb_length(a(0), a(1), a(2), a(3), a(4), a(5))),
        "plate_k_compression" => plate_k_compression(a(0)).map(|v| v.to_vec()),
        "plate_k_biaxial" => plate_k_biaxial(a(0), a(1)).map(|v| v.to_vec()),
        "plate_critical_stress" => one(plate_critical_stress(a(0), a(1), a(2), a(3), a(4))),
        "amplification_uniform_load" => one(amplification_uniform_load(a(0))),
        "amplification_point_load" => one(amplification_point_load(a(0))),
        "amplification_end_moments" => one(amplification_end_moments(a(0), a(1))),
        _ => Err(Error::NotConverged { steps: 0 }),
    }
}

/// Replays one pair in one type and gives its line of the report.
fn line<T: Float>(function: &str, method: &str, kind: &str) -> String {
    let r = common::replay::<T, _>(function, method, |c| column(function, c));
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
