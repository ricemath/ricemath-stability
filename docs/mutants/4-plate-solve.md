Previously uncaught: 13; killed by this row: 0; equivalent: 13.

Lines moved since the listed commit; the current line is given first, the listed line in brackets.
A rerun of the 13 at the head (cargo-mutants 27.1.0) reports 12 MISSED; `plate.rs:394` was not in
that rerun. Hand-applied mutants at 301, 310 and 399 gave bit-identical `f64` and `f32` results for
4000 clamped and 4389 free-edge inputs. `tests/mutants_4_plate_solve.rs` pins the boundaries named below.

| Location | Mutation | Reason the mutant is equivalent |
|---|---|---|
| plate.rs:301 (269) col 19 | `>` to `>=` | One more halving of a width-256 mode interval keeps the least mode, because `k` of the mode is unimodal and ties move `hi` down. |
| plate.rs:310 (278) col 20 | `+` to `*` | The scan then starts at `lo`, which only compares `best` with itself and keeps it (`k1 < k0` is false). |
| plate.rs:394 (354) col 25 | `==` to `!=` | Sample 2 becomes `hi`, and bisection to the last bit of the single sign change in `(lo, hi]` gives the same neighbouring float. |
| plate.rs:399 (359) col 16 | `<` to `<=` | `fp == 0` returned on line 396 before this test. |
| plate.rs:399 (359) col 16 | `<` to `==` | A supported root always starts with a positive residual; a negative start has no sign change and ends with InvalidInput `alpha` (tested). |
| plate.rs:399 (359) col 31 | `>` to `==` | Only the positive-to-negative branch ever brackets a supported root (see col 16). |
| plate.rs:399 (359) col 31 | `>` to `>=` | Only reached with `fp < 0`, which has no later sign change (see col 16). |
| plate.rs:399 (359) col 49 | `>` to `>=` | `fp == 0` returned on line 396 before this test. |
| plate.rs:399 (359) col 64 | `<` to `<=` | An exact zero `f` brackets `[kp, k]` and `bisect` returns `k` at its `fb == 0` check, the value the next pass returns at line 396. |
| plate.rs:400 (360) col 30 | `<` to `<=` | `fp == 0` returned on line 396, so `fp` is not zero here. |
| plate.rs:400 (360) col 30 | `<` to `==` | `fp` is positive at every bracket (see 399 col 16), so both forms give `-1`. |
| solve.rs:51 col 22 | `<` to `<=` | Both signed zeros of `fa` returned at line 45 (`fa == ZERO`), and NaN fails both forms. |
| solve.rs:51 col 38 | `>` to `>=` | Both signed zeros of `fb` returned at line 48 (`fb == ZERO`), and NaN fails both forms. |

## Mutants with a test run over 120 seconds (10)

None of these loops has an iteration limit; the code is not changed in this row.

| Location | Mutation | Iteration limit |
|---|---|---|
| plate.rs:301 (269) col 14 | `-` to `+` | No limit: `hi + lo > 256` stays true when the interval closes (`hi == lo`), so the loop never ends for `lo > 128`. |
| plate.rs:301 (269) col 14 | `-` to `/` | No limit: the narrowing stops at `hi / lo <= 256`, then the scan visits up to `255 lo` modes (bounded only by `hi < 2/EPSILON`). |
| plate.rs:301 (269) col 19 | `>` to `<` | No limit: once `hi - lo < 256` the loop runs while the width stays below 256, and a width of 0 never changes. |
| plate.rs:301 (269) col 19 | `>` to `==` | No limit: the narrowing is skipped unless the width is 256, so the scan visits about `0.24 alpha` modes. |
| plate.rs:302 (270) col 29 | `-` to `+` | No limit: `mid` can pass `hi`, and `hi = mid` or `lo = mid + 1` need not shrink the interval. |
| plate.rs:302 (270) col 29 | `-` to `/` | No limit: `lo` grows by about `hi / (2 lo)` per pass, so the pass count grows with `alpha`. |
| plate.rs:302 (270) col 35 | `*` to `+` | No limit: `mid` becomes `hi`, and `hi = mid` leaves the interval unchanged. |
| plate.rs:311 (279) col 13 | `<=` to `>` | No limit: when `lo + 1 > hi` the loop runs while `m > hi`, and `m` only grows. |
| plate.rs:314 (282) col 15 | `+` to `*` | No limit: `m` stays the same, so `m <= hi` stays true. |
| plate.rs:314 (282) col 15 | `+` to `-` | No limit: `m` falls, so `m <= hi` stays true unless `clamped_k` returns an error for `m <= 0`. |
