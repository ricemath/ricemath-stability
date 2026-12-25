//! Fortran uncertain generics (Euler group): the Fortran test program runs against
//! `tests/data/uncertain_reference.tsv`; the old example and the user page are checked.
//! Without gfortran the build tests are skipped, as in tools/gate.sh.
use std::path::{Path, PathBuf};
use std::process::Command;

mod tool_present;

/// Compile the module files and one program into a folder of its own; return the program path.
fn build(program: &str, tag: &str) -> Option<PathBuf> {
    if !tool_present::tool_present("gfortran", "--version") {
        return None;
    }
    let dir = std::env::temp_dir().join(format!("ricemath_fortran_{tag}"));
    std::fs::create_dir_all(&dir).ok()?;
    let exe = dir.join(tag);
    let lib = Path::new("target/release").canonicalize().ok()?;
    let built = Command::new("gfortran")
        .args([
            "-std=f2018",
            "-Wall",
            "-Wextra",
            "-Wno-compare-reals",
            "-Werror",
        ])
        .arg("-J")
        .arg(&dir)
        .args([
            "fortran/src/ricemath_stability.f90",
            "fortran/src/ricemath_stability_uncertain.f90",
            "fortran/test/uncertain_dispatch.f90",
            program,
        ])
        .arg(format!("-L{}", lib.display()))
        .args(["-lricemath_stability_capi"])
        .arg(format!("-Wl,-rpath,{}", lib.display()))
        .arg("-o")
        .arg(&exe)
        .output();
    let built = built.map(|o| {
        (
            o.status.success(),
            String::from_utf8_lossy(&o.stderr).into_owned(),
        )
    });
    assert!(
        matches!(&built, Ok((true, _))),
        "gfortran failed: {built:?}"
    );
    Some(exe)
}

fn run(exe: &Path, args: &[&str]) -> String {
    let out = Command::new(exe).args(args).output();
    out.map(|o| String::from_utf8_lossy(&[o.stdout, o.stderr].concat()).into_owned())
        .unwrap_or_default()
}

/// Given the Fortran test program and the reference table, when it runs, then the values,
/// `std_dev` and gradient agree, the value has the bits of the plain result, the correlation
/// matrix is optional, `near_limit` gives a note with the input name, and a bad `std_dev` is an error
/// that names `std_dev`.
#[test]
fn fortran_agrees_with_the_reference_table() {
    let Some(exe) = build("fortran/test/uncertain.f90", "uncertain") else {
        return;
    };
    let text = run(&exe, &["tests/data/uncertain_reference.tsv"]);
    assert_eq!(text.lines().last(), Some("UNCERTAIN OK"), "{text}");
}

/// Given the Fortran example from before this change, when it is compiled with the new module
/// files and run, then it prints the output that fortran/README.md shows.
#[test]
fn old_fortran_example_does_not_change() {
    let Some(exe) = build("fortran/example/column.f90", "column") else {
        return;
    };
    let text = run(&exe, &[]);
    assert!(text.contains("Euler load: 1754.6 kN"), "{text}");
    assert!(text.contains("Error: invalid_input in l_eff"), "{text}");
}

/// Given the Fortran page, when it is read, then the plain call comes first with no word about
/// uncertainty, and a later section shows both calls, the note and the sentence that plain calls
/// do not change.
#[test]
fn fortran_page_shows_the_plain_call_first() {
    let page = std::fs::read_to_string("fortran/README.md").unwrap_or_default();
    let section = page.find("## Numbers with an uncertainty");
    let example = page.find("## Example");
    assert!(matches!((example, section), (Some(a), Some(b)) if a < b));
    let before = section.map_or("", |b| page.get(..b).unwrap_or(""));
    assert!(!before.to_lowercase().contains("uncertain"));
    let after = section.map_or("", |b| page.get(b..).unwrap_or(""));
    assert!(after.contains("rm_stability_note_image"));
    assert!(after.contains("type(measured)"));
    assert!(after.contains("Plain calls do not change"));
    assert!(after.contains("rm_stability_euler_load(e, i, l_eff, load)"));
}
