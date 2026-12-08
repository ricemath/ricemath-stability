# Worker notes STAB-MUTANTS-7-PLATE-SOLVE

Plan: read src/plate.rs (clamped, free_edge) and src/solve.rs (bisect), write tests in tests/mutants_7_plate_solve.rs that kill the 12 MISSED mutants, document equivalents and TIMEOUT loops in docs/mutants/7-plate-solve.md, run gate.
Why: the mutation run shows these operators are not checked by tests.
- started cargo mutants run 1; row 6 doc already lists the same 12 as equivalent, re-verifying lines
