//! Contract and assertion audits for the forty APIs frozen by the independent checklist.
use super::{arguments, call, documented_functions, fresh_rows, inputs};
use ricemath_stability::{Error, Float};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

fn specs() -> Vec<String> {
    let bundled: Vec<String> = include_str!("generated/specs.yaml")
        .split("\n---\n")
        .skip(1)
        .map(str::to_string)
        .collect();
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    for current in std::fs::read_dir(root.join("spec"))
        .unwrap()
        .map(|entry| std::fs::read_to_string(entry.unwrap().path()).unwrap())
        .filter(|text| text.contains("status: implemented"))
    {
        assert!(
            bundled.contains(&current),
            "{}: regenerate tools/sverif/package_specs.py",
            field(&current, "name")
        );
    }
    bundled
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
        assert!(doc.contains("# References"), "{name}: citation section");
        assert!(
            doc.contains("locator missing") && doc.contains("not read"),
            "{name}: honest unread citation"
        );
        for fragment in contract_fragments(name) {
            assert!(
                normalized.contains(fragment),
                "{name}: missing contract {fragment}"
            );
        }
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

fn contract_fragments(name: &str) -> &[&str] {
    match name {
        "euler_load" => &[
            "modulus",
            "second moment",
            "effective length",
            "positive",
            "force",
        ],
        "euler_stress" => &["modulus", "slenderness", "positive", "stress"],
        "euler_slenderness" => &["modulus", "target", "positive", "dimensionless"],
        "euler_load_foundation" => &["nonnegative", "positive", "[P_cr, m]", "half-wave"],
        "stepped_column_factor" => &["fixed", "free", "positive", "dimensionless"],
        "johnson_transition" => &["yield stress", "modulus", "positive", "dimensionless"],
        "johnson_stress" | "rankine_stress" => &["yield", "modulus", "nonnegative", "stress units"],
        "tangent_modulus" => &[
            "greater than one",
            "nonnegative",
            "proof stress",
            "stress units",
        ],
        "tangent_modulus_stress" => &[
            "greater than one",
            "positive",
            "proof stress",
            "stress units",
        ],
        "k_braced" => &["end ratios", "positive", "(1/2, 1)", "dimensionless"],
        "k_sway" => &["end ratios", "positive", "greater than 1", "dimensionless"],
        "g_for_k_braced" => &[
            "(1/2, 1)",
            "greater than 0",
            "end restraint",
            "dimensionless",
        ],
        "g_for_k_sway" => &[
            "greater than 1",
            "greater than 0",
            "end restraint",
            "dimensionless",
        ],
        "stability_functions" => &["[s, s c]", "[4, 2]", "[0, 4)", "dimensionless"],
        "secant_max_stress" => &[
            "average stress",
            "nonnegative",
            "Euler",
            "eccentricity ratio",
        ],
        "secant_yield_stress" => &["average stress", "strictly positive", "excludes `ecc = 0`"],
        "secant_max_stress_unequal" => &[
            "sigma >= 0",
            "|ecc_a| <= ecc_b",
            "below Euler",
            "Stress units",
        ],
        "secant_yield_stress_unequal" => {
            &["positive", "|ecc_a| <= ecc_b", "ecc_b >= 0", "Euler stress"]
        }
        _ => mechanical_fragments(name),
    }
}

fn mechanical_fragments(name: &str) -> &[&str] {
    match name {
        "torsional_load" => &["shear modulus", "warping constant", "may be zero", "force"],
        "flexural_torsional_symmetric" => &["smaller root", "(0, 1]", "force units"],
        "flexural_torsional_load" => &["smallest root", "r0² > x0² + y0²", "signed", "force units"],
        "ltb_moment" | "ltb_length" => &[
            "warping constant",
            "torsion constant",
            "cw >= 0",
            "force times length",
        ],
        "ltb_moment_monosymmetric" => &[
            "larger flange",
            "nonnegative",
            "beta_x",
            "force times length",
        ],
        "plate_k_compression" => &[
            "alpha = a / b",
            "positive",
            "[k, m]",
            "tie",
            "dimensionless",
        ],
        "plate_k_biaxial" => &["at most 2", "transverse tension", "[k, m]", "tie"],
        "plate_critical_stress" => &["(-1, 0.5]", "Poisson", "thickness", "width", "stress units"],
        "plate_k_compression_clamped" => &[
            "clamped unloaded",
            "positive",
            "[k, m]",
            "ties",
            "dimensionless",
        ],
        "plate_k_compression_free_edge" => &[
            "[0, 1/2]",
            "positive",
            "Poisson",
            "dimensionless",
            "lowest root",
        ],
        "amplification_end_moments" => {
            &["[-1, 1]", "M_A / M_B", "interior maximum", "dimensionless"]
        }
        _ if name.contains("amplification") => &["[0,", "P / P_e", "dimensionless", "NotFinite"],
        _ => panic!("unaudited contract {name}"),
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
            assert_ne!(citation.lines().next().unwrap().trim(), "");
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
            assert_ne!(locator.trim(), "");
            if read == "none" {
                assert!(
                    locator.contains("missing") || locator.contains("values only"),
                    "unread locator: {locator}"
                );
            }
        }
    }
}

pub(super) fn accepts<T: Float>(row: &[&str], result: &Result<Vec<T>, Error>) -> bool {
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
        && (index == 0 || row[0] == "stability_functions" || y.to_bits() == o.to_bits())
        && (row[5] == "-" || {
            let x: f64 = row[5].parse().unwrap();
            (y - x).abs() <= bound + (x - o).abs()
        })
}

fn mutation_audit<T: Float>(precision: &str) {
    let mut seen = BTreeSet::new();
    let mut wrong_branches = BTreeSet::new();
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
        // Substituting the unamplified/identity branch must be rejected at a witness
        // for each API; valid identity-limit rows are intentionally retained.
        let mut identity = values.clone();
        identity[index] = T::ONE;
        if !accepts::<T>(&row, &Ok(identity)) {
            wrong_branches.insert(row[0]);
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
    assert_eq!(wrong_branches.len(), 40);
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

// PLAN D10 bounds come from oracle/mirror data, never results of the crate.
#[test]
fn fresh_tolerances_are_discriminating() {
    for precision in ["f64", "f32"] {
        let eps = if precision == "f32" {
            f64::from(f32::EPSILON)
        } else {
            f64::EPSILON
        };
        for row in fresh_rows(precision) {
            let k: f64 = row[6].parse().unwrap();
            assert!(k.is_finite() && k >= 16.0);
            // A bound admitting a zero or doubled result proves no relative accuracy.
            assert!(k * eps < 1.0, "{}: vacuous bound", row.join("\t"));
            if row[0].contains("amplification") {
                assert_eq!(k.log2().fract(), 0.0, "D10 power of two");
            }
        }
    }
}

fn output_properties<T: Float>(precision: &str) {
    for row in fresh_rows(precision) {
        let values = call(row[0], &inputs::<T>(&row)).unwrap();
        for (index, value) in values.iter().enumerate() {
            assert!(value.is_finite());
            if row[0] != "stability_functions" {
                assert!(*value > T::ZERO, "{}: positive output", row[0]);
                if index > 0 {
                    assert_eq!(value.to_f64().fract(), 0.0, "integer mode");
                }
            }
        }
    }
}

#[test]
fn component_properties_both_types() {
    output_properties::<f64>("f64");
    output_properties::<f32>("f32");
}

#[test]
fn independent_x_evidence_per_component() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    for precision in ["f64", "f32"] {
        let mut x_evidence = BTreeSet::new();
        for folder in ["tests/fixtures", "tests/data"] {
            for entry in std::fs::read_dir(root.join(folder)).unwrap() {
                let path = entry.unwrap().path();
                if path.extension().is_none_or(|ext| ext != "tsv")
                    || path.file_stem().unwrap().to_str().unwrap().contains("f32")
                        != (precision == "f32")
                {
                    continue;
                }
                for line in std::fs::read_to_string(path).unwrap().lines() {
                    let fields: Vec<_> = line.split('\t').collect();
                    if !line.starts_with('#')
                        && !line.starts_with("function\t")
                        && fields.len() == 10
                        && fields[5] == "-"
                        && fields[9] != "-"
                    {
                        x_evidence.insert((fields[0].to_string(), fields[4].to_string()));
                    }
                }
            }
        }
        for row in fresh_rows(precision) {
            if row[5] != "-" {
                x_evidence.insert((row[0].to_string(), row[2].to_string()));
            }
        }
        for row in fresh_rows(precision) {
            assert!(
                x_evidence.contains(&(row[0].to_string(), row[2].to_string())),
                "{precision}: {} component {} lacks X",
                row[0],
                row[2]
            );
        }
    }
}

fn invalid_result_audit<T: Float>(precision: &str) {
    let mut seen = BTreeSet::new();
    for row in fresh_rows(precision) {
        if !seen.insert(row[0]) {
            continue;
        }
        for (index, name) in arguments(row[0]).iter().enumerate() {
            let mut args = inputs::<T>(&row);
            args[index] = T::from_f64(f64::NAN);
            let matches = |result: &Result<Vec<T>, Error>| matches!(result, Err(Error::InvalidInput { name: actual, .. }) if actual == name);
            assert!(matches(&call(row[0], &args)), "{} argument {name}", row[0]);
            for wrong in [
                Ok(vec![T::ONE]),
                Err(Error::NotFinite),
                Err(Error::NotConverged { steps: 0 }),
                Err(Error::InvalidInput {
                    name: "wrong",
                    reason: "must be finite",
                }),
            ] {
                assert!(!matches(&wrong), "{}: wrong error accepted", row[0]);
            }
        }
    }
    assert_eq!(seen.len(), 40);
}

#[test]
fn wrong_error_kinds_and_arguments_are_rejected() {
    invalid_result_audit::<f64>("f64");
    invalid_result_audit::<f32>("f32");
}

#[test]
fn evidence_matches_frozen_spec_signatures() {
    let mut declared = BTreeSet::new();
    for spec in specs() {
        for name in field(&spec, "items")
            .trim_matches(['[', ']'])
            .split(',')
            .map(str::trim)
        {
            let signature = format!("pub fn {name}<T: Float>");
            if !spec.contains(&signature) || name.ends_with("_u") || name.ends_with("_propagate") {
                continue;
            }
            declared.insert(name.to_string());
        }
    }
    for precision in ["f64", "f32"] {
        let present: BTreeSet<_> = fresh_rows(precision)
            .map(|row| row[0].to_string())
            .collect();
        assert_eq!(present, declared, "{precision}: implemented plain specs");
    }
}

#[test]
fn fresh_bounds_follow_fixture_policy() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    for precision in ["f64", "f32"] {
        let mut factors: BTreeMap<String, f64> = BTreeMap::new();
        for folder in ["tests/fixtures", "tests/data"] {
            for entry in std::fs::read_dir(root.join(folder)).unwrap() {
                let path = entry.unwrap().path();
                if path.extension().is_none_or(|ext| ext != "tsv")
                    || path.file_stem().unwrap().to_str().unwrap().contains("f32")
                        != (precision == "f32")
                {
                    continue;
                }
                for line in std::fs::read_to_string(path).unwrap().lines() {
                    let fields: Vec<_> = line.split('\t').collect();
                    if line.starts_with('#') || fields.len() != 10 || fields[5] != "-" {
                        continue;
                    }
                    let k: f64 = fields[8].parse().unwrap();
                    let factor = factors.entry(fields[0].to_string()).or_insert(16.0);
                    *factor = factor.max(k);
                }
            }
        }
        for row in fresh_rows(precision).filter(|row| !row[0].contains("amplification")) {
            let mut expected = factors[row[0]];
            if row[0] == "g_for_k_sway" {
                let k: f64 = row[3].split(',').next().unwrap().parse().unwrap();
                // Subtracting one loses relative precision in proportion to 1/|K-1|.
                expected *= (1.0 / (k - 1.0).abs()).max(1.0);
            }
            let actual: f64 = row[6].parse().unwrap();
            assert_eq!(actual.to_bits(), expected.to_bits(), "{}", row.join("\t"));
        }
    }
}

#[test]
fn assertion_inventory_rejects_mismatched_keys() {
    let source = [(
        "tests/example.rs",
        "fn sample() { assert!(true); assert_eq!(1, 1); }",
    )];
    let row = |n| format!("tests/example.rs\tsample\t{n}\tnot numeric\t\t\t\n");
    assert!(check_assertion_inventory(&source, &(row(1) + &row(2))).is_ok());
    for tsv in [
        row(1),
        row(1) + &row(2) + &row(3),
        row(1) + &row(1),
        row(1) + &row(3),
        row(1) + &row(2).replace("sample", "displaced"),
        row(1) + &row(0),
    ] {
        let error = check_assertion_inventory(&source, &tsv).unwrap_err();
        for fragment in [
            "docs/sverif/assertion_bounds.tsv",
            "tests/example.rs",
            "line",
        ] {
            assert!(error.contains(fragment), "{error}");
        }
        assert!(error.contains("add") || error.contains("remove"), "{error}");
    }
}

#[test]
fn assertion_inventory_requires_numeric_evidence() {
    let source = [("tests/example.rs", "fn sample() { assert!(true); }")];
    for kind in [
        "data row bound",
        "property",
        "root residual",
        "truncation",
        "exact",
    ] {
        let complete = [
            "tests/example.rs",
            "sample",
            "1",
            kind,
            "0",
            "0",
            "derivation",
        ];
        assert!(check_assertion_inventory(&source, &complete.join("\t")).is_ok());
        for empty in 4..7 {
            let mut fields = complete;
            fields[empty] = "  ";
            let error = check_assertion_inventory(&source, &fields.join("\t")).unwrap_err();
            assert!(error.contains("numeric"), "{error}");
            assert!(error.contains("add"), "{error}");
        }
    }
    assert!(
        check_assertion_inventory(&source, "tests/example.rs\tsample\t1\tnot numeric\t\t\t")
            .is_ok()
    );
}

const ASSERTION_LIST: &str = "docs/sverif/assertion_bounds.tsv";
const VALIDATION_SUITES: [(&str, &str); 18] = [
    ("tests/euler.rs", include_str!("../euler.rs")),
    ("tests/secant.rs", include_str!("../secant.rs")),
    ("tests/johnson.rs", include_str!("../johnson.rs")),
    ("tests/alignment.rs", include_str!("../alignment.rs")),
    (
        "tests/alignment_inverse.rs",
        include_str!("../alignment_inverse.rs"),
    ),
    ("tests/torsional.rs", include_str!("../torsional.rs")),
    ("tests/ltb.rs", include_str!("../ltb.rs")),
    ("tests/plate.rs", include_str!("../plate.rs")),
    ("tests/beamcolumn.rs", include_str!("../beamcolumn.rs")),
    ("tests/foundation.rs", include_str!("../foundation.rs")),
    (
        "tests/stepped_column.rs",
        include_str!("../stepped_column.rs"),
    ),
    (
        "tests/secant_unequal.rs",
        include_str!("../secant_unequal.rs"),
    ),
    (
        "tests/beamcolumn_fixed.rs",
        include_str!("../beamcolumn_fixed.rs"),
    ),
    (
        "tests/beamcolumn_deflection.rs",
        include_str!("../beamcolumn_deflection.rs"),
    ),
    (
        "tests/tangent_modulus.rs",
        include_str!("../tangent_modulus.rs"),
    ),
    ("tests/ltb_mono.rs", include_str!("../ltb_mono.rs")),
    (
        "tests/plate_clamped.rs",
        include_str!("../plate_clamped.rs"),
    ),
    ("tests/plate_free.rs", include_str!("../plate_free.rs")),
];

type AssertionKey = (String, String, usize);

fn skip_raw_literal(chars: &mut core::iter::Peekable<core::str::Chars<'_>>) {
    let mut hashes = 0;
    while chars.peek() == Some(&'#') {
        chars.next();
        hashes += 1;
    }
    if chars.next() != Some('"') {
        return;
    }
    while let Some(ch) = chars.next() {
        if ch == '"' {
            let mut tail = chars.clone();
            if (0..hashes).all(|_| tail.next() == Some('#')) {
                *chars = tail;
                break;
            }
        }
    }
}

// An apostrophe can introduce a lifetime; only consume a complete character literal.
fn skip_character_literal(chars: &mut core::iter::Peekable<core::str::Chars<'_>>) -> bool {
    let mut tail = chars.clone();
    if tail.next() == Some('\\') {
        while let Some(ch) = tail.next() {
            if ch == '\'' {
                *chars = tail;
                return true;
            }
        }
    } else if tail.next() == Some('\'') {
        *chars = tail;
        return true;
    }
    false
}

// Ignore comments and literals before recognizing Rust identifiers and punctuation.
// Retain literal tokens so adjacent source tokens never merge across a literal.
fn rust_tokens(text: &str) -> Vec<String> {
    let mut chars = text.chars().peekable();
    let mut tokens = Vec::new();
    while let Some(c) = chars.next() {
        if c.is_whitespace() {
            continue;
        }
        if c == '/' && chars.peek() == Some(&'/') {
            chars.by_ref().take_while(|ch| *ch != '\n').for_each(drop);
        } else if c == '/' && chars.peek() == Some(&'*') {
            chars.next();
            let mut depth = 1;
            while let Some(ch) = chars.next() {
                if ch == '/' && chars.peek() == Some(&'*') {
                    chars.next();
                    depth += 1;
                } else if ch == '*' && chars.peek() == Some(&'/') {
                    chars.next();
                    depth -= 1;
                    if depth == 0 {
                        break;
                    }
                }
            }
        } else if c == 'r' && matches!(chars.peek(), Some('"' | '#')) {
            skip_raw_literal(&mut chars);
            tokens.push("literal".to_owned());
        } else if c == '\'' && skip_character_literal(&mut chars) {
            tokens.push("literal".to_owned());
        } else if c == '"' {
            while let Some(ch) = chars.next() {
                if ch == '\\' {
                    chars.next();
                } else if ch == '"' {
                    break;
                }
            }
            tokens.push("literal".to_owned());
        } else if c.is_alphanumeric() || c == '_' {
            let mut token = c.to_string();
            while chars
                .peek()
                .is_some_and(|ch| ch.is_alphanumeric() || *ch == '_')
            {
                token.push(chars.next().unwrap());
            }
            tokens.push(token);
        } else {
            tokens.push(c.to_string());
        }
    }
    tokens
}

fn assertion_sites(sources: &[(&str, &str)]) -> BTreeMap<AssertionKey, Vec<String>> {
    let mut keys = BTreeMap::new();
    for (file, source) in sources {
        let tokens = rust_tokens(source);
        let mut function = String::new();
        let mut ordinal = 0;
        for (index, token) in tokens.iter().enumerate() {
            if token == "fn"
                && tokens
                    .get(index + 1)
                    .is_some_and(|name| name.starts_with(|c: char| c.is_alphabetic() || c == '_'))
            {
                function = tokens.get(index + 1).unwrap().clone();
                ordinal = 0;
            }
            if [
                "assert",
                "assert_eq",
                "assert_ne",
                "debug_assert",
                "debug_assert_eq",
                "debug_assert_ne",
            ]
            .contains(&token.as_str())
                && tokens.get(index + 1).is_some_and(|next| next == "!")
            {
                ordinal += 1;
                let body = tokens.iter().skip(index + 3);
                let mut depth = 1;
                let mut arguments = Vec::new();
                for token in body {
                    if ["(", "[", "{"].contains(&token.as_str()) {
                        depth += 1;
                    } else if [")", "]", "}"].contains(&token.as_str()) {
                        depth -= 1;
                    }
                    if depth == 0 {
                        break;
                    }
                    arguments.push(token.clone());
                }
                keys.insert(((*file).to_owned(), function.clone(), ordinal), arguments);
            }
        }
    }
    keys
}

fn assertion_keys(sources: &[(&str, &str)]) -> BTreeSet<AssertionKey> {
    assertion_sites(sources).into_keys().collect()
}

fn inventory_error(file: &str, function: &str, ordinal: usize, problem: &str) -> String {
    format!(
        "{ASSERTION_LIST}: {file}:{function}:{ordinal}: {problem}; add the missing/complete line or remove the extra/duplicate line"
    )
}

fn check_assertion_inventory(sources: &[(&str, &str)], tsv: &str) -> Result<(), String> {
    let expected = assertion_keys(sources);
    let mut seen = BTreeSet::new();
    for line in tsv.lines() {
        let columns: Vec<_> = line.split('\t').collect();
        let file = columns.first().copied().unwrap_or("missing file");
        let function = columns.get(1).copied().unwrap_or("missing function");
        let ordinal = columns
            .get(2)
            .and_then(|s| s.parse::<usize>().ok())
            .unwrap_or(0);
        let error = |problem| inventory_error(file, function, ordinal, problem);
        if columns.len() != 7 || ordinal == 0 {
            return Err(error("expected seven fields and a positive ordinal"));
        }
        let key = (file.to_owned(), function.to_owned(), ordinal);
        if !expected.contains(&key) || !seen.insert(key) {
            return Err(error("unmatched or duplicate assertion key"));
        }
        let kind = columns.get(3).unwrap().trim();
        if ![
            "data row bound",
            "property",
            "root residual",
            "truncation",
            "exact",
            "not numeric",
        ]
        .contains(&kind)
        {
            return Err(error("unknown assertion kind"));
        }
        if kind != "not numeric" && columns.iter().skip(4).any(|s| s.trim().is_empty()) {
            return Err(error(
                "numeric test bound, permitted bound and origin must be nonempty",
            ));
        }
    }
    if let Some((file, function, ordinal)) = expected.difference(&seen).next() {
        return Err(inventory_error(
            file,
            function,
            *ordinal,
            "missing assertion key",
        ));
    }
    Ok(())
}

fn combined_inventory() -> String {
    [
        include_str!("generated/assertion_bounds.tsv"),
        include_str!("generated/assertion_bounds_remaining.tsv"),
    ]
    .concat()
}

#[test]
fn assertion_inventory_covers_all_eighteen_suites() {
    let bundled = combined_inventory();
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    // The published package carries evidence copies; a checkout audits its public list.
    let inventory = if root.join("tools/sverif/assertion_bounds.py").exists() {
        std::fs::read_to_string(root.join(ASSERTION_LIST)).unwrap()
    } else {
        bundled.clone()
    };
    assert_eq!(
        check_assertion_inventory(&VALIDATION_SUITES, &inventory),
        Ok(())
    );
    assert_eq!(
        inventory, bundled,
        "{ASSERTION_LIST}: regenerate tools/sverif/assertion_bounds.py"
    );
}

#[test]
fn assertion_scanner_ignores_comments_and_literals() {
    let source = r####"
        // fn false_name() { assert!(false); }
        /* outer /* assert_eq!(0, 1); */ fn ignored() {} */
        fn first<T>() { let callbacks: [fn(T); 0] = []; let s = "fn bad() { assert!(false); }";
            let raw = r###"fn also_bad() { assert!(false) }"###;
            assert! { true }; assert_eq!("}", "}"); }
        fn second<'a>() { let _: &'a str; let quote = '\"'; let brace = '{'; assert_ne!(1, 2); }
    "####;
    assert_eq!(
        assertion_keys(&[("test", source)]),
        BTreeSet::from([
            ("test".into(), "first".into(), 1),
            ("test".into(), "first".into(), 2),
            ("test".into(), "second".into(), 1),
        ])
    );
}

fn evidence_key(columns: &[&str]) -> String {
    format!(
        "{}:{}:{}",
        columns[0]
            .trim_start_matches("tests/")
            .trim_end_matches(".rs"),
        columns[1],
        columns[2]
    )
}

fn check_bound_derivations(tsv: &str, markdown: &str, followups: &str) -> Result<(), String> {
    for line in tsv.lines() {
        let columns: Vec<_> = line.split('\t').collect();
        if !["property", "root residual", "truncation"].contains(&columns[3]) {
            continue;
        }
        let key = evidence_key(&columns);
        let fail = |problem| {
            format!(
                "docs/sverif/assertion_bounds.md: {key}: {problem}; add or repair the keyed derivation and F4-T line"
            )
        };
        let heading = format!("## {key}\n");
        if markdown.matches(&heading).count() != 1 {
            return Err(fail("expected exactly one derivation"));
        }
        let section = markdown
            .split_once(&heading)
            .unwrap()
            .1
            .split("\n## ")
            .next()
            .unwrap();
        for label in [
            "Kind",
            "Statement",
            "Bound in the test",
            "Estimate",
            "Result",
        ] {
            let prefix = format!("- {label}: ");
            if section
                .lines()
                .filter(|l| {
                    l.strip_prefix(&prefix)
                        .is_some_and(|s| !s.trim().is_empty())
                })
                .count()
                != 1
            {
                return Err(fail("missing statement, bound, estimate or result"));
            }
        }
        if !section
            .lines()
            .any(|l| l == format!("- Bound in the test: `{}`", columns[4]))
        {
            return Err(fail("derivation and inventory test bounds differ"));
        }
        let result = section
            .lines()
            .find_map(|l| l.strip_prefix("- Result: "))
            .unwrap();
        if result == "no estimate found" {
            if columns[5] != result || !followups.contains(&format!("`{key}`")) {
                return Err(fail("missing estimate must remain by key in F4-T"));
            }
        } else if result == "as tight as the estimate" {
            if columns[5] == "no estimate found" {
                return Err(fail("unsupported permitted bound"));
            }
        } else if let Some(factor) = result.strip_prefix("wider than the estimate by the factor ") {
            if factor.parse::<f64>().is_err()
                || !followups.contains(&format!("`{key}`"))
                || !followups.contains("permitted-bound units")
            {
                return Err(fail(
                    "wider bound needs a numerical factor and a measured F4-T finding",
                ));
            }
        } else {
            return Err(fail("unknown review result"));
        }
    }
    Ok(())
}

fn combined_derivations() -> String {
    [
        include_str!("generated/assertion_bounds.md"),
        include_str!("generated/assertion_bounds_remaining.md"),
    ]
    .concat()
}

#[test]
fn assertion_derivations_cover_combined_inventory() {
    assert_eq!(
        check_bound_derivations(
            &combined_inventory(),
            &combined_derivations(),
            include_str!("generated/assertion_bounds_followups.md")
        ),
        Ok(())
    );
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if root.join("tools/sverif/assertion_bounds.py").exists() {
        let markdown =
            std::fs::read_to_string(root.join("docs/sverif/assertion_bounds.md")).unwrap();
        let followups = std::fs::read_to_string(root.join("docs/sverif/followups.md")).unwrap();
        let f4t = followups
            .split("## F4-T")
            .nth(1)
            .unwrap()
            .split("\n## ")
            .next()
            .unwrap();
        assert_eq!(
            check_bound_derivations(&combined_inventory(), &markdown, f4t),
            Ok(())
        );
        assert_eq!(
            format!("## F4-T{f4t}"),
            include_str!("generated/assertion_bounds_followups.md")
        );
    }
}

#[test]
fn assertion_derivations_reject_incomplete_or_untracked_reviews() {
    let tsv = "tests/example.rs\tsample\t1\tproperty\t<= 4 eps\tno estimate found\torigin";
    let markdown = "## example:sample:1\n\n- Kind: property\n- Statement: x=y\n- Bound in the test: `<= 4 eps`\n- Estimate: No caller-type enclosure found.\n- Result: no estimate found\n";
    let followups = "`example:sample:1`";
    assert!(check_bound_derivations(tsv, markdown, followups).is_ok());
    assert!(check_bound_derivations(tsv, markdown, "").is_err());
    for label in [
        "Kind",
        "Statement",
        "Bound in the test",
        "Estimate",
        "Result",
    ] {
        let incomplete = markdown
            .lines()
            .filter(|line| !line.starts_with(&format!("- {label}:")))
            .collect::<Vec<_>>()
            .join("\n");
        assert!(check_bound_derivations(tsv, &incomplete, followups).is_err());
    }
    for malformed in [
        String::new(),
        markdown.repeat(2),
        markdown.replace("no estimate found\n", "passed\n"),
    ] {
        assert!(check_bound_derivations(tsv, &malformed, followups).is_err());
    }
}

fn check_recorded_test_bounds(sources: &[(&str, &str)], tsv: &str) -> Result<(), String> {
    let sites = assertion_sites(sources);
    for line in tsv.lines() {
        let columns: Vec<_> = line.split('\t').collect();
        let key = (
            columns[0].to_owned(),
            columns[1].to_owned(),
            columns[2].parse().unwrap(),
        );
        let Some(actual) = sites.get(&key) else {
            return Err(inventory_error(
                &key.0,
                &key.1,
                key.2,
                "missing source assertion",
            ));
        };
        let recorded = rust_tokens(columns[4]);
        let mut depth = 0;
        let diagnostic = actual
            .iter()
            .position(|token| {
                match token.as_str() {
                    "(" | "[" | "{" => depth += 1,
                    ")" | "]" | "}" => depth -= 1,
                    _ => {}
                }
                token == "," && depth == 0
            })
            .unwrap_or(actual.len());
        if recorded.is_empty()
            || !(actual.ends_with(&recorded) || actual[..diagnostic].ends_with(&recorded))
        {
            return Err(inventory_error(
                &key.0,
                &key.1,
                key.2,
                "test bound differs from source assertion",
            ));
        }
    }
    Ok(())
}

#[test]
fn assertion_test_bounds_match_source() {
    assert_eq!(
        check_recorded_test_bounds(&VALIDATION_SUITES, &combined_inventory()),
        Ok(())
    );
    let tsv = "tests/example.rs\tsample\t1\tproperty\t<= 4.0 * eps\t4 eps\torigin";
    for changed in ["8.0", "40.0", "4.0 * eps * 2.0 / eps"] {
        let source = format!("fn sample() {{ assert!((x-y).abs() <= {changed} * eps); }}");
        assert!(check_recorded_test_bounds(&[("tests/example.rs", &source)], tsv).is_err());
    }
    assert!(
        check_recorded_test_bounds(
            &[(
                "tests/example.rs",
                "fn sample() { assert!((x-y).abs() <= 4.0 * eps); }"
            )],
            tsv
        )
        .is_ok()
    );
}

#[test]
fn supported_property_bounds_are_no_wider_than_permitted() {
    let inventory = combined_inventory();
    for line in inventory.lines() {
        let columns: Vec<_> = line.split('\t').collect();
        if !["property", "root residual", "truncation"].contains(&columns[3])
            || columns[5] == "no estimate found"
        {
            continue;
        }
        // These are the complete independently supported envelopes from the two reviews.
        // Bind each to its source predicate; unknown envelopes require an explicit new review.
        let tokens = rust_tokens(columns[4]);
        assert!(
            ["0", "16 eps * simple"].contains(&columns[5]),
            "{}: review the supported envelope",
            evidence_key(&columns)
        );
        match columns[5] {
            "0" if columns[0] == "tests/plate_clamped.rs" => {
                assert_eq!(columns[1..3], ["properties", "4"]);
                assert_eq!(
                    tokens,
                    rust_tokens(
                        "m >= T::ONE && m.floor().to_f64().to_bits() == m.to_f64().to_bits()"
                    )
                );
            }
            "0" => assert_eq!(tokens, rust_tokens("<= 0.0"), "{}", evidence_key(&columns)),
            "16 eps * simple" => {
                assert_eq!(
                    tokens,
                    rust_tokens(
                        "(v * v - simple).abs() <= T::from_f64(16.0) * T::EPSILON * simple"
                    )
                );
            }
            _ => {}
        }
    }
}
