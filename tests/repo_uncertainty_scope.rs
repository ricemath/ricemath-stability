//! Repository test: the uncertainty scope table in docs/ covers every public function. Not in the crate package.
#![cfg(test)]
mod plain_api_support;

use plain_api_support::signatures;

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
