//! Scenario "all remaining functions are present": each name with a `_u` form in the C header has a
//! `_U` worksheet function in `excel-xll/`, a documentation row and a case in the harness.

use std::collections::BTreeSet;
use std::fs;

fn read(path: &str) -> String {
    fs::read_to_string(format!("{}/{path}", env!("CARGO_MANIFEST_DIR"))).expect("file readable")
}

fn header_names() -> BTreeSet<String> {
    read("capi/include/ricemath_stability_uncertain.h")
        .lines()
        .filter_map(|line| line.strip_prefix("int32_t rm_stability_"))
        .filter_map(|rest| rest.split_once('(').map(|(name, _)| name.to_string()))
        .filter_map(|name| name.strip_suffix("_u").map(str::to_string))
        .filter(|base| !base.ends_with("_f32"))
        .collect()
}

fn listed_names() -> BTreeSet<String> {
    read("excel-xll/src/udf_u_list.h")
        .lines()
        .filter_map(|line| line.strip_prefix("UUDF("))
        .map(|rest| rest.split(',').next().expect("name").to_string())
        .collect()
}

#[test]
fn all_remaining_functions_are_present() {
    let all = header_names();
    assert_eq!(all.len(), 40);
    // No function is excluded: each one has an uncertainty form in Excel.
    assert_eq!(listed_names(), all);
}

#[test]
fn harness_builds_a_case_for_each_name() {
    let harness = read("excel-xll/tests/harness.c");
    assert!(harness.contains("#include \"udf_u_list.h\""));
    assert!(harness.contains("registrations == 61"));
}

#[test]
fn doc_lists_each_function_once() {
    let doc = read("docs/excel-xll.md");
    for name in listed_names() {
        let row = format!("| `STABILITY.{}_U` |", name.to_uppercase());
        assert_eq!(doc.matches(&row).count(), 1, "{name}");
    }
}

#[test]
fn reference_rows_cover_the_new_functions_that_have_them() {
    let reference = read("tests/data/uncertain_reference.tsv");
    let listed = listed_names();
    for line in reference
        .lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("function"))
    {
        let name = line.split('\t').next().expect("name");
        assert!(listed.contains(name), "{name} has no _U function");
    }
}
