//! Ada coverage of the uncertainty forms: each function of the C header with a `_u` or
//! `_propagate` form (the `_f32` form counts with its f64 form) has a `Measured`
//! overload in `ada/src/`, or is in the reasoned list `EXEMPT` below.
//! The scope is in `docs/uncertainty-scope.md`. The test reads text only and runs in
//! milliseconds.
use std::collections::BTreeSet;
use std::fs;

/// Functions that cannot have an uncertain form in Ada, each with its reason.
/// "Not written yet" is never a reason. The list is empty when every function has a form.
const EXEMPT: &[(&str, &str)] = &[];

/// The function names (without the `rm_stability_` prefix and the form suffix) that
/// the header declares with a `_u` or `_propagate` form.
fn header_names(header: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for word in header.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_')) {
        let Some(rest) = word.strip_prefix("rm_stability_") else {
            continue;
        };
        let base = rest
            .strip_suffix("_propagate")
            .or_else(|| rest.strip_suffix("_u"));
        if let Some(base) = base {
            out.insert(base.strip_suffix("_f32").unwrap_or(base).to_owned());
        }
    }
    out
}

/// The lower-case names of the Ada functions that take a `Measured` argument.
fn ada_names(specs: &[String]) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for text in specs {
        let code: String = text
            .lines()
            .filter(|l| !l.trim_start().starts_with("--"))
            .collect::<Vec<_>>()
            .join("\n");
        for decl in code.split(';') {
            if !decl.contains("Measured") {
                continue;
            }
            let mut words = decl.split_whitespace();
            while let Some(w) = words.next() {
                if w.eq_ignore_ascii_case("function") {
                    if let Some(name) = words.next() {
                        out.insert(name.trim_matches('"').to_ascii_lowercase());
                    }
                    break;
                }
            }
        }
    }
    out
}

/// The names with no Ada form that are not in the reasoned list.
fn missing(header: &BTreeSet<String>, ada: &BTreeSet<String>) -> Vec<String> {
    header
        .iter()
        .filter(|n| !ada.contains(*n) && !EXEMPT.iter().any(|(e, _)| e == n))
        .cloned()
        .collect()
}

fn real_specs() -> Vec<String> {
    let mut specs = Vec::new();
    let dir = fs::read_dir("ada/src").map(|d| d.flatten().collect::<Vec<_>>());
    for entry in dir.unwrap_or_default() {
        if entry.path().extension().is_some_and(|e| e == "ads") {
            specs.push(fs::read_to_string(entry.path()).unwrap_or_default());
        }
    }
    specs
}

fn real_header() -> String {
    fs::read_to_string("capi/include/ricemath_stability_uncertain.h").unwrap_or_default()
}

/// Given the C header and ada/src, when the coverage test runs, then each function with
/// an uncertain form has an Ada form or is in the reasoned list; a failure names it.
#[test]
fn every_uncertain_function_has_an_ada_form() {
    let header = header_names(&real_header());
    assert!(header.len() > 30, "header read: {} names", header.len());
    let ada = ada_names(&real_specs());
    assert!(ada.len() > 5, "ada read: {} names", ada.len());
    let gone = missing(&header, &ada);
    assert!(gone.is_empty(), "no uncertain form in ada/: {gone:?}");
}

/// Given the reasoned list, when the test runs, then each reason is not empty and is
/// not "not written yet", and each name is a header function.
#[test]
fn exempt_list_has_real_reasons() {
    let header = header_names(&real_header());
    for (name, reason) in EXEMPT {
        assert!(header.contains(*name), "{name} is not in the header");
        let low = reason.to_ascii_lowercase();
        assert!(!low.trim().is_empty(), "{name}: empty reason");
        assert!(!low.contains("not written yet"), "{name}: bad reason");
    }
}

/// Given a copy of the Ada names with one form removed, when the coverage check runs on
/// the copy, then it reports that function. The real files are not changed.
#[test]
fn removing_one_ada_form_is_reported() {
    let header = header_names(&real_header());
    let ada = ada_names(&real_specs());
    for gone in ["euler_load", "plate_critical_stress"] {
        assert!(ada.contains(gone), "{gone} should be present in ada/");
        let mut copy = ada.clone();
        copy.remove(gone);
        assert!(missing(&header, &copy).iter().any(|n| n == gone), "{gone}");
    }
}

/// Given a copy of the header text with one extra form, when the check runs, then it
/// reports the new function.
#[test]
fn an_extra_header_form_is_reported() {
    let text = format!("{}\nint rm_stability_zz_new_f32_u(void);", real_header());
    let header = header_names(&text);
    let ada = ada_names(&real_specs());
    assert!(missing(&header, &ada).iter().any(|n| n == "zz_new"));
}

/// Given tools/gate.sh, when it is read, then it runs this coverage test.
#[test]
fn the_gate_runs_the_coverage_test() {
    let gate = fs::read_to_string("tools/gate.sh").unwrap_or_default();
    assert!(gate.contains("--test ada_uncertain_coverage"));
}
