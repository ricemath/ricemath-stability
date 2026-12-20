Read PLAN.md, AGENTS.md, and provenance rules before checking release metadata.
The base still has 0.1.1 and the root publish guard, so the requested work is needed.
Apply only the enumerated release edits, preserving historical versions and other publish guards.
Run focused release checks and the declared gate; record results here as required by the session.
Applied all 33 version edits and removed only the root guard; focused metadata/scope assertions and git diff --check pass. The declared gate is running.
Reviewed the release diff against original base b33dfd2f; automated reverse-diff audit needs narrower replacements because it also rewrites an unchanged version substring. Gate remains in progress.
The optional reverse-diff audit cannot use the shortened git output in this environment; direct diff review and focused metadata checks pass. Rust tests including version_is_set and batch parity pass so far; waiting for remaining gate stages.
- 2026-12-20T18:03:32Z launcher: no commit for 60 s; 243 s elapsed. Files changed so far: CITATION.cff, Cargo.lock, Cargo.toml, README.md, capi/Cargo.toml, capi/src/lib.rs, docs/matlab.md, docs/perl.md, docs/python-wheels.md, docs/worker-notes/demand-835865fbdf8e4e4fabb8008056abe8b1.md, go/CHANGELOG.md, go/INSTALL.md.
Standard workspace tests and all 86 core doctests pass. SIMD unit and batch parity checks pass; the gate continues through the remaining SIMD and no_std checks.
SIMD tests and doctests, rustdoc, microcontroller no_std builds, and C smoke tests pass. Fortran replay passed 3119 rows; the gate is now checking Go.
Gate stopped at Go staticcheck because its default cache is read-only. Rerun the unchanged gate with XDG_CACHE_HOME and GOLANGCI_LINT_CACHE under target/tool-cache; no source workaround.
Rerun continues with writable tool caches; no source changes since the release edits. Waiting for the gate result.
- 2026-12-20T18:06:35Z launcher: no commit for 60 s; 426 s elapsed. Files changed so far: CITATION.cff, Cargo.lock, Cargo.toml, README.md, capi/Cargo.toml, capi/src/lib.rs, docs/matlab.md, docs/perl.md, docs/python-wheels.md, docs/worker-notes/demand-835865fbdf8e4e4fabb8008056abe8b1.md, go/CHANGELOG.md, go/INSTALL.md.
Writable caches resolved the environment failure: Go staticcheck and golangci-lint report zero issues. Gate proceeds through Go tests and the remaining bindings.
Go tests with the race detector and benchmark checks pass. Gate continues through cross builds; release source remains unchanged.
Go cross builds and standalone tests pass; WebAssembly replay passes all 3119 rows. Gate stopped at npm pack because its home cache is read-only; rerun with npm_config_cache under target/tool-cache as well.
Third gate run uses writable Go and npm caches. No release changes have been added while rerunning verification.
Final: npm cache override resolved packaging; WebAssembly npm tests and Python version-consistency tests pass. Gate now fails at the locked PyO3 build because python/pyo3/Cargo.lock retains 0.1.1 for both local packages. That file is outside the exact edit list; left it unchanged and wrote NEEDS_OWNER.json requesting the two local-version updates. No GATE GREEN claim.
