I will inspect the plan and existing XLL implementation to identify remaining work.
I will complete only the named XLL wrappers and replay harness, preserving fixture provenance.
I will run focused checks and the declared gate, recording results and any host limitations.
The earlier attempt already added 21 registrations and replay; I am reproducing its clang-tidy failure before changing the harness integration.
Reproduced bugprone-suspicious-include for replay.c; used the XLL-specific documented NOLINT form on that include because the fixed gate builds one harness translation unit.
The gate rejects the include annotation because the shared lint baseline is zero. I am checking integration alternatives within the four authorized XLL files, without changing the baseline or gate.
The include annotation passed clang-tidy but violated the protected zero-exception baseline, so I reverted it. Preparing the unchanged-gate cross-build and Wine checks before requesting a precise scope decision.
The MinGW build passes all gate compiler flags and cppcheck is clean. Wine is blocked creating its runtime socket directory on the read-only host path; trying a checkout-local runtime directory.
