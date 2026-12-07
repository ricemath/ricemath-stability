Not caught before this row: 13; killed by this row: 1; equivalent: 11 (and 1 not equivalent but not killed, see below).

Lines are the lines of the head of this row (they match the listed lines). Hand-applied mutants were
compared with the real code on 2400 `f32` and 300 `f64` clamped inputs (alpha 1075 to 3e9) and on
8800 free-edge inputs (alpha 0.05 to 20, nu 0 to 0.5, `f64` and `f32`, plus alpha 0.001 to 1e6).

## Killed

| Location | Mutation | Test |
|---|---|---|
| plate.rs:394 col 25 | `==` to `!=` | `tests/mutants_5_plate_solve.rs` `free_edge_very_short_plate_has_no_root_in_the_interval`: at alpha 0.001 the mutant takes `hi` as sample 2, then samples above `hi` and returns a root above the interval instead of InvalidInput `alpha`. |

## Not equivalent, not killed

| Location | Mutation | Reason |
|---|---|---|
| plate.rs:301 col 19 | `>` to `>=` | At `f32` alpha 138217.11 the mutant returns mode 206067 (k 6.9729004) and the real code mode 206195 (k 6.972738); but modes 206197 and 206323 give a smaller `k_1(alpha/n)` than the real result, so no property of the real result (least k of a mode window) holds that the mutant breaks, and a pinned value would be a value typed from the code under test. |

## Equivalent

| Location | Mutation | Reason the mutant is equivalent |
|---|---|---|
| plate.rs:310 col 20 | `+` to `*` | The scan then starts at `lo` and compares `best` with itself, and `smaller` keeps the first pair because `k1 < k0` is false. |
| plate.rs:399 col 16 | `<` to `<=` | `fp == 0` returns on line 396 before this test, so `fp` is never zero here. |
| plate.rs:399 col 16 | `<` to `==` | `fp` is not zero here (line 396), so the first clause is always false, and no sampled input had a negative start residual followed by a positive one. |
| plate.rs:399 col 31 | `>` to `==` | The first clause needs `fp < 0`, and no sampled input had a later sign change after a negative start residual. |
| plate.rs:399 col 31 | `>` to `>=` | Only reached with `fp < 0`, where `f == 0` gives the bracket `[kp, k]` that `bisect` closes at its `fb == 0` check with the value `k` that the next pass returns at line 396. |
| plate.rs:399 col 49 | `>` to `>=` | `fp == 0` returns on line 396 before this test. |
| plate.rs:399 col 64 | `<` to `<=` | An exact zero `f` gives the bracket `[kp, k]`, and `bisect` returns `k` at its `fb == 0` check, the value the next pass returns at line 396. |
| plate.rs:400 col 30 | `<` to `<=` | `fp == 0` returned on line 396, so `fp` is not zero here. |
| plate.rs:400 col 30 | `<` to `==` | `fp` is not zero and every bracket found starts with a positive `fp` (399 col 16), so both forms give `-1`. |
| solve.rs:51 col 22 | `<` to `<=` | Both signed zeros of `fa` return at line 45 (`fa == ZERO`), and NaN fails both forms. |
| solve.rs:51 col 38 | `>` to `>=` | Both signed zeros of `fb` return at line 48 (`fb == ZERO`), and NaN fails both forms. |

## Mutants with a test run over 120 seconds (10)

None of these loops of `plate_k_compression_clamped` has an iteration limit; the code is not changed in this row.

| Location | Mutation | Iteration limit |
|---|---|---|
| plate.rs:301 col 14 | `-` to `+` | No limit: `hi + lo > 256` stays true when the interval closes, so the loop never ends for `lo > 128`. |
| plate.rs:301 col 14 | `-` to `/` | No limit in the loop: the narrowing stops at `hi / lo <= 256`, then the scan visits up to about `255 lo` modes (bounded only by `hi < 2/EPSILON`). |
| plate.rs:301 col 19 | `>` to `<` | No limit: once the width is below 256 the loop runs on, and a width of 0 never changes. |
| plate.rs:301 col 19 | `>` to `==` | No limit: the narrowing is skipped unless the width is 256, so the scan visits about `0.24 alpha` modes. |
| plate.rs:302 col 29 | `-` to `+` | No limit: `mid` can pass `hi`, and `hi = mid` or `lo = mid + 1` need not shrink the interval. |
| plate.rs:302 col 29 | `-` to `/` | No limit: `lo` grows by about `hi / (2 lo)` per pass, so the pass count grows with `alpha`. |
| plate.rs:302 col 35 | `*` to `+` | No limit: `mid` becomes `hi`, and `hi = mid` leaves the interval unchanged. |
| plate.rs:311 col 13 | `<=` to `>` | No limit: when `lo + 1 > hi` the loop runs while `m > hi`, and `m` only grows. |
| plate.rs:314 col 15 | `+` to `*` | No limit: `m` stays the same, so `m <= hi` stays true. |
| plate.rs:314 col 15 | `+` to `-` | No limit: `m` falls, so `m <= hi` stays true unless `clamped_k` returns an error for `m <= 0`. |
