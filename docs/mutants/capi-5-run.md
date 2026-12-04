Previously uncaught: 2; killed by this row with no_std: 1; equivalent: 0; unviable with no_std: 1.

| Location | Mutation | Reason |
|---|---|---|
| `capi/src/lib.rs:176`, no_std `run` | Return `None` | The new scalar tests require successful output bits matching the core, while `call` maps `None` to panic status 5. |
| `capi/src/lib.rs:176`, no_std `run` | Return `Some(Ok(Default::default()))` | Compiling this replacement with no_std fails because generic `T` has no `Default` bound. |

Neither mutation is equivalent across supported feature configurations.
The default-feature scan excludes this function with
`#[cfg(not(feature = "std"))]`, so both replacements remain MISSED there;
tests cannot execute code excluded at compilation. The second replacement
is unviable, not a runtime test kill.

The new tests in `capi/tests/mutants_5_run.rs` check f64 and f32 scalar success,
omitted detail, the excluded zero-length boundary, finite-input overflow,
and null-output precedence. They compare successful output bits and error
payloads with the core crate, and check exact codes, kind names, all detail
fields and set bits, text padding, and output preservation on failure.
`every_exported_kind_with_position_bits` checks all defined kinds and an
unknown kind through the exported functions.

| Timeout location | Mutation | Loop limit |
|---|---|---|
| `capi/src/lib.rs:122`, `copy_text` | Replace `end -= 1` with `end /= 1` | Division by one cannot advance an index inside a UTF-8 character, so the mutated loop has no iteration limit and never terminates for that input. |

The real loop decreases `end` to a UTF-8 boundary in at most three steps.
The existing private `copy_text_short_buffers_and_utf8_boundary` test
exercises this case, zero-length and one-byte buffers, truncation, exact-fit
text, and the final NUL. No production defect was found or changed.

Validation results will be recorded after the runs finish.
