//! Linux: the shared library has the SONAME lib<name>.so, and a program linked with its full path
//! records only the short name. Needs `cargo build --release -p ricemath-stability-capi` first
//! (the gate does this).
#![cfg(target_os = "linux")]

use std::path::{Path, PathBuf};
use std::process::Command;

const SHORT: &str = "libricemath_stability_capi.so";

fn ok<T, E: std::fmt::Debug>(result: Result<T, E>, what: &str) -> T {
    match result {
        Ok(value) => value,
        Err(error) => panic!("{what}: {error:?}"),
    }
}

fn library_path() -> PathBuf {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("target")
        .join("release")
        .join(SHORT);
    assert!(
        path.is_file(),
        "{} is missing: run cargo build --release -p ricemath-stability-capi",
        path.display()
    );
    path
}

fn dynamic_section(path: &Path) -> String {
    let out = ok(
        Command::new("readelf").arg("-d").arg(path).output(),
        "readelf must run",
    );
    assert!(out.status.success(), "readelf -d failed");
    String::from_utf8_lossy(&out.stdout).into_owned()
}

fn bracketed(line: &str) -> Option<String> {
    let start = line.find('[')? + 1;
    let end = line[start..].find(']')? + start;
    Some(line[start..end].to_string())
}

#[test]
fn soname_is_the_short_name() {
    let text = dynamic_section(&library_path());
    let soname: Vec<String> = text
        .lines()
        .filter(|l| l.contains("(SONAME)"))
        .filter_map(bracketed)
        .collect();
    assert_eq!(soname, vec![SHORT.to_string()], "SONAME must be {SHORT}");
}

#[test]
fn program_linked_by_full_path_needs_only_the_short_name() {
    let lib = library_path();
    let dir = std::env::temp_dir().join(format!("ricemath-soname-{}", std::process::id()));
    ok(std::fs::create_dir_all(&dir), "temp dir");
    let source = dir.join("empty.c");
    let program = dir.join("linked");
    ok(
        std::fs::write(&source, "int main(void) { return 0; }\n"),
        "write source",
    );

    let status = ok(
        Command::new("cc")
            .arg("-std=c99")
            .arg(&source)
            .arg("-Wl,--no-as-needed")
            .arg(&lib)
            .arg("-o")
            .arg(&program)
            .status(),
        "cc must run",
    );
    assert!(status.success(), "linking with the full path failed");

    let text = dynamic_section(&program);
    let needed: Vec<String> = text
        .lines()
        .filter(|l| l.contains("(NEEDED)"))
        .filter_map(bracketed)
        .collect();
    let _ = std::fs::remove_dir_all(&dir);
    assert!(
        needed.iter().any(|n| n == SHORT),
        "NEEDED must list {SHORT}, got {needed:?}"
    );
    assert!(
        needed.iter().all(|n| !n.contains('/')),
        "NEEDED must have no path, got {needed:?}"
    );
}
