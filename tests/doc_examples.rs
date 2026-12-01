//! Executable README examples and checks that its function index covers root exports.

mod common;

use common::Case;
use ricemath_stability::{Error, Float};

fn replay_load<T: Float>(c: &Case) -> Result<Vec<T>, Error> {
    Ok(vec![ricemath_stability::euler_load(
        c.arg(0),
        c.arg(1),
        c.arg(2),
    )?])
}

#[test]
fn readme_quick_start_block_1() -> Result<(), Error> {
    use ricemath_stability::{euler_load, k_braced};
    // Use N and mm throughout: modulus in N/mm², second moment in mm⁴.
    let e = 200_000.0_f64;
    let i = 1.0e6;
    let length = 3000.0;
    let pinned = euler_load(e, i, length)?;
    let k = k_braced(1.0_f64, 1.0)?;
    let braced = euler_load(e, i, k * length)?;
    assert!(pinned > 0.0 && braced > pinned); // Both loads are in N.
    Ok::<(), ricemath_stability::Error>(())
}

#[test]
fn readme_index_covers_root_functions() -> Result<(), Box<dyn std::error::Error>> {
    // Given the crate root, when its function re-exports are read, then each has an index row.
    let root = include_str!("../src/lib.rs");
    let readme = include_str!("../README.md");
    let (_, exports) = root
        .split_once("// Root-level re-exports")
        .ok_or("missing exports")?;
    let (exports, _) = exports
        .split_once("/// The crate version")
        .ok_or("missing version")?;
    for statement in exports.split(';').filter(|s| s.contains("pub use")) {
        let (_, names) = statement.split_once('{').ok_or("missing export group")?;
        for name in names.trim_end().trim_end_matches('}').split(',') {
            let name = name.trim();
            if !name.is_empty() {
                assert!(readme.contains(&format!("| `{name}` |")), "missing {name}");
            }
        }
    }
    Ok(())
}

#[test]
fn readme_sections_and_example_match() -> Result<(), Box<dyn std::error::Error>> {
    // Given the README, when read in order, then its sections and runnable block are present.
    let readme = include_str!("../README.md");
    let mut remainder = readme;
    for heading in [
        "## What you can compute",
        "## Install and compute an Euler buckling load",
        "## Find a function",
        "## Handle errors and choose a float type",
        "## Check accuracy and validation",
        "## Citations and licence",
    ] {
        let (_, tail) = remainder.split_once(heading).ok_or(heading)?;
        remainder = tail;
    }
    let blocks: Vec<_> = readme.split("```rust\n").skip(1).collect();
    assert_eq!(blocks.len(), 1);
    for block in blocks {
        let (body, _) = block.split_once("```").ok_or("unclosed block")?;
        assert_eq!(body.lines().count(), 10);
        for line in body.lines() {
            assert!(
                include_str!("doc_examples.rs")
                    .lines()
                    .any(|test_line| { test_line.trim() == line.trim() }),
                "example line missing from test: {line}"
            );
        }
    }
    Ok(())
}

#[test]
fn readme_example_inputs_replay_oracle() {
    common::replay::<f64, _>("euler_load", "-", replay_load::<f64>);
    common::replay::<f32, _>("euler_load", "-", replay_load::<f32>);
}
