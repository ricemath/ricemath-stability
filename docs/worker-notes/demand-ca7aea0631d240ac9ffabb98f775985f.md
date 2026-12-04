I will read the repository plan, Python replay helpers, and existing C example documentation.
I will add concurrent-call coverage and a checked Python example, then document setup and the public API.
I will update only the named project files and this required worker note.
I will run focused Python checks and the declared project gate, recording outcomes here.
Added thread and example tests using the existing native-row decoder; building the C library before demonstrating the missing-document failure.
Confirmed example tests fail for the missing document; added the Python example and documentation, copying expected output from an actual run that matches C.
All 136 Python tests passed in 1.80 s; fixed executable bits and subprocess argument lint, and both Python ruff checks now pass. Starting the full gate.
Reviewed final API coverage and minimal README/CHANGELOG/PLAN additions; the gate has passed fixture, spec, formatting and lint checks and is running Rust tests.
Rust default/no_std tests, Rust docs and C smoke/example checks passed; corrected paired C output parameter names in docs after checking the generated header. Gate continues with other language checks.
Gate stopped at staticcheck because its default cache is read-only. Rerunning with XDG_CACHE_HOME and GOLANGCI_LINT_CACHE under target/, without changing project configuration.
The cache relocation worked: Go staticcheck/golangci-lint passed with zero issues. The unchanged gate is now running Go race tests and benchmarks.
Go race tests and one-shot benchmarks passed; gate is cross-building the Go targets before WebAssembly, Python and remaining checks.
Go cross builds, Python ruff and all 136 pytest tests (1.87 s), and Perl checks passed. Missing WebAssembly/microcontroller Rust targets were skipped by the gate; MATLAB checks are finishing.
Completed the named files and validation: full gate exited 0 with final line GATE GREEN using writable target/ caches; git diff --check passed. No git writes, push or publishing were performed.
