Port the Johnson and lateral torsional buckling APIs into the Go package.
Read the project plan, source formulas, fixture contracts and existing Go helpers first.
Write failing tests before implementation, then preserve Rust checks and arithmetic order.
Validate the focused Go tests and project gate; keep changes to the four task files plus this required record.
- 2026-12-03T04:21:43Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-4ec049c33f4a45e9b1fdf94b018f5cc8.md.
Read Rust formulas and tests and existing Go helpers; wrote both replay/property test files first and started the expected missing-function check. Fixture totals are 136 base, 279 tangent and 141 monosymmetric rows per precision.
Confirmed tests fail on absent APIs; implemented all eight with ordered checks and typed arithmetic. Running the focused race tests; all Rust property ports fit within the line budget.
Formatting tools report no changes. The focused race build is still compiling; the gate passed fixture/spec checks and has reached Rust compilation. No fixtures or shared helpers changed.
Focused race tests passed: all 1112 selected fixture rows across both precisions, including named input errors and O/X checks. Every requested Rust property test is ported; waiting for full gate validation.
The first gate passed Rust, C and Node checks but stopped at staticcheck's read-only cache. Golangci-lint found zero issues. Rerunning unchanged gate with XDG and golangci caches under /tmp.
With writable caches, the gate passed all formatting and lint checks (zero issues) and the complete Go race suite. Only the configured cross builds remain.
Cross-platform builds are still running; the final diff is limited to four Go files and this mandated note. All focused and full Go runtime tests and lint checks have passed.
Complete: tools/gate.sh exited 0 and ended GATE GREEN with writable temporary lint caches. All eight APIs, 1112 fixture replays and every requested Rust property port are delivered; no omissions.
