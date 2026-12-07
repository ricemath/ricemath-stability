KEY_TAIL: SVERIF-FIX-R3-1-FRESH-S-AND-PROBES
TITLE: Fix clamped plate fresh S reference and add property probes
SIZE: m
DEPENDS_ON: none
TEXT:
Findings: F4 (D2.19, D3.11 to D3.21, D4.4, D4.7, D4.12 to D4.14, D4.16, D4.18). Turn on ignored tests: none. Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md. Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the clamped plate reference, when `fresh_points.py --extend` runs, then it exits 0 and writes fresh S rows.
2. Given the endpoint, series join, infeasible inverse and mode boundary of D3.11 to D3.21, when independent probes run in tests/sverif.rs, then each statement is marked yes with evidence.
3. Given the derivative, dimensional and scaling properties of D4.x, when probes run, then each statement is marked yes or SKIPPED with a reason.

KEY_TAIL: SVERIF-FIX-R3-2-BINDING-ERROR-REPLAY
TITLE: Replay all six error kinds through every binding
SIZE: m
DEPENDS_ON: none
TEXT:
Findings: F4 (D5.10, D5.12, D5.13, D6.1, D6.2, D7.2 to D7.4). Turn on ignored tests: none. Files it may change: tests/sverif.rs, docs/sverif/report.md. Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the cgo and Python bindings, when NotFinite, NotConverged and boundary errors are replayed, then kind and payload agree with the core.
2. Given the new oracle tuples, when replayed through each available binding, then outputs agree or the tool is SKIPPED with a reason.
