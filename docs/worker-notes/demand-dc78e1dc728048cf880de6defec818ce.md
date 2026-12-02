Will extend the C replay tests to cover every non-finite input and null output, including error details.
Will add deterministic scoped-thread replay checks against a single-thread baseline.
Will verify the null-pointer mutation is detected, restore it, and run focused tests and the project gate.
Changes are limited to the named C tests and these required worker notes unless a C defect is demonstrated.
Read the C table macro and detail handling: existing replay already checks core codes, untouched outputs, and both detail modes; extending its dispatch avoids duplicating 21 call sites.
The initial input test failed before its generated null dispatch existed; replay tests remained green after implementation. Corrected the test count to the table's 68 inputs (204 non-finite cases per type), then added thread replay and all four overflow rows.
Focused tests pass: each type checks 204 non-finite cases (all 204 name the replaced argument) and 23 null outputs; input_checks took 0.007520 s. Concurrent replay covers 345 rows and 4,140 calls in 0.02 s; gate and mutation verification are running.
Mutation detected as required: null out returned 1025 instead of 1028; restored capi/src/lib.rs exactly. First gate stopped at Clippy: added the existing replay test's cfg(test) convention to the new integration test and moved its type alias before statements; rerunning gate.
Second gate passed Clippy and all lint checks and reached workspace tests. Final implementation uses the existing C table for all 21 functions; concurrent replay compares code, output bits, every detail field, and detail float bits, with zero success detail checked explicitly.
