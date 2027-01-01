I’ll inspect the Ada gate invocation and existing Rust integration-test conventions.
I’ll change only the prover job limit and add a regression test for the allowed range.
I’ll check whether gnatprove is available and time that step if possible.
The full gate is prohibited by this run’s instructions, so I’ll use focused checks only.
2027-01-01T07:01:34Z gnatprove direct step tried with -j8; exit 0 after 8 seconds; next inspect diff and record result.
2027-01-01T07:02:00Z focused Rust test passed; gnatprove passed in 8 seconds; formatting/diff checks are clean; finish with reported evidence.
