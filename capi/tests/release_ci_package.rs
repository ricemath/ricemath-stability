//! Checks that release-ci.yml tests the unpacked crate package in the jobs native, musl and emulated.
#![cfg(test)]

use std::fs;
use std::path::Path;

fn read(path: &str) -> String {
    fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(path)).unwrap()
}

fn package_checks(section: &str) -> bool {
    section.contains("cargo package --no-verify --allow-dirty --locked")
        && section.contains("-eq 1")
        && section.contains("vendor/generated/num-core")
        && section.contains("LIB_CORE_PATCH")
}

#[test]
fn jobs_test_the_unpacked_package() {
    // Given release-ci.yml, when the three jobs are read, then each tests the unpacked package.
    let text = read(".github/workflows/release-ci.yml");
    let (native, rest) = text.split_once("\n  musl:\n").unwrap();
    let (musl, emulated) = rest.split_once("\n  emulated:\n").unwrap();
    assert!(package_checks(native));
    assert!(native.contains("cygpath -u"));
    assert!(native.contains("cargo test --release --config"));
    assert!(native.contains("--workspace --exclude ricemath-stability"));
    assert!(package_checks(musl));
    assert!(musl.contains("\"${CARGO_TARGET_DIR:-target}/package/"));
    assert!(musl.contains("--workspace --exclude ricemath-stability"));
    assert!(package_checks(emulated));
    assert!(emulated.contains("cross test --release --target ${{ matrix.target }}"));
    assert!(emulated.contains("CROSS_CONFIG=\"$GITHUB_WORKSPACE/.github/cross.toml\""));
}

#[test]
fn cross_config_has_a_table_for_each_target() {
    // Given the matrix of the emulated job, when .github/cross.toml is read, then each target has a table.
    let text = read(".github/workflows/release-ci.yml");
    let cross = read(".github/cross.toml");
    let (_, matrix) = text.split_once("        target:\n").unwrap();
    let targets: Vec<_> = matrix
        .lines()
        .map_while(|l| l.strip_prefix("          - "))
        .collect();
    assert_eq!(targets.len(), 5);
    for target in targets {
        let (_, table) = cross.split_once(&format!("[target.{target}]\n")).unwrap();
        let table = table.split("\n[").next().unwrap();
        let native = table.contains("runner = \"native\"");
        assert_eq!(
            native,
            target.starts_with("s390x") || target.starts_with("powerpc64le"),
            "{target}"
        );
    }
}
