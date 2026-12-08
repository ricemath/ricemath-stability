Previously uncaught: 2; killed by this row (no_std run): 1; equivalent: 0; unviable when its code is compiled: 1.

Both MISSED mutants are in the no_std `run` (`capi/src/lib.rs:176`, reported line 177). The
default-feature scan reports them as MISSED because `#[cfg(not(feature = "std"))]` removes the
mutated body from that build, so no test of that build can execute it. The gate runs
`cargo test --no-default-features`, which compiles this body and runs the new tests.

| Location | Mutation | Checkable reason |
|---|---|---|
| `capi/src/lib.rs:177`, no_std `run` | Return `None` | Killed in the no_std build: the three tests of `capi/tests/mutants_12_run.rs` require code 0 and the core output bits (also both outputs of `rm_stability_plate_k_compression`) on success, and the core invalid-input code `1 + 256` and field `alpha` on error, but `call` maps `None` to panic code 5 and writes no output. |
| `capi/src/lib.rs:177`, no_std `run` | Return `Some(Ok(Default::default()))` | Not equivalent but unviable: with the body compiled, the change does not build (`E0277`) because the generic `T` of `run` has no `Default` bound. |

| Timeout location | Mutation | Loop limit |
|---|---|---|
| `capi/src/lib.rs:120`, `copy_text` | Replace `end -= 1` with `end /= 1` | The `while !text.is_char_boundary(end)` loop has no iteration limit, and division by one keeps a non-boundary index, so the mutant loops forever. |

The real decrement reaches a UTF-8 char boundary in at most three steps, so the real code
stops. The existing private test `copy_text_short_buffers_and_utf8_boundary` copies `"é"` into
a two-byte buffer, which starts the loop at index 1 inside the character, so the mutant hangs
and the scan reports a TIMEOUT (the test does not pass), not a MISSED. No production code was
changed. No mutant showed a defect in the real code.

How the mutants were checked: the cargo-mutants command of the row could not be run in this
session, so each mutation was applied by hand at `capi/src/lib.rs:177`, the command
`cargo test --offline -p ricemath-stability-capi --no-default-features --test mutants_12_run`
was run, and the change was undone. The `None` mutant fails all three new tests; the `Default`
mutant fails to compile. The three new tests pass in 0.00 seconds with default features and
with `--no-default-features`.
