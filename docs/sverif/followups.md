KEY_TAIL: SVERIF-FIX-1-ALIGNMENT-ORDER
TITLE: Check inverse alignment inputs in argument order
SIZE: m
DEPENDS_ON: none
TEXT:
Findings: F1. Turn on ignored tests: f1_inverse_alignment_argument_order. Allowed files: src/alignment.rs, tests/sverif.rs. Change no other modules.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given k and gb are invalid, when both inverse alignment APIs are called in f32/f64, then tests/sverif.rs reports InvalidInput k first.
2. Given valid k and invalid gb, when inverse alignment runs, then tests/sverif.rs reports gb and feasible round trips still pass.

KEY_TAIL: SVERIF-FIX-2-JOHNSON-OVERFLOW
TITLE: Preserve finite Johnson transition at extreme moduli
SIZE: m
DEPENDS_ON: none
TEXT:
Findings: F2. Turn on ignored tests: f2_johnson_transition_intermediate_overflow. Allowed files: src/johnson.rs, tests/sverif.rs. Keep the spec formula and caller-type policy.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given equal largest finite yield and E, when Johnson transition runs in both types, then tests/sverif.rs returns pi*sqrt(2) within the route bound.
2. Given ordinary and transition inputs, when the Johnson module tests run, then all existing fixtures and continuity properties pass.

KEY_TAIL: SVERIF-FIX-3-ARITHMETIC-DOCS
TITLE: Document arithmetic policies and implemented scope
SIZE: m
DEPENDS_ON: none
TEXT:
Findings: F3. Turn on ignored tests: none (grade B). Allowed files: src/*.rs doc comments, PLAN.md Later documentation, tests/sverif.rs. Documentation and documentation assertions only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given all public functions, when tests/sverif.rs checks their rustdoc policy statements, then each explicitly describes caller-type arithmetic or f64 evaluation and final rounding.
2. Given base-present implementations and bindings, when the scope documentation is reviewed, then obsolete Later entries are corrected without adding design-code content.
3. Given both float types, when rustdoc examples compile, then tests/sverif.rs verifies each public API has an applicable f32 example as well as f64 usage.

KEY_TAIL: SVERIF-FIX-4-VERIFY-COVERAGE
TITLE: Complete independent edge and binding verification
SIZE: m
DEPENDS_ON: none
TEXT:
Findings: F4. Turn on ignored tests: none (grade B). Allowed files: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md. Limits: tests only. Reports may record evidence; no core or binding implementation changes.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given all 40 APIs and both types, when tests/sverif.rs runs, then fresh end/branch points and the special-value matrix use independent references and stated route bounds.
2. Given the base-present C, wasm, Go, cgo and Python APIs, when verification tests replay fresh oracle tuples and reachable errors, then outputs and complete payloads agree and missing tooling is explicitly SKIPPED.
3. Given an approved pinned oracle environment and optional coverage tools, when the generator and checks run, then unavailable evidence is either supplied independently or retained as SKIPPED with reasons.

KEY_TAIL: SVERIF-FIX-5-GO-EDGE-ERRORS
TITLE: Preserve inverse input order and finite Johnson results in Go
SIZE: m
DEPENDS_ON: none
TEXT:
Findings: F1, F2, independently reproduced in pure Go. Turn on ignored tests: none in Go; Rust witnesses stay assigned to rows 1 and 2. Allowed files: go/alignment.go, go/johnson.go, go/alignment_test.go, go/johnson_test.go. Keep the standard-library-only API and caller-type arithmetic.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given invalid k and gb, when both pure Go inverse alignment calls run for both float types, then go/alignment_test.go checks that k is reported first and valid round trips remain correct.
2. Given equal largest finite yield and E, when pure Go Johnson transition runs for both types, then go/johnson_test.go checks a finite pi*sqrt(2) within the route bound and all existing fixture tests pass.
