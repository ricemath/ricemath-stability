I will update the crates.io release workflow to use the organization token at the publish step.
I will first change the release-workflow checks and add a negative case for misplaced tokens.
I will preserve the other release checks and limit implementation edits to the workflow and its tests.
I will run the focused Node checks and the configured offline gate, without publishing.
The new workflow checks failed against OIDC as expected; updated the release job to use the secret only on cargo publish and added relocation rejection cases.
All 78 prerequisite Node tests now pass, including both misplaced-token cases; corrected a test variable reference found on the first full run. The full gate is running after a transient sandbox startup failure.
Reviewed the final release checks: only the publish step can contain the single secret reference; existing tag, environment, dependency, version, and action-pin checks remain. Full gate passed workflow and metadata checks and reached Rust linting.
The full gate passed Rust, C, JavaScript, Python, and shell linting; cargo test is compiling the project. No further implementation changes are needed.
Cargo test is still compiling without new diagnostics; keeping the required gate running and waiting for its final status.
The gate remains at the Rust test build with no reported failure; all release-workflow regression checks have passed. Continuing to wait for the complete gate result.
The standard Rust test suite and all 86 doctests passed. The gate has moved on to the SIMD test build.
SIMD tests and SIMD Clippy passed; the gate is now building tests without default features for no_std coverage.
The no_std test build is still compiling without diagnostics; waiting for the configured gate rather than changing unrelated files.
All no_std tests and doctests passed, and documentation built with warnings treated as errors. The gate has started the microcontroller target build.
The gate stopped at Go staticcheck because its default cache is read-only; Rust builds and C smoke tests passed. Rerunning the same gate with XDG_CACHE_HOME under target to give tools a writable cache.
The rerun passed the cached Rust and C checks and reached Go staticcheck using the writable cache; waiting for the remaining binding checks.
The writable cache resolved the Go tool failure: lint reports zero issues, race tests pass, and the gate is running Go cross builds.
Go cross builds and standalone module tests passed. The gate has moved to WebAssembly build and Node fixture replay.
Wasm built and replayed all 3119 fixture rows with equal bits. The npm pack test hit another read-only default cache; rerunning with npm_config_cache under target as well as XDG_CACHE_HOME.
The rerun with both writable caches has passed Rust, C, Go, and wasm replay again; the npm package documentation test is now running.
All npm documentation tests passed after cache redirection. Python lint and version checks passed, and the pyo3 release build is running.
Python binding tests passed (171 passed, 2 skipped), and the offline wheel built successfully. The gate is validating the installed wheel and remaining bindings.
Installed-wheel tests and fresh cross-language oracle replay passed. Perl tests passed (10693 checks), standalone packaging passed, and MATLAB lint is green.
MATLAB/Octave replay completed with zero differences for all bound fixture rows. The gate is building the Windows XLL library.
Windows XLL compilation and lint passed; Wine could not create its server directory under read-only /run/user/1000. Rerunning with XDG_RUNTIME_DIR under target, keeping both writable tool caches.
The final environment-adjusted gate rerun has passed Rust and C again; waiting for the binding checks and Wine harness.
The rerun passed Go, wasm replay, npm documentation, and Python lint again. Python binding tests are finishing before packaging and the remaining platform checks.
Python tests, installed-wheel replay, and fresh cross-language oracle checks passed again. The full gate is completing Perl and MATLAB checks before the Wine retry.
The rerun passed Python packaging, fresh oracle replay, Perl, and MATLAB again. Windows lint is finishing before the Wine harness uses the writable runtime directory.
Final: release workflow and token-placement regressions are complete; all 78 prerequisite tests pass. Full gate remains blocked by Wine attempting to create its server directory under read-only /run/user/1000 despite XDG_RUNTIME_DIR; no GATE GREEN was obtained. XLL Wine harness and later Ada/Excel gate steps remain unverified here. No publishing, tagging, pushing, or gate changes were made.
