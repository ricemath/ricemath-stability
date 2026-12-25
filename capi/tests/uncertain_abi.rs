//! Optional C uncertainty header: plain header unchanged, layouts, coexistence, notes, packaging.
use std::ffi::CStr;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;

#[cfg(all(unix, not(target_env = "musl")))]
mod tool_present;
type Res = Result<(), Box<dyn core::error::Error>>;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn read(path: &str) -> io::Result<String> {
    std::fs::read_to_string(root().join(path))
}

#[cfg(all(unix, not(target_env = "musl")))]
fn compile(cc: &str, std: &str, src: &str, out: &str) -> Res {
    let dir = std::env::temp_dir().join("rm_uncertain_abi");
    std::fs::create_dir_all(&dir)?;
    let exe = dir.join(out);
    let built = Command::new(cc)
        .current_dir(root())
        .args([
            &format!("-std={std}"),
            "-Wall",
            "-Wextra",
            "-Wpedantic",
            "-Werror",
        ])
        .args(["-I", "capi/include", "-I", "capi/tests/c", src, "-o"])
        .arg(&exe)
        .status()?;
    assert!(built.success(), "compile {src}");
    assert!(Command::new(&exe).status()?.success(), "run {src}");
    Ok(())
}

#[test]
fn plain_header_has_no_uncertain_declarations() -> Res {
    let plain = read("capi/include/ricemath_stability.h")?;
    assert!(!plain.contains("rm_measured") && !plain.contains("note_text"));
    assert!(plain.contains("#define RM_STABILITY_UNKNOWN_ERROR 6"));
    Ok(())
}

#[cfg(all(unix, not(target_env = "musl")))]
#[test]
fn layouts_in_c99() -> Res {
    if !tool_present::tool_present("cc", "--version") {
        return Ok(());
    }
    compile("cc", "c99", "capi/tests/c/uncertain_abi.c", "abi")
}

#[cfg(all(unix, not(target_env = "musl")))]
#[test]
fn headers_coexist_in_c_and_cpp_in_either_order() -> Res {
    if !tool_present::tool_present("cc", "--version")
        || !tool_present::tool_present("c++", "--version")
    {
        return Ok(());
    }
    compile("cc", "c99", "capi/tests/c/coexist_ab.c", "ab_c")?;
    compile("cc", "c99", "capi/tests/c/coexist_ba.c", "ba_c")?;
    compile("c++", "c++11", "capi/tests/c/coexist_ab.cpp", "ab_cpp")?;
    compile("c++", "c++11", "capi/tests/c/coexist_ba.cpp", "ba_cpp")
}

#[test]
fn exports_in_both_headers_and_release_ships_both() -> Res {
    let both = read("capi/include/ricemath_stability.h")?
        + &read("capi/include/ricemath_stability_uncertain.h")?;
    let lib = read("capi/src/lib.rs")?;
    for line in lib
        .lines()
        .filter(|l| l.starts_with("pub extern \"C\" fn rm_stability_"))
    {
        let name = line.split("fn ").nth(1).and_then(|r| r.split('(').next());
        let name = name.ok_or("no name")?;
        assert!(both.contains(&format!("{name}(")), "{name}");
    }
    assert!(read(".github/workflows/c-release.yml")?.contains("ricemath_stability_uncertain.h"));
    Ok(())
}

fn text(note: i32) -> String {
    // SAFETY: the function takes any integer and returns a static NUL-ended text.
    let p = unsafe { CStr::from_ptr(ricemath_stability_capi::rm_stability_note_text(note)) };
    p.to_string_lossy().into_owned()
}

#[test]
fn note_text_distinguishes_notes() {
    assert_eq!(text(0), "no report");
    assert_eq!(text(1), "near_limit");
    assert_eq!(text(2), "unavailable");
    assert_eq!(text(1 + 256 * 3), "near_limit at a named input");
    assert_eq!(text(2 + 256), "unavailable at a named input");
    assert_eq!(text(-1), "unknown note");
}
