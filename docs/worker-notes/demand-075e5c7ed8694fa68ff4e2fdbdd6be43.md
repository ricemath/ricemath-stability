Continuing the existing optional cgo implementation at the assigned head.
Read the repository plan and rules, then inspect the retained Go formatting finding.
Fix the scoped source as needed and run focused Go tests and the project gate.
Preserve the existing API, fixture agreement coverage, and benchmark acceptance criteria.
Confirmed the retained failure: gofumpt rejects alignment of the test entry fields; applied gofumpt. The existing docs also still mark part 9 planned and omit its required cgo section, so completing that scoped documentation after measuring benchmarks.
Focused race tests pass: float64 has 553/584 value rows with identical bits and float32 has 576/579; all rows meet agreement bounds, error mapping and eight-goroutine isolation pass. Awaiting benchmark output, then updating docs and running the full gate.
