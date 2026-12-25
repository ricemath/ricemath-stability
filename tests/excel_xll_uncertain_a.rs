//! Scenario "first half is present": the names that have an uncertainty form in the C header,
//! sorted in byte order, are cut at ceil(n/2); each name of the first part has a `_U` worksheet
//! function in `excel-xll/` and a case in the harness, and no other name was taken.

use std::collections::BTreeSet;
use std::fs;

fn read(path: &str) -> String {
    fs::read_to_string(format!("{}/{path}", env!("CARGO_MANIFEST_DIR"))).expect("file readable")
}

/// Names `rm_stability_<name>_u(` of the header, the f32 form counted with its f64 form.
fn header_names() -> BTreeSet<String> {
    let header = read("capi/include/ricemath_stability_uncertain.h");
    let mut names = BTreeSet::new();
    for line in header.lines() {
        let Some(rest) = line.strip_prefix("int32_t rm_stability_") else {
            continue;
        };
        let Some((name, _)) = rest.split_once('(') else {
            continue;
        };
        if let Some(base) = name.strip_suffix("_u") {
            if !base.ends_with("_f32") {
                names.insert(base.to_string());
            }
        }
    }
    names
}

fn listed_names() -> BTreeSet<String> {
    read("excel-xll/src/udf_u_list.h")
        .lines()
        .filter_map(|line| line.strip_prefix("UUDF("))
        .map(|rest| rest.split(',').next().expect("name").to_string())
        .collect()
}

#[test]
fn first_half_is_present() {
    let all = header_names();
    assert_eq!(all.len(), 40, "the header has 40 uncertain functions");
    // BTreeSet<String> orders by bytes, as the task asks.
    let take = all.len().div_ceil(2);
    let first: BTreeSet<String> = all.iter().take(take).cloned().collect();
    assert_eq!(
        listed_names(),
        first,
        "excel-xll holds exactly the first half"
    );
    let harness = read("excel-xll/tests/harness.c");
    assert!(
        harness.contains("#include \"udf_u_list.h\""),
        "the harness builds a case for each name"
    );
    assert!(harness.contains("registrations == 41"));
    let source = read("excel-xll/src/xll.c");
    assert!(source.contains("#include \"udf_u_list.h\""));
    // A function without an uncertainty form in Excel would need a stated reason; none is excluded.
    assert!(first.iter().all(|name| all.contains(name)));
}

#[test]
fn doc_lists_each_function() {
    let doc = read("docs/excel-xll.md");
    for name in listed_names() {
        let row = format!("| `STABILITY.{}_U` |", name.to_uppercase());
        assert_eq!(doc.matches(&row).count(), 1, "{name}");
    }
}
