# STAB-CAPI-MUTANTS-11-RUN worker notes
Plan: the 2 MISSED mutants are in the no_std `run` (cfg(not(feature = "std"))), not compiled in the default build.
Add capi/tests/mutants_11_run.rs with tests that, in the --no-default-features build, fail on `None` (error path too).
Document the Default mutant (unviable: no Default bound) and the copy_text timeout loop in docs/mutants/capi-11-run.md.
Then rerun the default scan, a targeted no_std scan, and tools/gate.sh.
- 2026-12-08T02:50:01Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: capi/tests/mutants_11_run.rs, docs/worker-notes/demand-341a56836f0c4e56a2cfcd8e62cfa3e3.md.
- 2026-12-08T02:51:02Z launcher: no commit for 60 s; 181 s elapsed. Files changed so far: capi/tests/mutants_11_run.rs, docs/worker-notes/demand-341a56836f0c4e56a2cfcd8e62cfa3e3.md.
- 2026-12-08T02:52:02Z launcher: no commit for 60 s; 242 s elapsed. Files changed so far: capi/tests/mutants_11_run.rs, docs/worker-notes/demand-341a56836f0c4e56a2cfcd8e62cfa3e3.md.
- 2026-12-08T02:53:33Z launcher: no commit for 60 s; 333 s elapsed. Files changed so far: capi/tests/mutants_11_run.rs, docs/mutants/capi-11-run.md, docs/worker-notes/demand-341a56836f0c4e56a2cfcd8e62cfa3e3.md.
- 2026-12-08T02:54:34Z launcher: no commit for 60 s; 393 s elapsed. Files changed so far: capi/tests/mutants_11_run.rs, docs/mutants/capi-11-run.md, docs/worker-notes/demand-341a56836f0c4e56a2cfcd8e62cfa3e3.md.
- 2026-12-08T02:55:35Z launcher: no commit for 60 s; 454 s elapsed. Files changed so far: capi/tests/mutants_11_run.rs, docs/mutants/capi-11-run.md, docs/worker-notes/demand-341a56836f0c4e56a2cfcd8e62cfa3e3.md.
- 2026-12-08T02:56:35Z launcher: no commit for 60 s; 515 s elapsed. Files changed so far: capi/tests/mutants_11_run.rs, docs/mutants/capi-11-run.md, docs/worker-notes/demand-341a56836f0c4e56a2cfcd8e62cfa3e3.md.
- 2026-12-08T02:57:36Z launcher: no commit for 60 s; 575 s elapsed. Files changed so far: capi/tests/mutants_11_run.rs, docs/mutants/capi-11-run.md, docs/worker-notes/demand-341a56836f0c4e56a2cfcd8e62cfa3e3.md.
- 2026-12-08T02:58:36Z launcher: no commit for 60 s; 636 s elapsed. Files changed so far: capi/tests/mutants_11_run.rs, docs/mutants/capi-11-run.md, docs/worker-notes/demand-341a56836f0c4e56a2cfcd8e62cfa3e3.md.
- default scan: 2 MISSED (no_std run, cfg'd out), 1 TIMEOUT copy_text; no_std scan: None killed, Default unviable; doc written
- last: tools/gate.sh GATE GREEN; done
