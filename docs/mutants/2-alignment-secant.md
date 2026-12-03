Mutants not caught before this row: 19; killed by this row: 14; listed as equivalent: 5 (cargo-mutants did not run on this machine; kills and equivalences were reasoned from the code).

| Location | Mutation | Why no test can tell it apart |
| --- | --- | --- |
| src/alignment.rs:198 (g_for_k_braced) col 24 | `&&` to `\|\|` | The test reads `is_finite() \|\| (k > 1/2 && k < 1)`: a value inside the open interval (1/2, 1) is always finite, so the right side never holds when the left side fails. |
| src/solve.rs:51 (bisect) col 22 | `<` to `<=` | `fa == 0` returns on line 45, so `fa` is never 0 at this test and `fa <= 0` equals `fa < 0`. |
| src/solve.rs:51 (bisect) col 38 | `>` to `>=` | `fb == 0` returns on line 48, so `fb` is never 0 at this test and `fb >= 0` equals `fb > 0`. |
| src/secant.rs:254 (secant_yield_stress_unequal) col 17 | `>` to `>=` | Only the one `s` with `beta == c^2 - sn^2` differs, and there both branches have the same value in exact arithmetic; no input was found where the root bits differ. |
| src/johnson.rs:261 (tangent_modulus_stress) col 29 | `*` to `+` | `hi` only bounds the bracket of an increasing function, and bisection returns the float at the sign change for any larger bracket. |
