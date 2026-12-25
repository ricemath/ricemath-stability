//! C99 replay of the measured `_u` and `_f32_u` calls, header coverage of every scoped function,
//! plain-header stability and the documentation section.
use std::path::{Path, PathBuf};
use std::process::Command;

#[cfg(all(unix, not(target_env = "musl")))]
mod tool_present;
type Res = Result<(), Box<dyn core::error::Error>>;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn read(path: &str) -> std::io::Result<String> {
    std::fs::read_to_string(root().join(path))
}

#[cfg(all(unix, not(target_env = "musl")))]
#[test]
fn c99_measured_reference_error_warning_and_four_thread_tests() -> Res {
    if !tool_present::tool_present("cc", "--version") {
        return Ok(());
    }
    let release = std::env::current_exe()?
        .components()
        .any(|c| c.as_os_str() == "release");
    let dir = root()
        .join("target")
        .join(if release { "release" } else { "debug" });
    let mut build = Command::new("cargo");
    build.args(["build", "-p", "ricemath-stability-capi", "--offline"]);
    if release {
        build.arg("--release");
    }
    assert!(build.current_dir(root()).status()?.success(), "build capi");
    let out = std::env::temp_dir().join("rm_measured_c");
    std::fs::create_dir_all(&out)?;
    let bin = out.join("measured");
    let cc_status = Command::new("cc")
        .current_dir(root())
        .args(["-std=c99", "-Wall", "-Wextra", "-Wpedantic", "-Werror"])
        .args(["-I", "capi/include", "capi/tests/c/measured.c"])
        .arg(dir.join("libricemath_stability_capi.a"))
        .args(["-ldl", "-lpthread", "-lm", "-o"])
        .arg(&bin)
        .status()?;
    assert!(cc_status.success(), "compile measured.c");
    let ran = Command::new(&bin)
        .arg(root().join("tests/data/uncertain_reference.tsv"))
        .status()?;
    assert!(ran.success(), "run measured.c");
    Ok(())
}

#[test]
fn every_scoped_plain_function_has_both_measured_forms_with_matching_order() -> Res {
    let plain = read("capi/include/ricemath_stability.h")?;
    let optional = read("capi/include/ricemath_stability_uncertain.h")?;
    let scope = read("docs/uncertainty-scope.md")?;
    let mut count = 0;
    for line in scope
        .lines()
        .filter(|l| l.starts_with("| `rm_stability_") && l.contains("| In scope |"))
    {
        let name = line.split('`').nth(1).ok_or("no name")?;
        let want = format!("{name}_u");
        let declaration = optional
            .lines()
            .find(|l| l.starts_with(&format!("int32_t {want}(")))
            .ok_or(format!("missing {want}"))?;
        let plain_line = plain
            .lines()
            .find(|l| l.starts_with(&format!("int32_t {name}(")))
            .ok_or(format!("missing plain {name}"))?;
        let inputs = |s: &str| -> Vec<String> {
            let args = s
                .split('(')
                .nth(1)
                .unwrap_or("")
                .split(')')
                .next()
                .unwrap_or("");
            args.split(',')
                .map(|a| a.trim().rsplit([' ', '*']).next().unwrap_or("").to_owned())
                .collect()
        };
        let (p, m) = (inputs(plain_line), inputs(declaration));
        assert_eq!(p, m, "{want}: parameter names and order");
        assert!(
            declaration.ends_with("rm_stability_error_detail *detail);"),
            "{want}"
        );
        count += 1;
    }
    assert_eq!(count, 80);
    assert_eq!(optional.matches("_u(rm_measured ").count(), 40);
    assert_eq!(optional.matches("_f32_u(rm_measured_f32").count(), 40);
    Ok(())
}

#[test]
fn measured_exports_are_in_the_optional_header_only() -> Res {
    let source = read("capi/src/measured.rs")?;
    let plain = read("capi/include/ricemath_stability.h")?;
    let exports = source
        .lines()
        .filter(|l| l.starts_with("measured! {"))
        .count();
    assert_eq!(exports, 40);
    assert!(!plain.contains("rm_measured") && !plain.contains("_u("));
    Ok(())
}

#[test]
fn documentation_has_the_measured_section_after_the_plain_part() -> Res {
    let page = read("docs/c-api.md")?;
    let plain = page.find("rm_stability_euler_load(").ok_or("no plain")?;
    let heading = page
        .find("## Numbers with an uncertainty")
        .ok_or("no section")?;
    assert!(plain < heading);
    let section = page.get(heading..).ok_or("no tail")?;
    for word in [
        "rm_stability_euler_load_u",
        "standard deviation",
        "exact",
        "temperature",
        "note",
        "Status 0",
        "_propagate",
    ] {
        assert!(section.contains(word), "{word}");
    }
    let last_propagate = section.rfind("_propagate").ok_or("no end")?;
    let last_measured = section.rfind("_u(").ok_or("no call")?;
    assert!(
        last_propagate > last_measured,
        "the section ends with propagation"
    );
    Ok(())
}
