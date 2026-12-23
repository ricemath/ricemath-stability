//! Plain API compatibility pins. Regenerate explicitly with:
//! `python3 tools/oracle/gen_plain_api.py` (the tests never write data).
mod common;
mod plain_api_support;

use plain_api_support::{bits, signatures};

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
fn pinned_signatures_and_results() {
    verify(include_str!("data/plain_api.txt"), &signatures());
}

#[test]
fn rejects_changed_signature_and_result_and_missing_function() {
    let data = include_str!("data/plain_api.txt");
    let current = signatures();
    let missing = current.iter().skip(1).cloned().collect::<Vec<_>>();
    assert!(std::panic::catch_unwind(|| verify(data, &missing)).is_err());
    let changed = data.replacen("rust\t", "rust\tchanged_", 1);
    assert!(std::panic::catch_unwind(|| verify(&changed, &current)).is_err());
    let line = data.lines().find(|l| l.starts_with("bits\t")).unwrap();
    let mut fields: Vec<_> = line.split('\t').collect();
    fields[4] = "0000000000000000";
    let changed = data.replace(line, &fields.join("\t"));
    assert!(std::panic::catch_unwind(|| verify(&changed, &current)).is_err());
    let mut added = current;
    added.push("rust\tfuture\tpubfnnew_function()".to_string());
    verify(data, &added);
}

fn verify_table(table: &str) {
    for signature in signatures() {
        let name = if signature.starts_with("c\t") {
            signature
                .split("rm_stability_")
                .nth(1)
                .unwrap()
                .split('(')
                .next()
                .map(|name| format!("rm_stability_{name}"))
        } else if signature.contains("pubfn") {
            signature
                .split("pubfn")
                .nth(1)
                .unwrap()
                .split(['<', '('])
                .next()
                .map(str::to_string)
        } else if signature.starts_with("rust\tfloat\tfn") {
            signature
                .split("\tfn")
                .nth(1)
                .unwrap()
                .split('(')
                .next()
                .map(|name| format!("Float::{name}"))
        } else {
            None
        };
        let Some(name) = name else {
            continue;
        };
        let row = table
            .lines()
            .find(|line| line.starts_with(&format!("| `{name}` |")))
            .unwrap_or_else(|| panic!("missing uncertainty row: {name}"));
        assert!(
            row.contains("| In scope |") || row.contains("| Not in scope:"),
            "missing scope/reason: {name}"
        );
    }
}

#[test]
fn uncertainty_table_covers_public_functions() {
    verify_table(&std::fs::read_to_string("docs/uncertainty-scope.md").unwrap());
}

#[test]
fn rejects_missing_scope_row_or_decision() {
    let table = std::fs::read_to_string("docs/uncertainty-scope.md").unwrap();
    let missing = table
        .lines()
        .filter(|line| !line.starts_with("| `euler_load` |"))
        .collect::<Vec<_>>()
        .join("\n");
    assert!(std::panic::catch_unwind(|| verify_table(&missing)).is_err());
    let missing = table.replace("| `euler_load` | In scope |", "| `euler_load` | Unknown |");
    assert!(std::panic::catch_unwind(|| verify_table(&missing)).is_err());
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
