//! Coverage gate: each function with a `_u` or `_propagate` form in the C header (a `_f32` form counts
//! with its `f64` form) has an uncertainty form in `ada/src/` (a function that takes `U.Measured`), or
//! a reason in `EXCLUDED`.

use std::collections::BTreeSet;
use std::fs;

/// Functions that cannot have an Ada uncertainty form, each with its reason. Empty: every function has one.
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

/// Lower-case names of the Ada functions whose declaration takes `U.Measured`.
fn ada_names(ada: &str) -> BTreeSet<String> {
    ada.split(';')
        .filter(|decl| decl.contains("U.Measured"))
        .filter_map(|decl| {
            let rest = decl.split("function ").nth(1)?;
            let name: String = rest
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                .collect();
            Some(name.to_lowercase())
        })
        .collect()
}

/// The names that have neither an Ada form nor a reason.
fn missing(header: &str, ada: &str) -> Vec<String> {
    let have = ada_names(ada);
    header_names(header)
        .into_iter()
        .filter(|n| !have.contains(n) && !EXCLUDED.iter().any(|(e, _)| e == n))
        .collect()
}

/// All Ada specs of the library, joined.
fn ada_text() -> String {
    let dir = format!("{}/ada/src", env!("CARGO_MANIFEST_DIR"));
    let mut files: Vec<_> = fs::read_dir(dir)
        .expect("ada/src readable")
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|x| x == "ads"))
        .collect();
    files.sort();
    files
        .iter()
        .map(|p| fs::read_to_string(p).expect("spec readable"))
        .collect::<Vec<_>>()
        .join("\n")
}

fn header() -> String {
    read("capi/include/ricemath_stability_uncertain.h")
}

#[test]
fn coverage_passes() {
    let h = header();
    assert!(header_names(&h).len() >= 40);
    assert_eq!(missing(&h, &ada_text()), Vec::<String>::new());
}

#[test]
fn removed_form_fails_the_test() {
    let h = header();
    let ada = ada_text();
    let victim = "plate_k_biaxial";
    assert!(ada_names(&ada).contains(victim));
    // Copy of the names text with every declaration of the victim left out.
    let copy: Vec<&str> = ada
        .split(';')
        .filter(|d| {
            !(d.contains("U.Measured") && d.to_lowercase().contains(&format!("function {victim} ")))
        })
        .collect();
    assert_eq!(missing(&h, &copy.join(";")), vec![victim.to_string()]);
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
    assert!(read("tools/gate.sh").contains("--test ada_uncertain_coverage"));
}

#[test]
fn user_page_has_plain_and_uncertain_examples() {
    let doc = read("docs/ada.md");
    for name in [
        "Stepped_Column_Factor",
        "Secant_Max_Stress",
        "Secant_Yield_Stress",
        "Secant_Max_Stress_Unequal",
        "Secant_Yield_Stress_Unequal",
    ] {
        let start = doc.find(&format!("### {name}\n")).expect("section");
        let rest = &doc[start + 4..];
        let section = &rest[..rest.find("\n### ").unwrap_or(rest.len())];
        assert!(section.contains("- Example: `"), "{name}: plain example");
        assert!(
            section.contains("- Example with an uncertainty: `"),
            "{name}: uncertain example"
        );
    }
}
