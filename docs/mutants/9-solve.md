Mutants not caught before this row: 2; killed by this row: 0; listed as equivalent: 2 (cargo-mutants was not run in this session; the equivalence was reasoned from the code).

| Location | Mutation | Why no test can tell it apart |
| --- | --- | --- |
| src/solve.rs:51 (bisect) col 22 | `<` to `<=` | `fa == 0` returns at line 45, so `fa` is never 0 at the bracket test, and `fa <= 0` equals `fa < 0` (a NaN fails both). |
| src/solve.rs:51 (bisect) col 38 | `>` to `>=` | `fb == 0` returns at line 48, so `fb` is never 0 at the bracket test, and `fb >= 0` equals `fb > 0` (a NaN fails both). |
