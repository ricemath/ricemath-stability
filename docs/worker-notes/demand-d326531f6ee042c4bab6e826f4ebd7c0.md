I will inspect the existing assertion audit and the retained packaged-test failures.
I will preserve the nine-suite review and fix how its evidence is available to package users.
I will run focused tests through mw-test and leave the full gate to merge tests as instructed.
The failure is caused by runtime reads of review documents and a spec excluded from the Cargo archive. I added generated package copies, compile-time suite inputs, and a freshness gate part; focused validation is running.
