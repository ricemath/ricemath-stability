//! Optional C uncertainty header: plain header unchanged, layouts, coexistence, notes, packaging.
use std::path::Path;
use std::process::Command;

fn read(path: &str) -> String {
    std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(path)).unwrap()
}

fn root() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn compile(cc: &str, std: &str, src: &str, out: &str) {
    let dir = std::env::temp_dir().join("rm_uncertain_abi");
    std::fs::create_dir_all(&dir).unwrap();
    let exe = dir.join(out);
    let mut cmd = Command::new(cc);
    cmd.current_dir(root())
        .args([
            &format!("-std={std}"),
            "-Wall",
            "-Wextra",
            "-Wpedantic",
            "-Werror",
        ])
        .args(["-I", "capi/include", "-I", "capi/tests/c", src, "-o"])
        .arg(&exe);
    assert!(cmd.status().unwrap().success(), "compile {src}");
    assert!(Command::new(&exe).status().unwrap().success(), "run {src}");
}

#[test]
fn plain_header_has_no_uncertain_declarations() {
    let plain = read("capi/include/ricemath_stability.h");
    assert!(!plain.contains("rm_measured") && !plain.contains("note_text"));
    assert!(plain.contains("#define RM_STABILITY_UNKNOWN_ERROR 6"));
}

#[test]
fn layouts_in_c99() {
    compile("cc", "c99", "capi/tests/c/uncertain_abi.c", "abi");
}

#[test]
fn headers_coexist_in_c_and_cpp_in_either_order() {
    compile("cc", "c99", "capi/tests/c/coexist_ab.c", "ab_c");
    compile("cc", "c99", "capi/tests/c/coexist_ba.c", "ba_c");
    compile("c++", "c++11", "capi/tests/c/coexist_ab.cpp", "ab_cpp");
    compile("c++", "c++11", "capi/tests/c/coexist_ba.cpp", "ba_cpp");
}

#[test]
fn exports_in_both_headers_and_release_ships_both() {
    let both = read("capi/include/ricemath_stability.h")
        + &read("capi/include/ricemath_stability_uncertain.h");
    let lib = read("capi/src/lib.rs");
    for line in lib
        .lines()
        .filter(|l| l.starts_with("pub extern \"C\" fn rm_stability_"))
    {
        let name = line.split("fn ").nth(1).unwrap().split('(').next().unwrap();
        assert!(both.contains(&format!("{name}(")), "{name}");
    }
    let wf = read(".github/workflows/c-release.yml");
    assert!(wf.contains("ricemath_stability_uncertain.h"));
}

#[test]
fn note_text_distinguishes_notes() {
    let t = |n: i32| {
        unsafe { std::ffi::CStr::from_ptr(ricemath_stability_capi::rm_stability_note_text(n)) }
            .to_str()
            .unwrap()
            .to_owned()
    };
    assert_eq!(t(0), "no report");
    assert_eq!(t(1), "near_limit");
    assert_eq!(t(2), "unavailable");
    assert_eq!(t(1 + 256 * 3), "near_limit at a named input");
    assert_eq!(t(2 + 256), "unavailable at a named input");
    assert_eq!(t(-1), "unknown note");
}
