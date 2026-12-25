//! Coverage gate: each plain function of the C header has a wrapper in `matlab/generated/`, and each
//! `_propagate` form of the uncertain header has a row in the MEX table (the uncertain call of the
//! wrapper), or a reason in `EXCLUDED`.

use std::collections::BTreeSet;
use std::fs;

/// Functions that cannot have a MATLAB form, each with its reason. Empty: every function has one.
const EXCLUDED: &[(&str, &str)] = &[];

fn read(path: &str) -> String {
    fs::read_to_string(format!("{}/{path}", env!("CARGO_MANIFEST_DIR"))).expect("file readable")
}

/// Names of the double functions of the plain header and of the `_propagate` exports.
fn header_names(plain: &str, uncertain: &str) -> (BTreeSet<String>, BTreeSet<String>) {
    let names = |text: &str, take: fn(&str) -> Option<String>| -> BTreeSet<String> {
        text.lines()
            .filter_map(|l| l.strip_prefix("int32_t rm_stability_"))
            .filter_map(|r| r.split_once('(').map(|(n, rest)| (n, rest)))
            .filter_map(|(n, rest)| {
                if rest.starts_with("double ") {
                    take(n)
                } else {
                    None
                }
            })
            .collect()
    };
    let plain_names = names(plain, |n| Some(n.to_string()));
    let propagated: BTreeSet<String> = uncertain
        .lines()
        .filter_map(|l| l.strip_prefix("int32_t rm_stability_"))
        .filter_map(|r| r.split_once('(').map(|(n, _)| n))
        .filter_map(|n| n.strip_suffix("_propagate"))
        .map(str::to_string)
        .collect();
    (plain_names, propagated)
}

fn excluded(name: &str) -> bool {
    EXCLUDED.iter().any(|(e, _)| *e == name)
}

/// Plain names without a wrapper file in `wrappers` (a list of file names), and propagate names
/// without a table row in `table`.
fn missing(plain: &str, uncertain: &str, wrappers: &BTreeSet<String>, table: &str) -> Vec<String> {
    let (plain_names, propagated) = header_names(plain, uncertain);
    let mut out: Vec<String> = plain_names
        .into_iter()
        .filter(|n| !excluded(n) && !wrappers.contains(n))
        .collect();
    out.extend(
        propagated
            .into_iter()
            .filter(|n| !excluded(n) && !table.contains(&format!("propagate_{n},")))
            .map(|n| format!("{n} (uncertain)")),
    );
    out
}

fn wrappers() -> BTreeSet<String> {
    let dir = format!(
        "{}/matlab/generated/+ricemath/+stability",
        env!("CARGO_MANIFEST_DIR")
    );
    fs::read_dir(dir)
        .expect("wrapper folder readable")
        .filter_map(|e| e.ok())
        .filter_map(|e| {
            e.file_name()
                .to_str()?
                .strip_suffix(".m")
                .map(str::to_string)
        })
        .collect()
}

fn headers() -> (String, String) {
    (
        read("capi/include/ricemath_stability.h"),
        read("capi/include/ricemath_stability_uncertain.h"),
    )
}

#[test]
fn coverage_passes() {
    let (plain, uncertain) = headers();
    assert!(header_names(&plain, &uncertain).0.len() >= 40);
    let table = read("matlab/generated/ricemath_stability_mex_table.h");
    assert_eq!(
        missing(&plain, &uncertain, &wrappers(), &table),
        Vec::<String>::new()
    );
}

#[test]
fn removed_function_fails_the_test_and_names_it() {
    let (plain, uncertain) = headers();
    let table = read("matlab/generated/ricemath_stability_mex_table.h");
    let victim = "stepped_column_factor";
    let mut copy = wrappers();
    assert!(copy.remove(victim));
    let thin_table = table.replace(&format!("propagate_{victim},"), "");
    assert_eq!(
        missing(&plain, &uncertain, &copy, &thin_table),
        vec![victim.to_string(), format!("{victim} (uncertain)")]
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
    assert!(read("tools/gate.sh").contains("--test matlab_coverage"));
}
