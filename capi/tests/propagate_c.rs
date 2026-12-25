//! C99 replay of the `_propagate` exports, and the two-header symbol comparison.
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
fn c99_reference_pointer_error_seam_and_thread_tests() -> Res {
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
    let out = std::env::temp_dir().join("rm_propagate_c");
    std::fs::create_dir_all(&out)?;
    let bin = out.join("propagate");
    let cc_status = Command::new("cc")
        .current_dir(root())
        .args(["-std=c99", "-Wall", "-Wextra", "-Wpedantic", "-Werror"])
        .args(["-I", "capi/include", "capi/tests/c/propagate.c"])
        .arg(dir.join("libricemath_stability_capi.a"))
        .args(["-ldl", "-lpthread", "-lm", "-o"])
        .arg(&bin)
        .status()?;
    assert!(cc_status.success(), "compile propagate.c");
    let ran = Command::new(&bin)
        .arg(root().join("tests/data/uncertain_reference.tsv"))
        .status()?;
    assert!(ran.success(), "run propagate.c");
    Ok(())
}

#[test]
fn every_propagate_export_is_declared_once_and_in_the_optional_header_only() -> Res {
    let source = read("capi/src/propagate.rs")?;
    let optional = read("capi/include/ricemath_stability_uncertain.h")?;
    let plain = read("capi/include/ricemath_stability.h")?;
    let mut count = 0;
    for line in source.lines().filter(|l| l.starts_with("prop! {")) {
        let names: Vec<&str> = line
            .split(", ")
            .filter(|f| f.starts_with("rm_stability_") && f.contains("_propagate"))
            .collect();
        assert_eq!(names.len(), 2, "{line}");
        for name in names {
            let declaration = format!("int32_t {name}(");
            assert_eq!(optional.matches(&declaration).count(), 1, "{name}");
            assert!(!plain.contains(name), "{name} is in the plain header");
            count += 1;
        }
    }
    assert_eq!(count, 80);
    assert_eq!(
        optional.matches("int32_t rm_stability_").count(),
        160,
        "80 propagate and 80 measured"
    );
    Ok(())
}
