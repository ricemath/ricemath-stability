Port Johnson and LTB to the existing native Ada API.
Read the plan, permitted sources, existing packages and replay tests first.
Write failing Ada tests, preserve Rust validation and operation order, then implement.
Run focused Ada tests and the declared gate; record results and remaining work.
The merged work contains Johnson/LTB implementations and replay registration; checking inherited code and filling missing Rust properties.
Baseline Ada replay passes all 26 tests; format check rejects the inherited Johnson and LTB bodies. Added arithmetic overflow regression tests before changing implementations.
Added ports of Johnson transition/Rankine, LTB inverse/limits/offset properties and tangent equilibrium tests for both types. Next run checks overflow behavior and full property coverage.
New overflow regressions fail in both precisions: elementary sqrt asserts on nonfinite LTB intermediates. Added a local IEEE-aware sqrt wrapper in both packages.
IEEE-aware sqrt wrappers fix the failing overflow cases; all 26 AUnit tests now pass with the new mechanics properties. Added exact input-order tests and clarified tangent API comments; full gate is running.
Focused Ada suite passes after final input-order additions: 26/26, zero failed assertions and unexpected errors. Library format check follows; gate is still in the existing cross-language checks.
Library formatting and gnatcheck pass. The optional test formatter could not resolve AUnit; the strict gprbuild test compilation passes. No dependency or build configuration changed.
Full gate continues through Rust SIMD and cross-target checks; no failures reported. Ada implementation, strict tests, formatting and gnatcheck are green.
Waiting for the declared full gate; ARM64 checks are running after the Rust and C checks passed. No further source changes are needed.
Full gate remains active in no_std and cross-language validation; the focused Ada suite is green and fixture files are unchanged.
Full gate passed Rust/no_std/C checks, then staticcheck failed because its default cache is read-only. Rerunning with XDG_CACHE_HOME under target; no source or gate change is needed.
Full gate rerun uses a writable target cache; waiting for the remaining repository checks.
Full gate rerun uses a writable target cache; waiting for the remaining repository checks.
Full gate rerun uses a writable target cache; waiting for the remaining repository checks.
Go and WebAssembly checks passed. Gate then hit the read-only npm cache; rerunning with both XDG_CACHE_HOME and npm_config_cache under target.
Gate rerun is active with writable Go and npm caches; checking the unchanged full repository gate.
Gate rerun is active with writable Go and npm caches; checking the unchanged full repository gate.
Gate rerun is active with writable Go and npm caches; checking the unchanged full repository gate.
Gate rerun is active with writable Go and npm caches; checking the unchanged full repository gate.
Gate rerun is active with writable Go and npm caches; checking the unchanged full repository gate.
- 2026-12-15T10:31:34Z launcher: no commit for 60 s; 799 s elapsed. Files changed so far: ada/src/ricemath_stability-johnson.adb, ada/src/ricemath_stability-johnson.ads, ada/src/ricemath_stability-ltb.adb, ada/tests/johnson_tests.adb, docs/worker-notes/demand-bb87eb3905be400a8c5b3b88fb6bab2c.md.
