I will inspect the existing assertion audit and the retained packaged-test failures.
I will preserve the nine-suite review and fix how its evidence is available to package users.
I will run focused tests through mw-test and leave the full gate to merge tests as instructed.
The failure is caused by runtime reads of review documents and a spec excluded from the Cargo archive. I added generated package copies, compile-time suite inputs, and a freshness gate part; focused validation is running.
Focused audit passes with the generated evidence. Cargo created a local archive containing the evidence; the supplied base object is unavailable locally, so the packaged regression will reproduce the old runtime document read directly.
All nine suites plus the five audit scenarios pass through mw-test (exit 0, 2 s); focused Clippy passes. The supplied base commit has no assertion audit file. Archive testing first exposed a nested-workspace issue in the temporary extraction; I isolated that extraction and am rerunning the missing-document regression.
