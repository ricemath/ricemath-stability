Continue the existing plate free-edge implementation without changing the task plan.
Fix reported generator type annotations and verify the spec fixture path.
Run the focused Rust tests and declared gate; preserve protected files.
Reproduced 12 Pyright errors; all three focused Rust tests pass. Replaced dynamic type references with a direct mpf type and preserved scalar conversion in scan points.
Direct mpf import exposed the optional dependency to default Pyright; used the existing scalar generic instead, retaining dynamic oracle imports. Pyright now reports zero errors; the gate exits zero with GATE GREEN. Regenerating data to verify unchanged numerical output.
Complete: regenerated f64/f32 fixtures retain identical SHA-256 hashes; three focused Rust tests pass; Pyright and Ruff pass; gate ends GATE GREEN. Protected src/lib.rs, tests/common, and tests/fixtures match source head 0849b03134be91f7924503ee9a0d1d379946b5a2.
