Previously uncaught: 2; killed by this row with no_std: 1; equivalent: 0; unviable with no_std: 1.

| Location | Mutation | Checkable reason |
|---|---|---|
| `capi/src/lib.rs:177`, no_std `run` | Return `None` | With no_std enabled, `scalar_f64_run_boundary` and `scalar_f32_run_boundary` require code 0 and core output bits, while `call` maps `None` to code 5. |
| `capi/src/lib.rs:177`, no_std `run` | Return `Some(Ok(Default::default()))` | When this body is enabled, the replacement cannot compile because generic `T` has no `Default` bound. |

Neither mutation is equivalent across supported feature configurations.
The default-feature scan excludes this body with
`#[cfg(not(feature = "std"))]`, so both replacements appear MISSED there.
Tests cannot execute a body excluded by configuration. The default-value
replacement is unviable when enabled, not a runtime test kill.

The new integration tests compare exported f64 and f32 Euler load results
against the core crate bit for bit. They check zero at each input boundary,
a result overflow, exact positional status codes, kinds and names, unchanged
error outputs, optional null detail, null output precedence, every detail
member and set bits, and NUL termination with zero padding. A separate test
checks every kind name, an unknown kind and signed upper position bits.
Given/When/Then comments in `capi/tests/mutants_8_run.rs` identify these cases.

| Timeout location | Mutation | Loop limit |
|---|---|---|
| `capi/src/lib.rs:120`, `copy_text` | Replace `end -= 1` with `end /= 1` | Division by one preserves a non-boundary UTF-8 index forever and the loop has no iteration limit. |

The original decrement reaches a UTF-8 boundary in at most three steps.
The existing private `copy_text_short_buffers_and_utf8_boundary` test covers
zero and one-byte buffers, exact fit, final NUL, truncation and a partial
UTF-8 character that exposes the timeout. Production code is unchanged;
no defect in the original behavior was found.

Validation results will be recorded after the mutation scans and gate finish.
