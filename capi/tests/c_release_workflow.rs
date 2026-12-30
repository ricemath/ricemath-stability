//! Checks the C archive workflow and rejects unsafe release guards and action references.
#![cfg(test)]

use std::fs;
use std::path::Path;

const RELEASE_GUARD: &str = "    if: github.event_name == 'push' && (startsWith(github.ref, 'refs/tags/v') || startsWith(github.ref, 'refs/tags/c-v'))";
const TARGETS: [&str; 5] = [
    "x86_64-unknown-linux-gnu",
    "aarch64-unknown-linux-gnu",
    "x86_64-apple-darwin",
    "aarch64-apple-darwin",
    "x86_64-pc-windows-msvc",
];

fn workflow() -> String {
    fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../.github/workflows/c-release.yml"),
    )
    .unwrap()
}

fn valid_workflow(text: &str) -> bool {
    let Some((build, release)) = text.split_once("\n  release:\n") else {
        return false;
    };
    let Some((release_settings, release_steps)) = release.split_once("    steps:\n") else {
        return false;
    };
    let actions: Vec<_> = text
        .lines()
        .filter_map(|line| line.trim().trim_start_matches("- ").strip_prefix("uses: "))
        .collect();
    let pinned = actions.len() == 7
        && actions.iter().all(|action| {
            let Some((_, reference)) = action.split_once('@') else {
                return false;
            };
            let Some(sha) = reference.split_whitespace().next() else {
                return false;
            };
            sha.len() == 40 && sha.bytes().all(|byte| byte.is_ascii_hexdigit())
        });
    pinned
        && build.contains("  push:\n    tags: ['v*', 'c-v*']\n  workflow_dispatch:")
        && build.contains("permissions:\n  contents: read\n")
        && build.contains("fail-fast: false")
        && TARGETS.iter().all(|target| build.contains(target))
        && release_settings
            .lines()
            .filter(|line| line.trim_start().starts_with("if:"))
            .eq([RELEASE_GUARD])
        && release_settings.contains("    needs: build\n")
        && release_settings.contains("    permissions:\n      contents: write\n")
        && release_steps.contains("sha256sum *.tar.gz *.zip > SHA256SUMS.txt")
        && release_steps.contains("sha256sum -c SHA256SUMS.txt")
        && release_steps.contains("gh release upload")
        && release_steps.contains("tools/make_sbom.py")
        && release_settings.contains("      id-token: write\n      attestations: write\n")
        && !build.contains("gh release")
}

#[test]
fn c_release_builds_five_targets_and_publishes_only_tag_pushes() {
    // Given the workflow, when checked, then all targets, pins, checksums and the push guard exist.
    assert!(valid_workflow(&workflow()));
}

#[test]
fn c_release_rejects_manual_release_and_unpinned_actions() {
    // Given unsafe mutations, when checked, then manual releases and missing action pins fail.
    let text = workflow();
    for guard in [
        "    if: startsWith(github.ref, 'refs/tags/v')",
        "    if: github.event_name == 'workflow_dispatch'",
        "    if: github.event_name == 'push' || github.event_name == 'workflow_dispatch'",
        "",
    ] {
        assert!(!valid_workflow(&text.replace(RELEASE_GUARD, guard)));
    }
    assert!(!valid_workflow(&text.replace(
        "actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1",
        "actions/checkout@v7",
    )));
    assert!(!valid_workflow(&text.replace("    if:", "    ignored:")));
}

#[test]
fn c_archive_documentation_has_downloads_targets_and_verification() {
    // Given the C page, when read, then it describes archive names, targets and checksum verification.
    let page = include_str!("../../docs/c-api.md");
    for required in [
        "## Prebuilt archives",
        "https://github.com/ricemath/ricemath-stability/releases",
        "ricemath-stability-capi-<version>-<target>",
        "sha256sum -c SHA256SUMS.txt",
        ".zip",
        ".tar.gz",
    ]
    .into_iter()
    .chain(TARGETS)
    {
        assert!(page.contains(required), "missing {required}");
    }
}

#[test]
fn platform_workflows_use_local_pinned_templates_and_stability_replay() {
    // Given local workflows, when inspected, then the platform matrix and stability replay exist.
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    for name in ["release-ci.yml", "wheels.yml", "c-release.yml"] {
        let text = fs::read_to_string(root.join(".github/workflows").join(name)).unwrap();
        let source = fs::read_to_string(root.join("docs/sources/ci-template").join(name)).unwrap();
        assert!(source.contains("ricemath-roots"));
        assert!(text.contains("LIB_CAPI_PACKAGE: ricemath-stability-capi"));
        assert!(text.contains("GIT_CONFIG_VALUE_1: lf"));
        assert!(!text.contains("ricemath-roots"));
        assert!(!text.contains("pyrmathroots"));
    }
    let release = fs::read_to_string(root.join(".github/workflows/release-ci.yml")).unwrap();
    for required in [
        "  native:",
        "  musl:",
        "  emulated:",
        "windows-11-arm",
        "s390x-unknown-linux-gnu",
        "tags: ['v*']",
    ] {
        assert!(release.contains(required), "missing {required}");
    }
    let wheels = fs::read_to_string(root.join(".github/workflows/wheels.yml")).unwrap();
    for required in [
        "manylinux2014_i686",
        "musllinux_1_2_aarch64",
        "windows-arm64",
        "test_replay.py",
        "test_pyo3_wheel.py",
        "fixture_results.tsv",
    ] {
        assert!(wheels.contains(required), "missing {required}");
    }
    assert!(!wheels.contains("--features catalog"));
    assert!(!wheels.contains("wheel_replay.py"));
}

#[test]
fn all_workflows_use_pinned_actions_and_portable_targets() {
    // Given every workflow, when inspected, then actions are pinned and retired options are absent.
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    for entry in fs::read_dir(root.join(".github/workflows")).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|ext| ext == "yml") {
            let text = fs::read_to_string(path).unwrap();
            for retired in ["macos-13", "macos-14", "-march=native", "target-cpu=native"] {
                assert!(!text.contains(retired), "found {retired}");
            }
            for line in text.lines() {
                if let Some(action) = line.trim().trim_start_matches("- ").strip_prefix("uses: ") {
                    assert!(!action.contains("/.github/workflows/"));
                    let (_, reference) = action.split_once('@').unwrap();
                    let sha = reference.split_whitespace().next().unwrap();
                    assert_eq!(sha.len(), 40);
                    assert!(sha.bytes().all(|byte| byte.is_ascii_hexdigit()));
                }
            }
        }
    }
}

#[test]
fn c_release_matrix_has_ten_entries_with_levels_and_no_fma() {
    // Given the workflow, when the matrix is read, then it has 10 entries, level flags and the count 10.
    let text = workflow();
    let (build, release) = text.split_once("\n  release:\n").unwrap();
    let matrix = build.split_once("        include:\n").unwrap().1;
    let matrix = matrix.split_once("    runs-on:").unwrap().0;
    let entries: Vec<&str> = matrix.split("          - target: ").skip(1).collect();
    assert_eq!(entries.len(), 10);
    let count = |level: &str| {
        entries
            .iter()
            .filter(|e| e.contains(&format!("level: {level}\n")))
            .count()
    };
    assert_eq!(count("baseline"), 6);
    assert_eq!(count("x86-64-v3"), 2);
    assert_eq!(count("x86-64-v4"), 2);
    assert!(
        entries
            .iter()
            .any(|e| e.starts_with("aarch64-pc-windows-msvc\n") && e.contains("windows-11-arm"))
    );
    assert!(build.contains("RUSTFLAGS=\"-C target-cpu=$LEVEL -C target-feature=-fma\""));
    assert!(build.contains("-arch=$arch -host_arch=$arch"));
    assert!(build.contains("built and not run"));
    assert!(build.contains("RICEMATH_STABILITY_LIB"));
    assert!(release.contains("-eq 10"));
    assert!(!release.contains("-eq 5"));
}

#[test]
fn c_archive_documentation_lists_ten_archives_normal_first() {
    // Given the C page, when read, then the normal archive comes before the level archives.
    let page = include_str!("../../docs/c-api.md");
    let normal = page.find("`x86_64-unknown-linux-gnu` (normal").unwrap();
    for level in ["x86-64-v3", "x86-64-v4"] {
        assert!(normal < page.find(&format!("-gnu-{level}`")).unwrap());
    }
    assert!(page.contains("/lib64/ld-linux-x86-64.so.2 --help"));
}
