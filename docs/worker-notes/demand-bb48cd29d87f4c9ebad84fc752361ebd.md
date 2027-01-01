Review the repository rules and the reported assertion-bound post-check finding.
Replace the list membership literal with a tuple without changing review behavior.
Run focused checks through mw-test; the whole gate is reserved for merge tests.
Reproduced FURB109 before editing; changed only the generator loop container from list to tuple. Focused lint, evidence consistency and both assertion-review test suites are running.
Refurb passes and generator --check confirms all 216 records and package evidence are unchanged. mw-test file-path selection collected zero tests; rerunning with --full and explicit --test selectors passed both review suites (10 tests). Running the nine validation suites with the corrected selectors next.
Finished: all nine validation suites pass through mw-test with explicit Cargo selectors; both review suites pass in 0.01 s each. The reported lint is fixed without changing generated evidence or tolerances. The whole gate remains for merge tests as instructed.
