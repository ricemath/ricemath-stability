//! Plain API compatibility pins. Regenerate explicitly with:
//! `python3 tools/oracle/gen_plain_api.py` (the tests never write data).
mod common;
mod plain_api_support;

use plain_api_support::bits;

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
    // The signature lines need the C header, which is not in the package: they are checked by
    // tests/repo_plain_api_docs.rs. Here every signature line is taken as present.
    let current: Vec<String> = data
        .lines()
        .filter(|l| l.starts_with("rust\t") || l.starts_with("c\t"))
        .map(str::to_string)
        .collect();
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
