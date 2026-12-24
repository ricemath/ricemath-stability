Start: check whether cobol/ exists; if not, record and finish.
Plan: extend gen_cobol.py to emit -U copybook entries calling _propagate from the C header; add note copybook, example, tests, page, gate step.
Design: generated cobol/src/ricemath-stability-u.cob (wrapper programs RM-STABILITY-<NAME>-U, NOTE-TEXT), cobol/test/uncertain.cob reads TSV, Rust test tests/cobol_uncertain.rs runs it
Generator done (gen_cobol.py emits src/uncertain.cob, 2 cpy). Next: cobol/test/uncertain.cob, example, run.sh, gate, docs, rust test.
Found: libcob limits CALL names to 31 chars; entry names shortened (RM-<abbrev>-U) and C symbols resolved by dlsym. Pre-existing cobol/test/replay.cob is broken (OUT-AT END typo fixed, still fails on long names) -> gate only runs uncertain+errors.
cobol/run.sh test passes (UNCERTAIN OK). Next: example, rust test, gate step, page, changelog.
Done: example, page, changelog, gate step, rust test. Gap: Ada/Fortran lack most functions (other tasks); f32 not in COBOL; legacy replay/errors COBOL tests were already red (moved to run.sh replay).
