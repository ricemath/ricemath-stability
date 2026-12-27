//! Linux: the shared library has the SONAME lib<name>.so, and a program linked with its full path
//! records only the short name. Needs `cargo build --release -p ricemath-stability-capi` first
//! (the gate does this).
#![cfg(target_os = "linux")]

use std::path::{Path, PathBuf};
use std::process::Command;

const SHORT: &str = "libricemath_stability_capi.so";

fn library_path() -> Result<PathBuf, String> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("target")
        .join("release")
        .join(SHORT);
    if path.is_file() {
        Ok(path)
    } else {
        Err(format!(
            "{} is missing: run cargo build --release -p ricemath-stability-capi",
            path.display()
        ))
    }
}

fn dynamic_section(path: &Path) -> Result<String, String> {
    let out = Command::new("readelf")
        .arg("-d")
        .arg(path)
        .output()
        .map_err(|e| format!("readelf must run: {e}"))?;
    if !out.status.success() {
        return Err("readelf -d failed".to_string());
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

fn bracketed(line: &str) -> Option<String> {
    let start = line.find('[')? + 1;
    let end = line[start..].find(']')? + start;
    Some(line[start..end].to_string())
}

fn entries(text: &str, tag: &str) -> Vec<String> {
    text.lines()
        .filter(|l| l.contains(tag))
        .filter_map(bracketed)
        .collect()
}

#[test]
fn soname_is_the_short_name() -> Result<(), String> {
    let text = dynamic_section(&library_path()?)?;
    let soname = entries(&text, "(SONAME)");
    assert_eq!(soname, vec![SHORT.to_string()], "SONAME must be {SHORT}");
    Ok(())
}

#[test]
fn program_linked_by_full_path_needs_only_the_short_name() -> Result<(), String> {
    let lib = library_path()?;
    let dir = std::env::temp_dir().join(format!("ricemath-soname-{}", std::process::id()));
    std::fs::create_dir_all(&dir).map_err(|e| format!("temp dir: {e}"))?;
    let source = dir.join("empty.c");
    let program = dir.join("linked");
    std::fs::write(&source, "int main(void) { return 0; }\n")
        .map_err(|e| format!("write source: {e}"))?;

    let status = Command::new("cc")
        .arg("-std=c99")
        .arg(&source)
        .arg("-Wl,--no-as-needed")
        .arg(&lib)
        .arg("-o")
        .arg(&program)
        .status()
        .map_err(|e| format!("cc must run: {e}"))?;
    if !status.success() {
        return Err("linking with the full path failed".to_string());
    }

    let text = dynamic_section(&program)?;
    let needed = entries(&text, "(NEEDED)");
    let _ = std::fs::remove_dir_all(&dir);
    assert!(
        needed.iter().any(|n| n == SHORT),
        "NEEDED must list {SHORT}, got {needed:?}"
    );
    assert!(
        needed.iter().all(|n| !n.contains('/')),
        "NEEDED must have no path, got {needed:?}"
    );
    Ok(())
}
