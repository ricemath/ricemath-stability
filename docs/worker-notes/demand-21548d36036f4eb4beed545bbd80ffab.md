Repair the reported generator typing errors without changing numerical formulas or generated data.
Inspect repository rules and generator types, then make the smallest compatible correction.
Run the focused Rust tests, Python checks available here, and tools/gate.sh.
Reproduced all seven Pyright errors. Corrected numeric/callable annotations and matched NumPy mirror types to the fixed-ended generator.
The focused Rust replay and property tests pass. Tightening annotations to satisfy both Pyright and the repository Ruff rules.
Validation complete: Pyright reports zero errors; Ruff passes; both focused Rust tests pass.
Executed the generator with writes intercepted: Taylor and O/S checks pass, and both generated data files match the committed bytes.
Final result: tools/gate.sh exits successfully with GATE GREEN, including std/no_std tests, docs, and the microcontroller build. Only generator annotations and this required work note were edited.
