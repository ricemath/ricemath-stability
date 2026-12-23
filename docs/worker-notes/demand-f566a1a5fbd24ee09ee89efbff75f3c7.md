Read PLAN.md and repository rules before implementation.
Pin source signatures and scalar result bits without changing library behavior.
Add a dependency-free benchmark and a source-derived uncertainty scope table.
Run focused Rust checks and the declared project gate; record limitations honestly.
Inspected the full public surface, existing fresh-point dispatcher, page checker and gate; compatibility pins will share a standalone reader with a separate generator.
Added read-only signature/result tests, mutation rejection checks, table coverage check and explicit compatibility capture generator; initial compile is running before generated pins exist.
Initial test failed on absent pins as intended. Fixed capture linking to use Cargo-reported artifact paths rather than assuming a deps folder; added manual scalar timing harness.
