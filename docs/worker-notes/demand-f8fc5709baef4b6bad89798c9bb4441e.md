Implement the scoped Perl FFI loader, typed errors and table-driven bindings.
Write failing Perl tests first, then verify Rust result bits and C detail propagation.
Run focused Perl checks and the declared project gate; keep changes within named Perl files plus this required note.
Confirmed C detail layout and pair outputs; CodeGraph has no indexed symbols. Checking local Perl dependencies and Rust reference output before writing the failing test.
Failing base test confirmed; wrote 48 lazy table-driven bindings, C detail record and typed exceptions. Focused replay now runs; resolving initial FFI and lint failures next.
Explicit FFI C signature succeeds; generated wrapper crashes on first reference input. Isolating wrapper capture and argument expansion; lint also requires scoped package exceptions.
Corrected detail to a record pointer (not a record value); all Rust bit replays now pass. Added ABI-size, numeric-mask and missing-library checks; finishing lint and line budget before full gate.
Focused replay covers 48 exports and passes Rust bits after the record-pointer correction. Finalizing subclass inheritance, then running the complete gate.
Perl suite passes 5,122 checks in about one second; perlcritic is clean. Full gate has reached Rust tests; reviewing the complete change against the dependency head.
POD checker found list introductory text after =over; moved it before the list and verified clean POD. Gate continues through no_std tests.
Rust, no_std and C gate checks passed; Go checks are running. Diff against the checkout base is limited to the five named Perl files and the required worker note (394 added lines before this note).
Gate stopped at staticcheck because its default cache is read-only. Rerunning the unchanged gate with XDG and golangci caches under /tmp.
Temporary cache override resolved Go lint (zero issues); gate is running race tests and remaining bindings.
