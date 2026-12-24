//! Ada uncertain overloads (Euler group): the Ada check program runs against
//! `tests/data/uncertain_reference.tsv`. The program covers plain literals, the
//! reference rows, `near_limit` notes, unavailable reads and invalid inputs.
use std::path::Path;
use std::process::Command;

fn tool_found(name: &str) -> bool {
    Command::new(name).arg("--version").output().is_ok()
}

/// Given the Ada tests and the reference table, when the check program is built
/// and run, then it prints UNCERTAIN OK. Without gprbuild the test is skipped,
/// as in tools/gate.sh.
#[test]
fn ada_agrees_with_the_reference_table() {
    if !tool_found("gprbuild") {
        return;
    }
    let obj = std::env::temp_dir().join("ricemath_ada_uncertain_obj");
    let define = format!("-XRICEMATH_ADA_OBJ={}", obj.display());
    let built = Command::new("gprbuild")
        .args([
            "-q",
            "-p",
            &define,
            "-P",
            "ada/tests/ricemath_stability_uncertain.gpr",
        ])
        .output();
    let built = built.map(|o| (o.status.success(), o.stderr));
    assert!(matches!(built, Ok((true, _))), "gprbuild failed: {built:?}");
    let out = Command::new(obj.join("uncertain").join("uncertain_check"))
        .arg("tests/data/uncertain_reference.tsv")
        .output();
    let text = out.map(|o| String::from_utf8_lossy(&o.stdout).into_owned());
    assert!(
        matches!(&text, Ok(t) if t.lines().last() == Some("UNCERTAIN OK")),
        "{text:?}"
    );
}

/// Given the Ada page, when it is read, then the plain call comes first with no
/// word about uncertainty, and a later section shows both calls, the note and
/// the sentence that plain calls do not change.
#[test]
fn ada_page_shows_the_plain_call_first() {
    let page = std::fs::read_to_string(Path::new("docs/ada.md")).unwrap_or_default();
    let section = page.find("## Numbers with an uncertainty");
    let use_at = page.find("## Use");
    assert!(matches!((use_at, section), (Some(a), Some(b)) if a < b));
    let before = section.map_or("", |b| page.get(..b).unwrap_or(""));
    assert!(!before.to_lowercase().contains("uncertain"));
    let after = section.map_or("", |b| page.get(b..).unwrap_or(""));
    assert!(after.contains("Euler.U.Image"));
    assert!(after.contains("Plain calls do not change"));
    assert!(after.contains("Euler.Euler_Load (200_000.0, 8.0, 4.0)"));
}

/// Given the Ada sources, when the Euler spec is read, then the plain
/// signatures are still present beside the Measured overloads.
#[test]
fn plain_ada_signatures_do_not_change() {
    let spec = std::fs::read_to_string("ada/src/ricemath_stability-euler.ads").unwrap_or_default();
    assert!(spec.contains("function Euler_Load (E, I, L_Eff : Real) return Result;"));
    assert!(spec.contains("function Euler_Stress (E, Slenderness : Real) return Result;"));
    assert!(spec.contains("function Euler_Slenderness (E, Stress : Real) return Result;"));
}
