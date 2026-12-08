Mutants not caught before this row: 12; killed by this row: 0; listed as equivalent: 11 (and 1 not equivalent but not killed: src/plate.rs:301:19 `>` to `>=`, see below).

# Mutants of src/plate.rs and src/solve.rs (row 7)

Source: cargo-mutants 27.1.0 at commit 443c3a7d02, run again at the head of this row. The line numbers are those of `src/` at the
head of this row (this row changes no line of `src/` outside a `#[cfg(test)]` module).

## Equivalent mutants (MISSED)

| Location | Mutation | Why no test can tell it from the real code |
|---|---|---|
| src/solve.rs:51:22 (`bisect`) | `fa < 0` to `fa <= 0` | Line 45 already returns when `fa == 0` (also for `-0.0`), and `NaN <= 0` is false like `NaN < 0`, so the two comparisons agree on every value that reaches line 51. |
| src/solve.rs:51:38 (`bisect`) | `fb > 0` to `fb >= 0` | Line 48 already returns when `fb == 0` (also for `-0.0`), and `NaN >= 0` is false like `NaN > 0`, so the two comparisons agree on every value that reaches line 51. |
| src/plate.rs:310:20 (`plate_k_compression_clamped`) | `lo + 1` to `lo * 1` | The scan then starts at `m = lo`, which evaluates the same `k` as `best` again, and `smaller` keeps the first pair on equal coefficients, so the result is unchanged. |
| src/plate.rs:399:16 (`plate_k_compression_free_edge`) | `fp < 0` to `fp <= 0` | Line 396 returns before line 399 when `fp == 0`, so `fp` is never 0 at line 399. |
| src/plate.rs:399:16 (`plate_k_compression_free_edge`) | `fp < 0` to `fp == 0` | The negative-to-positive branch is never reached: an input whose first residual is negative has no sign change in the interval and ends in the `alpha` error (test `free_edge_negative_first_residual_has_no_root_in_the_interval`, fixture error rows `a0.1n0.3`, `a0.1n0.5`, `a0.5n0.5`). |
| src/plate.rs:399:31 (`plate_k_compression_free_edge`) | `f > 0` to `f == 0` | The clause needs `fp < 0`, which is never followed by a sign change (same fact as the row above), so the first clause is false in both codes on every input that has a root. |
| src/plate.rs:399:31 (`plate_k_compression_free_edge`) | `f > 0` to `f >= 0` | The clause needs `fp < 0`, which is never followed by a sign change; and an interior `f == 0` gives `k` in both codes (the real code returns `kp = k` at line 397 on the next step, the mutant gets `k` from `bisect` at its line 48). |
| src/plate.rs:399:49 (`plate_k_compression_free_edge`) | `fp > 0` to `fp >= 0` | Line 396 returns before line 399 when `fp == 0`, so `fp` is never 0 at line 399. |
| src/plate.rs:399:64 (`plate_k_compression_free_edge`) | `f < 0` to `f <= 0` | An interior `f == 0` gives `k` in both codes (line 397 on the next step, or `bisect` line 48 for the mutant); only `f == 0` exactly at the last sample `k = hi` differs, where `b` is near `pi` and the term `b u^2 tanh(a) cos(b)` is not 0, so that bit pattern is not reached. |
| src/plate.rs:400:30 (`plate_k_compression_free_edge`) | `fp < 0` to `fp <= 0` | Line 396 returns before line 400 when `fp == 0`, so `fp` is never 0 at line 400. |
| src/plate.rs:400:30 (`plate_k_compression_free_edge`) | `fp < 0` to `fp == 0` | `sign` differs only when `fp < 0` at a sign change, and the negative-to-positive branch is never reached (see line 399 col 16). |

The fact "a negative first residual has no root in the interval" is measured, not proved: the
test scans `alpha` in `(0, 1]` and `nu` in `[0, 1/2]`, and a scratch scan of `alpha` in
`(0.05, 2.05]` with `nu` steps of 0.01 found no counterexample. For large `alpha` the first
residual is positive, because near `k = 1/alpha^2` its sign is that of
`(2 - nu)^2 tanh(a) - a nu^2` with `a` near `sqrt(2) pi/alpha`.

## Not equivalent, not killed

| Location | Mutation | Why no test kills it in this row |
|---|---|---|
| src/plate.rs:301:19 (`plate_k_compression_clamped`) | `hi - lo > 256` to `>=` | In `f64` a scan of 2400 `alpha` in `[1e3, 1e9]` found the same bits, but in `f32` the extra halving at a window of exactly 256 modes gives other bits for `alpha` = 2214571.25, 4417397, 4418650.5, 8813866 and 8816367, because `clamped_k` in `f32` is not unimodal in `m` at the last bit for these modes; the real result is then itself not the minimum (see the defect below), so a test that kills the mutant must pin defective bits, which this row does not do. |

## Defect found (not fixed in this row)

src/plate.rs:301-306 (`plate_k_compression_clamped`) in `f32` for long plates: the narrowing loop
compares `clamped_k(alpha, mid)` with `clamped_k(alpha, mid + 1)`, which differ only by rounding
noise near the flat minimum, so it can keep the wrong half. For `alpha = 2214571.25_f32` the
function returns `k = 6.9831133` at `m = 3230098`, but `clamped_k` in `f32` at the `f64` optimal
mode `m = 3351217` gives `6.970905`, which is smaller (the same holds for the other four `alpha`
above). The `f64` path was not seen to have this fault.

## Mutants with a test run over 120 seconds (TIMEOUT)

None of the two `while` loops of `plate_k_compression_clamped` (lines 301 and 311) has an
iteration limit: each one ends only by its condition or by an error of `clamped_k`.

| Location | Mutation | Does a limit stop the loop? |
|---|---|---|
| src/plate.rs:301:14 | `hi - lo` to `hi + lo` | No. When `hi == lo` and `hi + lo > 256`, `mid = lo`, and `hi = mid` does not change the state, so the loop runs with no end. |
| src/plate.rs:301:14 | `hi - lo` to `hi / lo` | No limit, but the loop ends: each step sets `hi = mid` or `lo = mid + 1` with `lo <= mid < hi` while `hi / lo > 256`; the run is slow because the scan at line 311 then covers up to `256 lo` modes. |
| src/plate.rs:301:19 | `>` to `<` | No. For a small window the loop runs; at `hi == lo` with `k(lo) <= k(lo + 1)` the state does not change, so the loop runs with no end. |
| src/plate.rs:301:19 | `>` to `==` | No limit, but the loop ends: it runs only while `hi - lo == 256` and one step changes the window; for a larger window the scan at line 311 visits every mode, which is slow for large `alpha`. |
| src/plate.rs:302:29 | `hi - lo` to `hi + lo` | No. `mid` can pass `hi`, so `hi = mid` can grow the window; the loop ends only if `lo` passes `hi` or `clamped_k` gives `NotFinite` for a very large mode. |
| src/plate.rs:302:29 | `hi - lo` to `hi / lo` | No limit, but the loop ends: `mid` moves by at least 0 and `lo = mid + 1` or `hi = mid` shrinks the window; it can need about `hi - lo` steps of two root searches each, which is slow. |
| src/plate.rs:302:35 | `(hi - lo) * 0.5` to `(hi - lo) + 0.5` | No. `mid = hi`; when `k(hi) <= k(hi + 1)`, `hi = mid` does not change the state, so the loop runs with no end. |
| src/plate.rs:311:13 | `m <= hi` to `m > hi` | No. When `lo + 1 > hi` the loop runs and `m` only grows, so it ends only when `m + 1 == m` in the float type or `clamped_k` fails. |
| src/plate.rs:314:15 | `m + 1` to `m * 1` | No. `m` never changes, so the loop runs with no end. |
| src/plate.rs:314:15 | `m + 1` to `m - 1` | No limit; `m` falls to 0, where `clamped_k` gives `NotFinite` (division by `q = 0`), so the loop ends after about `lo` root searches, which is slow for large `alpha`. |

These loops have no iteration limit in the real code. The real code is correct (the conditions
end each loop), so this row changes no code; the locations are given in the answer of the row.
