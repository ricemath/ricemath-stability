# capi: the C library

The C library of ricemath-stability. The full page is `docs/c-api.md`.

## Number types

Each function with real inputs has four forms:

- `rm_stability_NAME` takes and gives `double`.
- `rm_stability_NAME_f32` takes and gives `float`.
- `rm_stability_NAME_ratio` takes an `rm_ratio` (`{ int64_t num; int64_t den; }`) for each real input.
  Each ratio is rounded one time to `double`. A denominator of 0 is an error.
- `rm_stability_NAME_i64` takes an `int64_t` for each real input. C changes an `int64_t` to `double`
  with no message, also above 2^53, and the low digits are lost. This form gives an error for an integer that
  `double` cannot hold (2^53 + 1 for example). An `int32_t` goes into it with no loss.

`_ratio` and `_i64` give a `double`, the same as the plain function. They are in the optional header
`ricemath_stability_forms.h`.

Example: `rm_stability_euler_load_i64(200000000000, 1, 4, &out, 0)` gives the same `out` as
`rm_stability_euler_load(2e11, 1.0, 4.0, &out, 0)`.

The functions with a list, a structure or an array as input are not in the C library, so they have no
such form here. The list of the forms is `docs/number-forms.tsv`; `python3 -I tools/gen_capi_forms.py`
writes the `_ratio` and `_i64` functions from it (`--check` compares them).
