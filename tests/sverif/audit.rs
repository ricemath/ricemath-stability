//! Contract and assertion audits for the forty APIs frozen by the independent checklist.
use super::{arguments, call, documented_functions, fresh_rows, inputs};
use ricemath_stability::{Error, Float};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

fn specs() -> Vec<String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    std::fs::read_dir(root.join("spec"))
        .unwrap()
        .map(|entry| std::fs::read_to_string(entry.unwrap().path()).unwrap())
        .filter(|text| text.contains("status: implemented"))
        .collect()
}

fn field<'a>(text: &'a str, key: &str) -> &'a str {
    text.lines()
        .find_map(|line| line.strip_prefix(&format!("{key}:")))
        .unwrap()
        .trim()
        .trim_matches('"')
}

#[test]
fn documentation_contracts() {
    let docs = documented_functions();
    let specs = specs();
    let names: BTreeSet<_> = fresh_rows("f64").map(|row| row[0]).collect();
    assert_eq!(names.len(), 40);
    for name in names {
        let spec = specs
            .iter()
            .find(|spec| {
                field(spec, "items")
                    .trim_matches(['[', ']'])
                    .split(',')
                    .any(|v| v.trim() == name)
            })
            .unwrap();
        let qualified = format!("{}::{name}", field(spec, "module"));
        let doc = &docs.iter().find(|(n, _)| *n == qualified).unwrap().1;
        let normalized = doc
            .replace("///", "")
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        assert!(normalized.contains("InvalidInput"), "{name}: input errors");
        assert!(normalized.contains("finite"), "{name}: finite domain");
        assert!(
            normalized.contains("dimensionless") || normalized.contains("units"),
            "{name}: units"
        );
        for arg in arguments(name) {
            assert!(doc.contains(arg), "{name}: missing input {arg}");
        }
        if name.contains("amplification") || name == "stability_functions" {
            let range = if name.contains("fixed") || name == "stability_functions" {
                "[0, 4)"
            } else {
                "[0, 1)"
            };
            assert!(normalized.contains(range), "{name}: {range}");
        }
        if [
            "euler_load_foundation",
            "plate_k_compression",
            "plate_k_biaxial",
            "plate_k_compression_clamped",
        ]
        .contains(&name)
        {
            assert!(
                normalized.contains("[k, m]") || normalized.contains("[P_cr, m]"),
                "{name}: result components"
            );
        }
    }
}

#[test]
fn citation_contracts() {
    for spec in specs() {
        let citations = spec
            .split("citations:\n")
            .nth(1)
            .unwrap()
            .split("validation:")
            .next()
            .unwrap();
        for citation in citations.split("  - source:").skip(1) {
            assert!(!citation.lines().next().unwrap().trim().is_empty());
            let locator = citation
                .lines()
                .find_map(|l| l.trim().strip_prefix("locator:"))
                .unwrap();
            let read = citation
                .lines()
                .find_map(|l| l.trim().strip_prefix("read:"))
                .unwrap()
                .trim();
            assert!(["none", "via", "direct"].contains(&read));
            assert!(!locator.trim().is_empty());
            if read == "none" {
                assert!(
                    locator.contains("missing") || locator.contains("values only"),
                    "unread locator: {locator}"
                );
            }
        }
    }
}

fn accepts<T: Float>(row: &[&str], result: &Result<Vec<T>, Error>) -> bool {
    let Ok(values) = result else {
        return false;
    };
    let index: usize = row[2].parse().unwrap();
    let Some(value) = values.get(index) else {
        return false;
    };
    let y = value.to_f64();
    let o: f64 = row[4].parse().unwrap();
    let k: f64 = row[6].parse().unwrap();
    let bound = k * T::EPSILON.to_f64() * o.abs();
    y.is_finite()
        && (y - o).abs() <= bound
        && (index == 0 || row[0] == "stability_functions" || y == o)
        && (row[5] == "-" || {
            let x: f64 = row[5].parse().unwrap();
            (y - x).abs() <= bound + (x - o).abs()
        })
}

fn mutation_audit<T: Float>(precision: &str) {
    let mut seen = BTreeSet::new();
    for row in fresh_rows(precision) {
        let args = inputs::<T>(&row);
        let result = call(row[0], &args);
        assert!(accepts::<T>(&row, &result), "{}", row.join("\t"));
        let values = result.unwrap();
        let index: usize = row[2].parse().unwrap();
        seen.insert((row[0], index));
        for wrong in [
            T::ZERO,
            T::from_f64(f64::NAN),
            -values[index],
            values[index] * T::TWO,
        ] {
            let mut mutated = values.clone();
            mutated[index] = wrong;
            assert!(
                !accepts::<T>(&row, &Ok(mutated)),
                "undetected {} component {index}",
                row[0]
            );
        }
        for wrong in [
            Error::NotFinite,
            Error::NotConverged { steps: 0 },
            Error::InvalidInput {
                name: "wrong",
                reason: "wrong",
            },
        ] {
            assert!(!accepts::<T>(&row, &Err(wrong)));
        }
        if index > 0 && row[0] != "stability_functions" {
            let mut mutated = values.clone();
            mutated[index] = mutated[index] + T::ONE;
            assert!(!accepts::<T>(&row, &Ok(mutated)), "wrong mode: {}", row[0]);
        }
    }
    assert_eq!(seen.len(), 45);
}

#[test]
fn wrong_results_are_rejected() {
    mutation_audit::<f64>("f64");
    mutation_audit::<f32>("f32");
}

#[test]
fn evidence_per_component() {
    for precision in ["f64", "f32"] {
        let mut seen: BTreeMap<_, BTreeSet<_>> = BTreeMap::new();
        for row in fresh_rows(precision) {
            seen.entry(row[0]).or_default().insert(row[2]);
        }
        assert_eq!(seen.len(), 40);
        for (name, indices) in seen {
            let count = if [
                "plate_k_compression",
                "plate_k_biaxial",
                "plate_k_compression_clamped",
                "euler_load_foundation",
                "stability_functions",
            ]
            .contains(&name)
            {
                2
            } else {
                1
            };
            assert_eq!(indices.len(), count, "{precision}: {name}");
        }
    }
}
