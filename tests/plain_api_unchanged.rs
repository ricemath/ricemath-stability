//! Plain API compatibility pins. Regenerate explicitly with:
//! `python3 tools/oracle/gen_plain_api.py` (the tests never write data).
mod common;
mod plain_api_support;

use plain_api_support::{bits, rust_signatures, signatures};

fn verify(data: &str, current: &[String]) {
    let mut counts = std::collections::BTreeMap::new();
    for line in data.lines().filter(|l| !l.starts_with('#')) {
        if line.starts_with("rust\t") || line.starts_with("c\t") {
            assert!(
                current.iter().any(|s| s == line),
                "missing or changed signature: {line}"
            );
        } else if line.starts_with("bits\t") {
            let fields: Vec<_> = line.split('\t').collect();
            let [_, precision, name, inputs, expected] = fields.as_slice() else {
                panic!("invalid compatibility row: {line}");
            };
            assert_eq!(
                bits(precision, name, inputs),
                *expected,
                "changed result: {name} {precision}({inputs})"
            );
            counts
                .entry((*name, *precision))
                .or_insert_with(std::collections::BTreeSet::new)
                .insert(*inputs);
        } else {
            panic!("invalid compatibility row: {line}");
        }
    }
    assert!(!counts.is_empty(), "no result pins");
    for signature in data
        .lines()
        .filter(|l| l.starts_with("rust\t") && l.contains("pubfn") && l.contains("<T:Float>"))
    {
        if signature.contains("batch") {
            continue;
        }
        let name = signature
            .split("pubfn")
            .nth(1)
            .unwrap()
            .split('<')
            .next()
            .unwrap();
        for precision in ["f32", "f64"] {
            assert!(
                counts.contains_key(&(name, precision)),
                "missing result pins: {name} {precision}"
            );
        }
    }
    for ((name, precision), inputs) in counts {
        assert!(
            inputs.len() >= 3,
            "{name} {precision}: fewer than three distinct points"
        );
    }
}

#[test]
fn pinned_results() {
    let data = include_str!("data/plain_api.txt");
    // In the repository the C header is read too. The crate package has no C header: the C lines
    // are then taken as present here (tests/repo_plain_api_docs.rs checks them in the gate).
    let current = if std::path::Path::new("capi/include/ricemath_stability.h").exists() {
        signatures()
    } else {
        let mut current = rust_signatures();
        current.extend(
            data.lines()
                .filter(|l| l.starts_with("c\t"))
                .map(str::to_string),
        );
        current
    };
    verify(data, &current);
}

#[test]
fn independent_fixture_replay() {
    for (name, method) in common::PLAN {
        common::replay::<f64, _>(name, method, |c| {
            plain_api_support::call(
                &c.function,
                &(0..c.arg_count()).map(|i| c.arg(i)).collect::<Vec<_>>(),
            )
        });
    }
}

// not here: error_kind: C only, it turns an error code into a number for C callers
// not here: error_kind_name: C only, it gives a text
// not here: note_text: C only, it gives a text
// not here: version: C only, it gives a text (the Rust constant is VERSION)
// not here: batch_kernel: gives a text, no argument
// not here: batch_force_scalar: its argument is a switch, not a number

/// All ricemath libraries use one version of `libm`: the same bits and one copy in a build.
#[test]
fn libm_version_is_exact() {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/Cargo.toml")).unwrap();
    // The file of the repository has `libm = "..."`; the packaged file has a `[dependencies.libm]` table.
    let start = text
        .find("\nlibm")
        .or_else(|| text.find("[dependencies.libm]"))
        .expect("Cargo.toml names libm");
    let rest = text.get(start + 1..).unwrap();
    let section = rest.split("\n[").next().unwrap();
    let line = if section.starts_with("libm") {
        section.lines().next().unwrap()
    } else {
        section
    };
    assert!(line.contains("\"=0.2.16\""), "libm is not pinned: {line}");
    assert!(!line.contains("force-soft-floats"), "{line}");
}
