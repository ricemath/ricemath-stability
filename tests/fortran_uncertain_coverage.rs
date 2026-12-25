//! Coverage gate: each function with a `_u` or `_propagate` form in the C header (a `_f32` form counts
//! with its `f64` form) has an uncertainty form in `fortran/src/ricemath_stability_uncertain.f90`
//! (a function `rm_stability_<name>_u` that takes `type(measured)`), or a reason in `EXCLUDED`.

use std::collections::BTreeSet;
use std::fs;

/// Functions that cannot have a Fortran uncertainty form, each with its reason. Empty: every function has one.
const EXCLUDED: &[(&str, &str)] = &[];

fn read(path: &str) -> String {
    fs::read_to_string(format!("{}/{path}", env!("CARGO_MANIFEST_DIR"))).expect("file readable")
}

/// Base names with a `_u` or `_propagate` form in the header text.
fn header_names(header: &str) -> BTreeSet<String> {
    header
        .lines()
        .filter_map(|line| line.strip_prefix("int32_t rm_stability_"))
        .filter_map(|rest| rest.split_once('(').map(|(name, _)| name))
        .filter_map(|name| {
            name.strip_suffix("_u")
                .or_else(|| name.strip_suffix("_propagate"))
        })
        .map(|base| base.strip_suffix("_f32").unwrap_or(base).to_string())
        .collect()
}

/// Names of the Fortran functions `rm_stability_<name>_u` that take `type(measured)`.
fn fortran_names(source: &str) -> BTreeSet<String> {
    source
        .split("end function ")
        .filter(|body| body.contains("type(measured), intent(in)"))
        .filter_map(|body| {
            let rest = body.split("function rm_stability_").nth(1)?;
            let name: String = rest
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                .collect();
            name.strip_suffix("_u").map(str::to_string)
        })
        .collect()
}

/// The names that have neither a Fortran form nor a reason.
fn missing(header: &str, source: &str) -> Vec<String> {
    let have = fortran_names(source);
    header_names(header)
        .into_iter()
        .filter(|n| !have.contains(n) && !EXCLUDED.iter().any(|(e, _)| e == n))
        .collect()
}

fn header() -> String {
    read("capi/include/ricemath_stability_uncertain.h")
}

fn source() -> String {
    read("fortran/src/ricemath_stability_uncertain.f90")
}

#[test]
fn coverage_passes() {
    let h = header();
    assert!(header_names(&h).len() >= 40);
    assert_eq!(missing(&h, &source()), Vec::<String>::new());
}

#[test]
fn removed_form_fails_the_test_and_names_it() {
    let h = header();
    let src = source();
    let victim = "plate_k_biaxial";
    assert!(fortran_names(&src).contains(victim));
    // Copy of the source with the victim function left out.
    let copy: Vec<&str> = src
        .split("end function ")
        .filter(|d| !d.contains(&format!("function rm_stability_{victim}_u(")))
        .collect();
    assert_eq!(
        missing(&h, &copy.join("end function ")),
        vec![victim.to_string()]
    );
}

#[test]
fn every_exclusion_has_a_reason() {
    for (name, reason) in EXCLUDED {
        let r = reason.trim().to_lowercase();
        assert!(!name.is_empty() && !r.is_empty() && !r.contains("not written yet"));
    }
}

#[test]
fn gate_runs_the_coverage_test() {
    assert!(read("tools/gate.sh").contains("--test fortran_uncertain_coverage"));
}
