I will add prerequisite regression tests and make the project gate require its tools and targets.
I will preserve repository-file guards and add workflow action pin validation without adding a workflow.
I will run the focused Node tests first, then tools/gate.sh, and record any environment limitations.
Added 42 regression cases; all failed against the original gate. Added centralized prerequisites, workflow pin checks, and removed optional tool/target wrappers; checking focused tests now.
All 42 focused cases pass in about two seconds. The full gate passed prerequisites, fixture/spec checks, Rust formatting and clippy, and is executing the required binding checks.
Added hash-length, missing-tag, and action-subpath edge cases: 46 focused tests pass. Full gate has passed Rust, no_std, and C checks and reached Go checks; absent-file guards remain unchanged in purpose.
Full gate stopped at staticcheck because the sandbox denies writes to its default home cache. I will rerun with XDG_CACHE_HOME in /tmp; no repository setting or skipped check is needed. Cleaned indentation left by removed wrappers.
The rerun uses a writable temporary cache and passes all 46 regression tests. Shell syntax, Node syntax, and whitespace checks pass; waiting for the complete gate result.
Rerun has reached staticcheck with the writable cache; preceding checks pass again. Waiting for staticcheck and the remaining language binding steps.
Staticcheck and golangci-lint pass with the temporary cache. Go race tests and benchmarks pass; cross builds are running before WebAssembly, Python, Perl, MATLAB, and XLL checks.
Go cross builds passed; WebAssembly is building. Preserved C lint guards for no C files and capi/tests/smoke.c, and JavaScript guards for no JavaScript files and wasm/js files. No workflow was added.
WebAssembly bit replay, 136 Python tests, 10,426 Perl assertions, and MATLAB checks pass. XLL cross build passed; final XLL lint and Wine harness remain.
The second full run passed through XLL lint, then Wine could not create its runtime server under read-only /run/user/1000. Rerunning with XDG_RUNTIME_DIR and the cache under /tmp; repository behavior stays unchanged.
Final rerun uses writable temporary cache and runtime directories. Checks through WebAssembly and Python pass again; waiting for the final binding checks and GATE GREEN.
- 2026-12-04T17:31:41Z launcher: no commit for 60 s; 669 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, docs/worker-notes/demand-cc7a5a034eb34bdfb299d5a9d7f32e26.md, tools/gate.sh.
Final result: implementation and 46 regression cases are complete; shell/Node syntax and whitespace checks pass. The full gate passes every step before the Wine harness, which cannot create /run/user/1000/wine/server-2d-687ae18 on this sandbox's read-only filesystem even with XDG_RUNTIME_DIR set to /tmp. GATE GREEN is unverified; no checks were skipped or weakened.
