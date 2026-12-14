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
    let pinned = actions.len() == 4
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
        && release_steps.contains("sha256sum ricemath-stability-capi-* > SHA256SUMS.txt")
        && release_steps.contains("sha256sum -c SHA256SUMS.txt")
        && release_steps.contains("gh release upload")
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
