Implement the second Python binding group using the existing ctypes table and factory.
Keep changes to the four task files, plus this required worker record.
Start with failing parameterized tests, verify Rust core bit patterns, and run the Python checks and full gate.
Keep the library API, fixtures, and shared tooling unchanged.
The native table already declares all 16 functions; wrappers currently filter them out. Plate pairs need a dedicated immutable k/m result type. Building the C library and native Rust reference runner before writing the failing tests.
- 2026-12-04T06:16:29Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: docs/worker-notes/demand-f4934cb9c82e4ce4b31d69d6fa53be4a.md.
Generated static test constants from the native Rust runner, matching inputs after f32 rounding; the new tests fail against the original exports. Enabled the remaining table entries and added PlateResult plus all type signatures. Running focused verification next.
All 130 Python tests pass, including 72 new cases. Strict ALL linting requires the existing test convention (unittest assertions and executable script); corrected that without lint exceptions. Starting the full project gate after lint and formatting checks.
Strict Python lint and formatting now pass. Reviewed the API and stubs; the new test file is 227 lines and no lint suppressions were added. The gate has passed its lint checks and default-feature Rust tests; no_std and binding checks are still running.
The first gate run passed Rust/no_std/docs and C checks, then stopped because staticcheck tried to write its cache on a read-only home filesystem. Rerunning unchanged gate with XDG_CACHE_HOME directed into target/ to satisfy the sandbox.
The cache relocation resolved staticcheck: Go lint reports zero issues. The unchanged gate is now running Go race tests and benchmarks before its remaining WebAssembly and Python steps.
Go race tests and benchmarks passed. The gate is still compiling its cross-platform Go targets; no code changes or new failures since the cache correction.
Complete: the full gate exited 0 and ended GATE GREEN with writable XDG_CACHE_HOME under target/. Python strict lint and formatting passed; all 130 tests passed in 0.65 seconds. Optional microcontroller and WebAssembly targets were skipped because they are not installed. The four requested files and this required record contain the finished work; no git write was run.
