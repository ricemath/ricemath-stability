KEY_TAIL: SVERIF-FIX-R2-1-VERIFY-COVERAGE
TITLE: Close remaining SKIPPED verification evidence
SIZE: m
DEPENDS_ON: none
TEXT:
Findings: F4. Turn on ignored tests: none. Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md. Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given all 40 APIs and both types, when tests/sverif.rs runs, then the nine-value special-value matrix covers every argument with independent references.
2. Given the C, wasm, Go, cgo and Python bindings, when new oracle tuples and all six error kinds are replayed, then outputs and full payloads agree or the tool is SKIPPED with a reason.
3. Given the endpoint, series join, scaling and determinant properties of D2.19, D3.11 to D3.21 and D4.x, when independent probes run, then each statement is marked yes with evidence.
