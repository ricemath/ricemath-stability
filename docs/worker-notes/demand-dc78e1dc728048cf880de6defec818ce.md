Will extend the C replay tests to cover every non-finite input and null output, including error details.
Will add deterministic scoped-thread replay checks against a single-thread baseline.
Will verify the null-pointer mutation is detected, restore it, and run focused tests and the project gate.
Changes are limited to the named C tests and these required worker notes unless a C defect is demonstrated.
Read the C table macro and detail handling: existing replay already checks core codes, untouched outputs, and both detail modes; extending its dispatch avoids duplicating 21 call sites.
