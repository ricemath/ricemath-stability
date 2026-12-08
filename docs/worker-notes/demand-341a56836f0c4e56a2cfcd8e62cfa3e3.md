# STAB-CAPI-MUTANTS-11-RUN worker notes
Plan: the 2 MISSED mutants are in the no_std `run` (cfg(not(feature = "std"))), not compiled in the default build.
Add capi/tests/mutants_11_run.rs with tests that, in the --no-default-features build, fail on `None` (error path too).
Document the Default mutant (unviable: no Default bound) and the copy_text timeout loop in docs/mutants/capi-11-run.md.
Then rerun the default scan, a targeted no_std scan, and tools/gate.sh.
