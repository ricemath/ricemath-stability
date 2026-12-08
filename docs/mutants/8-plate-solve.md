Mutants not caught before: 12; killed by `tests/mutants_8_plate_solve.rs`: 3; equivalent: 9.

# Mutants of `src/plate.rs` and `src/solve.rs`

Line and column numbers are those of cargo-mutants 27.1.0.

## Killed

| Location | Mutation |
|---|---|
| `src/plate.rs:399:16` `plate_k_compression_free_edge` | `<` to `==` |
| `src/plate.rs:399:31` `plate_k_compression_free_edge` | `>` to `==` |
| `src/plate.rs:400:30` `plate_k_compression_free_edge` | `<` to `==` |

The tests use `nu = 0` and very short plates, where rounding of the residual makes it rise
through zero.

## Equivalent

| Location | Mutation | Why it is equal |
|---|---|---|
| `src/plate.rs:301:19` `plate_k_compression_clamped` | `>` to `>=` | At a width of exactly 256 the extra halving only drops modes far above the minimum, and the results of all 34 407 `f32` values of `alpha` with that width are bit-identical (for `f64` the rounding noise is smaller still). |
| `src/plate.rs:310:20` `plate_k_compression_clamped` | `+` to `*` | The scan then evaluates mode `lo` a second time, and `smaller` keeps the first of two equal coefficients. |
| `src/plate.rs:399:16` `plate_k_compression_free_edge` | `<` to `<=` | The `fp == T::ZERO` test just above has already returned, so `fp` is not zero here. |
| `src/plate.rs:399:49` `plate_k_compression_free_edge` | `>` to `>=` | The same earlier return means that `fp` is not zero here. |
| `src/plate.rs:399:31` `plate_k_compression_free_edge` | `>` to `>=` | When `f` is zero, `bisect` returns the end `k`, which the real code returns on the next step as `kp`; at the last step `k = hi` makes `b = pi`, where the residual is negative and not zero. |
| `src/plate.rs:399:64` `plate_k_compression_free_edge` | `<` to `<=` | When `f` is zero, `bisect` returns the end `k` as in the row above, and the residual at `hi` is not zero. |
| `src/plate.rs:400:30` `plate_k_compression_free_edge` | `<` to `<=` | `fp` is not zero here, because `fp == T::ZERO` has already returned. |
| `src/solve.rs:51:22` `bisect` | `<` to `<=` | `fa == T::ZERO` has already returned, so `fa` is not zero here. |
| `src/solve.rs:51:38` `bisect` | `>` to `>=` | `fb == T::ZERO` has already returned, so `fb` is not zero here. |

## Mutants with a test run over 120 seconds

None of the loops of `plate_k_compression_clamped` counts its iterations. The only counted loop
below it is the one in `bisect` (`MAX_STEPS`), which does not limit the loops that call it.

| Location | Mutation | Iteration limit that stops it |
|---|---|---|
| `src/plate.rs:301:14` | `-` to `+` | No: `hi + lo > 256` stays true after the interval has closed. |
| `src/plate.rs:301:14` | `-` to `/` | No counter: the halving loop is skipped for large `alpha`, and the scan ends at `hi` after about `0.24 alpha` modes. |
| `src/plate.rs:301:19` | `>` to `<` | No: a narrow interval can reach `hi = lo`, and then `hi = mid` changes nothing. |
| `src/plate.rs:301:19` | `>` to `==` | No counter: the halving loop is skipped for most `alpha`, and the scan ends at `hi`. |
| `src/plate.rs:302:29` | `-` to `+` | No: `mid` can reach a fixed point near `3 lo`, where `hi = mid` changes nothing. |
| `src/plate.rs:302:29` | `-` to `/` | No counter: `mid` is `lo`, so `lo` rises by one mode per pass until the interval closes. |
| `src/plate.rs:302:35` | `*` to `+` | No: `mid` is `hi`, so `hi = mid` changes nothing. |
| `src/plate.rs:311:13` | `<=` to `>` | No: when the condition is true at the start, `m` only grows and it stays true. |
| `src/plate.rs:314:15` | `+` to `*` | No: `m` does not change. |
| `src/plate.rs:314:15` | `+` to `-` | No counter: `m` falls until `clamped_k` returns an error at mode 0, after about `lo` passes. |
