KEY_TAIL: SVERIF-FIX-R4-1-DOC-AND-CITATION-AUDIT
TITLE: Audit public docs and citations against each spec
SIZE: m
DEPENDS_ON: none
TEXT:
Findings: F4 (D6.1, D6.2). Turn on ignored tests: none. Add a test in tests/sverif.rs that reads each implemented spec and the rustdoc of its public items, and checks units (radians for angles), input meanings, accepted endpoints, output components, error conditions and the citation with source, locator and read status. A mismatch found in src/ is recorded as a finding, not fixed.
Files it may change: tests/sverif.rs, docs/sverif/report.md
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each implemented spec and its public items, when the new doc audit test in tests/sverif.rs runs, then every item names units, endpoints, outputs and errors that agree with its spec, or the test is ignored and names a new finding.
2. Given each public item, when the audit reads its citation, then it has source, locator and read status, and no item with read status none has an equation or page number.
3. Given docs/sverif/report.md, when it is read, then D6.1 and D6.2 are yes with the test name, or still open with the finding id.

KEY_TAIL: SVERIF-FIX-R4-2-ASSERTION-AND-MUTATION-AUDIT
TITLE: Audit test evidence, tolerances and wrong-result detection
SIZE: m
DEPENDS_ON: none
TEXT:
Findings: F4 (D7.2, D7.3, D7.4). Turn on ignored tests: none. Add tests in tests/sverif.rs that list, for each spec function and both types, the O, X and P evidence of every output component; that check each assertion tolerance against the tolerance of its route; and that call each public function with a swapped formula, mode, error or branch result through a local wrapper and show that the relevant assertion fails. Change no line of src/.
Files it may change: tests/sverif.rs, docs/sverif/report.md
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given every function and output component named by a spec, when the evidence test runs, then each has O, X where available, and P evidence for f64 and f32.
2. Given every numerical assertion of the validation tests, when the tolerance test runs, then no tolerance is wider than its spec or fixture route permits and no expected value comes from the tested code.
3. Given a wrong formula, mode, error or branch result swapped in for a public result, when the relevant assertions run on it, then each wrong result is detected.
4. Given docs/sverif/report.md, when it is read, then D7.2, D7.3 and D7.4 are yes with the test names, or still open with the finding id.
