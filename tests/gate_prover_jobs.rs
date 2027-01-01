//! Checks that the Ada proof gate uses a fixed, bounded number of prover jobs.
#![cfg(test)]

use std::fs;
use std::path::Path;

#[test]
fn gnatprove_uses_one_to_eight_fixed_jobs() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools").is_dir() {
        eprintln!("SKIP: tools/ is not in packaged crate");
        return;
    }
    let gate = fs::read_to_string(root.join("tools/gate.sh")).expect("tools/gate.sh is readable");
    let command = gate
        .lines()
        .find(|line| line.contains("gnatprove -P ada/ricemath_stability.gpr"))
        .expect("gnatprove gate command exists");
    assert!(!command.split_whitespace().any(|arg| arg == "-j0"));
    let jobs = command
        .split_whitespace()
        .find_map(|arg| arg.strip_prefix("-j"))
        .and_then(|value| value.parse::<u8>().ok())
        .expect("gnatprove has a numeric fixed job count");
    assert!(
        (1..=8).contains(&jobs),
        "gnatprove job count must be from 1 to 8"
    );
}
