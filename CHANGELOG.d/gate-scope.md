# Gate scope

- A review (SKYBUILD_REVIEW_BASE set) runs only the gate steps of the languages that changed (tools/gate_scope.py); the merge gate runs every step.
- A review change only in `tests/` runs the Rust steps and the repository checks, not the language steps; a change in `src/` or `capi/` still runs the whole gate.
- A gate part, lint tool or gap file whose name holds one language counts for that language; a part with no language name runs the whole gate.
- Pages that no language step reads (`AGENTS.md`, `README.md`, `docs/`) no longer force the whole gate.
