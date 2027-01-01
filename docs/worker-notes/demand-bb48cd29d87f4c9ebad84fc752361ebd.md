Review the repository rules and the reported assertion-bound post-check finding.
Replace the list membership literal with a tuple without changing review behavior.
Run focused checks through mw-test; the whole gate is reserved for merge tests.
Reproduced FURB109 before editing; changed only the generator loop container from list to tuple. Focused lint, evidence consistency and both assertion-review test suites are running.
