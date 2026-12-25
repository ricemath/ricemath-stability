//! Runs each C example of docs/c-api.md that a "Prints:" block follows and compares the output with the page.
#![cfg(test)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

#[cfg(all(unix, not(target_env = "musl")))]
mod tool_present;

const PAGE: &str = include_str!("../../docs/c-api.md");

/// The (code, output) pairs: a c block, a blank line, "Prints:", a blank line and a text block.
fn examples() -> Vec<(String, String)> {
    let mut found = Vec::new();
    let mut rest = PAGE;
    while let Some(start) = rest.find("```c\n") {
        let after = rest.get(start + 5..).unwrap_or("");
        let Some(end) = after.find("\n```\n") else {
            break;
        };
        let code = after.get(..end).unwrap_or("");
        let tail = after.get(end + 5..).unwrap_or("");
        if let Some(text) = tail.strip_prefix("\nPrints:\n\n```text\n") {
            let stop = text.find("\n```").unwrap_or(text.len());
            found.push((code.to_string(), text.get(..stop).unwrap_or("").to_string()));
        }
        rest = tail;
    }
    found
}

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

#[cfg(all(unix, not(target_env = "musl")))]
#[test]
fn c_page_examples_print_the_text_of_the_page() {
    // Given the c blocks of docs/c-api.md, when each is built and run, then its output equals the page.
    if !tool_present::tool_present("cc", "--version") {
        return;
    }
    let list = examples();
    assert!(list.len() >= 23, "{} examples with output", list.len());
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".into());
    let built = Command::new(cargo)
        .args([
            "build",
            "--offline",
            "--release",
            "-p",
            "ricemath-stability-capi",
        ])
        .current_dir(root())
        .status()
        .unwrap();
    assert!(built.success());
    let library = root().join("target/release/libricemath_stability_capi.a");
    let work = std::env::temp_dir().join(format!("rm-stability-c-page-{}", std::process::id()));
    fs::create_dir_all(&work).unwrap();
    for (i, (code, expected)) in list.iter().enumerate() {
        let source = if code.contains("int main") {
            code.clone()
        } else {
            format!(
                "#include <stdio.h>\n#include <stdint.h>\n#include \"ricemath_stability.h\"\nint main(void) {{\n{code}\nreturn 0;\n}}\n"
            )
        };
        let file = work.join(format!("example{i}.c"));
        let exe = work.join(format!("example{i}"));
        fs::write(&file, source).unwrap();
        let compiled = Command::new("cc")
            .args(["-std=c99", "-Wall", "-Wextra", "-I"])
            .arg(root().join("capi/include"))
            .arg(&file)
            .arg(&library)
            .args(["-ldl", "-lpthread", "-lm", "-o"])
            .arg(&exe)
            .status()
            .unwrap();
        assert!(compiled.success(), "example {i} does not build:\n{code}");
        let output = Command::new(&exe).output().unwrap();
        let actual = String::from_utf8(output.stdout).unwrap();
        assert_eq!(actual.trim_end(), expected, "example {i}:\n{code}");
    }
    fs::remove_dir_all(&work).unwrap();
}
