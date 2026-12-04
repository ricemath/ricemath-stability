I will fix the reported Python test type-check failures within the named task files.
I will preserve the existing task plan and verify the thread and documentation tests.
I will run the configured lint checks and project gate, recording any remaining limits.
Reproduced both pyright findings; changed export inspection to the runtime module namespace and narrowed paired results to the three public record types before astuple.
Ruff lint and format checks passed, pyright reports zero errors, and all 136 Python tests passed in 1.75 seconds; proceeding to the full project gate.
The gate passed Rust tests and C checks but staticcheck could not write its default cache; rerunning with XDG_CACHE_HOME in writable /tmp without changing repository configuration.
The writable cache resolved staticcheck; Go checks, race tests and all 136 Python tests passed in the gate, which is now finishing MATLAB checks.
Finished: the full gate exited 0 with final line GATE GREEN using the writable cache; both reported type-check failures are fixed, with no lint suppressions or protected-path changes.
