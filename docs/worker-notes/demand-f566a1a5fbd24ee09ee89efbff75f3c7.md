Fix the reported uncertainty-scope generator type and style findings.
Preserve the plain API pins and generated numerical scope content.
Run focused API tests, regenerate the scope page, and run the repository gate.
Reproduced all reported failures; corrected callback types, dynamic numeric annotations, nested names, tuple iteration and scoped precision. Focused Rust tests pass (5 tests, 0.08 s); checking regeneration and gate next.
All reported tools now pass: pyright, vulture, refurb and repository-configured ruff check/format. Regenerated uncertainty page is unchanged; full gate is running.
Plain API tests also pass without default features (5 tests, 0.07 s). Repeated generation is byte-identical; gate has passed Rust/C/Wasm replay and is checking platform and language bindings.
Gate stopped at Go staticcheck because its default external cache is read-only. Rerunning the unchanged gate with XDG_CACHE_HOME in target/gate-cache; completed checks passed.
Gate rerun has reached Go static analysis with the writable cache; no code failure reported. Waiting for the remaining binding checks.
Writable XDG cache resolved staticcheck; Go and Wasm replay pass. npm pack encountered another read-only default cache; rerunning with npm_config_cache in target/npm-cache as well.
Final gate rerun is in progress with both tool caches kept inside target/. No library source or generated page changes were needed.
Gate continues through language bindings using writable caches; generator lint fixes and byte-identical scope regeneration remain verified.
Gate passed Go, Wasm, npm examples and Python (171 passed, 2 skipped); wheel and remaining bindings continue.
Wheel tests and fresh oracle replays pass, as do Perl checks and standalone distribution tests. Gate has reached MATLAB/Octave checks.
Finished: full gate exited 0 with final line GATE GREEN using XDG_CACHE_HOME=target/gate-cache and npm_config_cache=target/npm-cache. All reported linters pass; plain API tests pass in std and no_std; generated scope content is unchanged.
