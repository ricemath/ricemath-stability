I will inspect the repository rules and C API run wrapper before writing regression tests.
The row targets two surviving run mutations and one copy_text timeout, with production code unchanged.
I will check mutation-tool availability, prove the regressions, and run the project gate.
The two listed survivors are in the conditionally excluded no_std run body; the full scan is running, and I will add paired-output tests in both feature modes. The copy_text division mutation has no progress or iteration limit.
Added paired-output stability-function tests at zero, an interior point, the excluded upper bound, and a null second output; they compare core bits and exact C detail/status contracts. The initial full mutation scan reproduced the UTF-8 loop timeout.
The three new tests pass in 0.00 seconds in both std and no_std modes. The report explains the excluded-body coverage gap, the unviable generic Default replacement, and the unbounded mutated UTF-8 loop; full and targeted mutation checks continue.
The initial full scan reports both listed no_std survivors as MISSED. The targeted scan excludes the opposite std body; the report records those configuration-dependent results too. Focused clippy is running before final mutation and gate validation.
The targeted no_std scan finishes with two caught, one unviable, and two excluded std-body survivors. Clippy required moving two SAFETY comments immediately before rustfmt-wrapped unsafe blocks; those comments are corrected and clippy is rerunning.
The initial full scan finishes with 41 caught, two excluded no_std survivors, four unviable and one timeout. Clippy passes after the comment adjustment. I started the required final scan and prepared writable target-local caches/runtime for the gate.
The final scan baseline passes and mutation checks continue. Formatting and production-source scope checks are running alongside the required workspace tests; the gate will run after mutation load finishes to avoid timing-sensitive prerequisite interference.
Formatting, whitespace, and production-source scope checks pass. The final mutation scan again times out on copy_text division by one; workspace tests continue before the gate.
