//! Coverage gate: each function with a `_u` or `_propagate` form in the C header (a `_f32` form counts
//! with its `f64` form) has a `_U` worksheet function in `excel-xll/`, or a reason in `EXCLUDED`.

use std::collections::BTreeSet;
use std::fs;

/// Functions that cannot have a `_U` form, each with its reason. Empty: every function has one.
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

/// Names with a `UUDF(` row in the list text.
fn listed_names(list: &str) -> BTreeSet<String> {
    list.lines()
        .filter_map(|line| line.strip_prefix("UUDF("))
        .map(|rest| rest.split(',').next().expect("name").to_string())
        .collect()
}

/// The names that have neither a `_U` form nor a reason.
fn missing(header: &str, list: &str) -> Vec<String> {
    let listed = listed_names(list);
    header_names(header)
        .into_iter()
        .filter(|n| !listed.contains(n) && !EXCLUDED.iter().any(|(e, _)| e == n))
        .collect()
}

fn inputs() -> (String, String) {
    (
        read("capi/include/ricemath_stability_uncertain.h"),
        read("excel-xll/src/udf_u_list.h"),
    )
}

#[test]
fn coverage_passes() {
    let (header, list) = inputs();
    assert!(header_names(&header).len() >= 40);
    assert_eq!(missing(&header, &list), Vec::<String>::new());
}

#[test]
fn removed_form_fails_the_test() {
    let (header, list) = inputs();
    let victim = listed_names(&list).into_iter().next().expect("one name");
    let prefix = format!("UUDF({victim},");
    let kept: Vec<&str> = list.lines().filter(|l| !l.starts_with(&prefix)).collect();
    let copy = kept.join("\n");
    assert_eq!(missing(&header, &copy), vec![victim]);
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
    let gate = read("tools/gate.sh");
    assert!(gate.contains("--test excel_xll_uncertain_coverage"));
}

#[test]
fn user_page_has_two_examples_per_function() {
    let doc = read("docs/excel-xll.md");
    for name in listed_names(&read("excel-xll/src/udf_u_list.h")) {
        let up = name.to_uppercase();
        let plain = format!("| `{name}` | `=STABILITY.{up}_U(");
        assert_eq!(doc.matches(&plain).count(), 1, "{name}: example row");
        let row = doc.lines().find(|l| l.starts_with(&plain)).expect("row");
        assert_eq!(
            row.matches("=STABILITY.").count(),
            2,
            "{name}: two examples"
        );
    }
}
