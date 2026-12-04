I will inspect the repository rules and C API behavior, then add tests for the three listed survivors.
I will verify each changed behavior with temporary mutations and restore production code after each check.
I will document equivalent mutations and the copy_text timeout, then run the declared project gate.
The initial mutation run is active with two jobs to obey the repository CPU limit; added exported-call tests covering success, boundary errors, null detail/output and every error kind/name.
Default and no-default-feature C API tests pass; added short-buffer UTF-8 tests. The baseline mutation run confirms the no_std run mutations survive default-feature testing and the copy_text division mutation times out.
Clippy found a redundant match arm and a safety comment moved away by formatting; corrected both. Next verify the new tests kill the no_std-only mutations with that feature configuration.
Baseline mutation scan finished: 48 tested, 3 missed, 40 caught, 4 unviable, 1 timeout. Clippy now passes; running only the two no_std mutations against the new integration test.
The focused no_std scan catches None; the default-return replacement is unviable because T lacks a Default bound. A temporary manual check confirmed E0277 and restored source immediately; the report records this honestly rather than claiming a test killed it.
The final scan is active and again confirms the copy_text timeout; all added source lines are inside the existing test module. Documentation distinguishes two test-killed survivors from one no_std compilation rejection.
Final scan: 48 mutations, 41 caught, 2 inactive no_std misses, 4 unviable, 1 documented timeout. Compared against initial merge: only the new test, report, required notes and 23 lines inside the C API test module changed; the project gate is now running.
Gate formatting, Rust lint and C lint passed; waiting for the remaining workspace, documentation and language checks. No production defect was found and no production change is needed.
Workspace tests, no_std core tests, docs, microcontroller builds and C smoke checks passed. The gate is finishing its Go checks; the final diff is 199 added lines with no production edits.
The gate remains in Go checks with no reported failure; no files changed while waiting.
The gate stopped at staticcheck because its default cache is read-only. Rerunning the unchanged gate with XDG, staticcheck and golangci-lint caches redirected to writable temporary directories.
The gate rerun uses writable temporary caches; continuing validation without source changes.
Writable caches resolved the environment failure; Go static analysis and race tests pass, and cross-platform builds are the last active gate step.
Cross-platform Go builds are still running without a reported failure; all other required checks have passed.
Finished: the complete gate exited 0 with GATE GREEN after cache redirection. Two survivors are killed by new tests, one is unviable when compiled, and the unbounded copy_text mutation is documented; all production code is unchanged.
