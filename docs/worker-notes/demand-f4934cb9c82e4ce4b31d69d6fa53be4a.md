I will inspect the existing Python part 2 bindings and their tests within the authorized paths.
I will reproduce the reported lint issue and correct scoped code where needed.
I will run the focused Python checks and the project gate, preserving generated fixtures.
The launcher owns commits; this session will leave reviewable changes on disk.
The existing implementation covers the requested exports, immutable plate results, signatures and two-input bit tests. Refurb and Ruff both pass; the reported structured-report ValueError did not reproduce. Running all Python tests and the declared gate next.
All 130 Python tests passed in 0.95 seconds. The gate stopped at Go staticcheck because its default cache is read-only; rerunning with temporary cache environment variables and no repository configuration changes.
