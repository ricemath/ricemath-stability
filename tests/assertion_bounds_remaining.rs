//! F4-T, remaining nine suites: the assertion bound records are complete, traceable and reviewed.
//! Given/When/Then tests use bundled review documents and the packaged suite sources.

use std::collections::BTreeMap;

// Sources are compiled into this test so missing package inputs fail at build time.
const SUITES: [(&str, &str); 9] = [
    ("tests/foundation.rs", include_str!("foundation.rs")),
    ("tests/stepped_column.rs", include_str!("stepped_column.rs")),
    ("tests/secant_unequal.rs", include_str!("secant_unequal.rs")),
    ("tests/beamcolumn_fixed.rs", include_str!("beamcolumn_fixed.rs")),
    ("tests/beamcolumn_deflection.rs", include_str!("beamcolumn_deflection.rs")),
    ("tests/tangent_modulus.rs", include_str!("tangent_modulus.rs")),
    ("tests/ltb_mono.rs", include_str!("ltb_mono.rs")),
    ("tests/plate_clamped.rs", include_str!("plate_clamped.rs")),
    ("tests/plate_free.rs", include_str!("plate_free.rs")),
];
const RECORDS: &str = include_str!("sverif/generated/assertion_bounds_remaining.tsv");
const REVIEW: &str = include_str!("sverif/generated/assertion_bounds_remaining.md");
const FOLLOWUPS: &str = include_str!("sverif/generated/assertion_bounds_followups.md");
const SPECS: &str = include_str!("sverif/generated/specs.yaml");
const KINDS: [&str; 6] = [
    "data row bound",
    "property",
    "root residual",
    "truncation",
    "exact",
    "not numeric",
];
const NONE: &str = "no estimate found";

/// `(function, ordinal, macro body)` of every `assert!`, `assert_eq!` and `assert_ne!`.
fn macros(text: &str) -> Vec<(String, usize, String)> {
    let bytes = text.as_bytes();
    let mut out = Vec::new();
    let mut func = String::new();
    let mut n = 0;
    let mut i = 0;
    while i < bytes.len() {
        let rest = &text[i..];
        let word_start = i == 0 || !(bytes[i - 1].is_ascii_alphanumeric() || bytes[i - 1] == b'_');
        if word_start && rest.starts_with("fn ") {
            func = rest[3..]
                .chars()
                .take_while(|c| c.is_alphanumeric() || *c == '_')
                .collect();
            n = 0;
        }
        let head = ["assert_eq!(", "assert_ne!(", "assert!("]
            .iter()
            .find(|h| rest.starts_with(**h));
        if let (true, Some(h)) = (word_start, head) {
            let start = i + h.len();
            let mut depth = 1;
            let mut j = start;
            while depth > 0 {
                match bytes[j] {
                    b'(' => depth += 1,
                    b')' => depth -= 1,
                    _ => {}
                }
                j += 1;
            }
            n += 1;
            let body = text[start..j - 1].split_whitespace().collect::<Vec<_>>();
            out.push((func.clone(), n, body.join(" ")));
            i = j;
            continue;
        }
        i += 1;
    }
    out
}

type Record = Vec<String>;

fn records() -> Vec<Record> {
    RECORDS
        .lines()
        .map(|l| l.split('\t').map(str::to_owned).collect())
        .collect()
}

/// Given the nine suites, when macros are enumerated, then the list has one record per macro.
#[test]
fn remaining_nine_suites_have_complete_records() {
    let recs = records();
    let mut by_key: BTreeMap<(String, String, usize), &Record> = BTreeMap::new();
    for r in &recs {
        assert_eq!(r.len(), 7, "{r:?}");
        assert!(r.iter().all(|f| !f.is_empty()), "{r:?}");
        assert!(KINDS.contains(&r[3].as_str()), "{r:?}");
        let key = (r[0].clone(), r[1].clone(), r[2].parse().unwrap());
        assert!(by_key.insert(key, r).is_none(), "duplicate {r:?}");
    }
    let mut total = 0;
    for (path, source) in SUITES {
        for (f, n, body) in macros(source) {
            total += 1;
            let r = by_key
                .get(&(path.to_owned(), f.clone(), n))
                .unwrap_or_else(|| panic!("no record {path} {f} {n}"));
            if body.contains("matches!(") || body.contains(".rows") || body.contains("fields.len()")
            {
                assert_eq!(r[3], "not numeric", "{path} {f} {n}");
            }
            if body.contains("to_bits") {
                assert_eq!(r[3], "exact", "{path} {f} {n}");
            }
        }
    }
    assert_eq!(total, recs.len());
}

/// Given the records, when bounds are checked, then the recorded bound is in the assertion
/// and the permitted bound has an origin.
#[test]
fn remaining_nine_suites_have_traceable_bounds() {
    let mut text = BTreeMap::new();
    for r in records() {
        let all = text.entry(r[0].clone()).or_insert_with(|| {
            let (_, source) = SUITES.iter().find(|(path, _)| *path == r[0]).unwrap();
            macros(source)
        });
        let n: usize = r[2].parse().unwrap();
        let (_, _, body) = all.iter().find(|(f, k, _)| *f == r[1] && *k == n).unwrap();
        assert!(
            body.contains(r[4].as_str()),
            "{} {} {n}: {}",
            r[0],
            r[1],
            r[4]
        );
        if r[5] == NONE {
            assert!(r[6].starts_with("none found;"), "{r:?}");
        } else if r[3] != "not numeric" {
            assert!(
                r[6].starts_with("spec/")
                    || r[6].starts_with("derivation ")
                    || r[6].starts_with("k column of tests/data/")
                    || r[6].starts_with("header of tests/data/"),
                "{r:?}"
            );
            if let Some(spec) = r[6].strip_prefix("spec/") {
                let name = spec.split(' ').next().unwrap();
                let module = name.strip_suffix(".yaml").unwrap();
                let contract = SPECS
                    .split("\n---\n")
                    .find(|spec| spec.lines().any(|line| line == format!("name: {module}")))
                    .unwrap_or_else(|| panic!("missing bundled spec {name}"));
                assert!(contract.contains("validation:"));
            }
        }
    }
}

/// Given each property, root residual and truncation assertion, when the review is read,
/// then it has one result, and each missing estimate has a keyed F4-T entry.
#[test]
fn remaining_nine_suites_have_reviewed_estimates() {
    let doc = REVIEW;
    let follow = FOLLOWUPS;
    let (_, f4t) = follow.split_once("## F4-T").unwrap();
    let f4t = f4t.split("\n## ").next().unwrap();
    let mut reviewed = 0;
    for r in records() {
        if !["property", "root residual", "truncation"].contains(&r[3].as_str()) {
            continue;
        }
        reviewed += 1;
        let key = format!("{}:{}:{}", &r[0][6..r[0].len() - 3], r[1], r[2]);
        let section = doc
            .split("\n## ")
            .find(|s| s.starts_with(&format!("{key}\n")) || s.starts_with(&format!("## {key}\n")))
            .unwrap_or_else(|| panic!("no section {key}"));
        let results = section
            .lines()
            .filter(|l| l.starts_with("- Result: "))
            .collect::<Vec<_>>();
        assert_eq!(results.len(), 1, "{key}");
        assert!(section.contains("- Statement: ") && section.contains("- Estimate: "));
        let res = results[0].trim_start_matches("- Result: ");
        assert!(
            res == NONE
                || res == "as tight as the estimate"
                || res.starts_with("wider than the estimate by the factor "),
            "{key}: {res}"
        );
        assert_eq!(res == NONE, r[5] == NONE, "{key}");
        if res == NONE {
            assert!(f4t.contains(&format!("`{key}`")), "{key} not in F4-T");
        }
    }
    assert!(reviewed > 20);
}

/// Given a tightened bound, when the suites run, then the bound at the permitted limit holds;
/// the tightened bounds are recorded as the test has them.
#[test]
fn remaining_nine_suites_resolve_excess_tolerances() {
    let recs = records();
    for (suite, func, n) in [
        ("plate_clamped", "properties", "3"),
    ] {
        let r = recs
            .iter()
            .find(|r| r[0] == format!("tests/{suite}.rs") && r[1] == func && r[2] == n)
            .unwrap();
        assert!(r[4].contains("<= T::from_f64(16.0) * T::EPSILON * simple"));
        assert_eq!(r[5], "16 eps * simple");
    }
}

/// Given the changed records, when they are read, then they hold no placeholder.
#[test]
fn remaining_review_preserves_project_safeguards() {
    for r in records() {
        assert!(!r.iter().any(|f| f.contains("TODO") || f.contains("TBD")));
    }
}
