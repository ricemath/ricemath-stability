37 mutants not caught before this row; killed by this row: not measured (cargo-mutants did not run in this session); listed as equivalent: 10.

Tests: `tests/mutants_1_plate_euler.rs` and the `#[cfg(test)]` module of `src/plate.rs`. Lines may have moved; each place is named by function and operator.

## Equivalent mutants

| Location | Mutation | Why no test can tell it |
|---|---|---|
| `plate_k_compression_clamped`, `lo` | `/` to `*` | The minimum of k lies near `m = 1.51 alpha`, inside both `[alpha/0.7, alpha/0.6]` and `[0.7 alpha, alpha/0.6]`; a wider bracket gives the same `[k, m]`. |
| `plate_k_compression_clamped`, `>` to `>=` in the loop test | `>` to `>=` | A range of exactly 256 gives the same result by the binary search and by the linear scan. |
| `plate_k_compression_clamped`, `lo = mid + 1` | `+` to `*`; `+` to `-` | `lo = mid` or `lo = mid - 1` keeps the minimum in the bracket and the scan after the loop gives the same pair. |
| `plate_k_compression_clamped`, `m = lo + 1` | `+` to `*` | `m = lo` repeats the first candidate, and an equal coefficient keeps the first pair in `smaller`. |
| `plate_k_compression_free_edge`, `fp < 0` in the sign test | `<` to `<=` | `fp == 0` returns at the line before, so `fp` is never zero here. |
| same line, `fp > 0` | `>` to `>=` | Same reason: `fp` is never zero. |
| same line, `f < 0` | `<` to `<=` | An exact zero `f` returns `k` at the next step through `fp == 0`, with the same value. |
| `plate_k_compression_free_edge`, `fp < 0` in `sign` | `<` to `<=` | `fp` is never zero here. |
| `plate_k_compression_free_edge`, `sign * f` | `*` to `/` | `bisect` reads only the sign of its function, and `sign / f` has the sign of `sign * f` for every finite nonzero `f`. |

## Killed by a test, by name

- `stepped_column_factor` (two mutants): `stepped_column_equal_loads_give_the_cantilever_load`.
- `euler_load_foundation` (lines 176 to 179): `foundation_picks_each_neighbour_and_keeps_the_lower_on_a_tie`, including an exact tie.
- `smaller`: `smaller_keeps_the_first_pair_on_equal_coefficients`.
- `clamped_k` `*` to `+`: `clamped_plate_overflow_boundary_of_the_leading_term`.
- `plate_k_compression_clamped` loop tests: `clamped_plate_long_limit_and_half_wave_number` (alpha up to 1e9; a linear scan or a crawling search does not end in time).
- `plate_k_compression_free_edge` sign tests: `free_edge_coefficient_falls_with_alpha_and_with_poisson_ratio`.

## Not killed

`plate_k_compression_free_edge`, `step == 64` to `!=`: the changed code probes `hi` instead of `kp * ratio` for steps 2 to 63. It differs only if a bracket holds more than one root; no input found shows that.

## Timeouts

| Location | Mutation | Iteration limit? |
|---|---|---|
| `plate_k_compression_clamped`, `hi - lo > 256` | `-` to `+`; `>` to `<` | No limit. With `hi + lo`, the loop runs while the sum exceeds 256 and `hi = mid` stalls at `hi == lo`, so it does not end. |
| `plate_k_compression_clamped`, `mid` line | `-` to `+`; `*` to `+` | No limit. `mid` stays at or above `hi`, so `lo` or `hi` does not close the range. |
| `plate_k_compression_clamped`, `while m <= hi` | `<=` to `>` | No limit. For `lo == hi` the loop runs with `m > hi` for ever, until `m + 1 == m`. |
| `plate_k_compression_clamped`, `m = m + 1` | `+` to `*` | No limit. `m * 1 == m`, so `m` does not change. |

The loops of `plate_k_compression_clamped` have no iteration limit; a changed line can make them run with no end. No code is changed in this row.
