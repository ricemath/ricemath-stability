Mutants not caught before this row: 2; killed by this row: 1 (the `None` mutant, by the `--no-default-features` test of `mutants_13_run.rs` plus the new `mutants_14_run.rs`); listed as equivalent: 1.

Both MISSED mutants are in the `no_std` form of `run` (`capi/src/lib.rs:176`, body at line 177), which `#[cfg(not(feature = "std"))]` removes from the default scanned build.

| Location | Mutation | Reason |
|---|---|---|
| `capi/src/lib.rs:177`, `run` | `None` | `call` maps `None` to the panic code 5; the tests need code 0 and the core output bits, so it fails in the `no_std` build. |
| `capi/src/lib.rs:177`, `run` | `Some(Ok(Default::default()))` | Equivalent: `T` has no `Default` bound, so the changed code does not compile (`E0277`) and no test can run it. |

| Timeout location | Mutation | Loop limit |
|---|---|---|
| `capi/src/lib.rs:120`, `copy_text` | `end -= 1` to `end /= 1` | None: `while !text.is_char_boundary(end)` has no limit, and `end /= 1` leaves `end` unchanged, so the loop does not stop inside a multi-byte character. The real decrement stops after at most 3 steps. |
