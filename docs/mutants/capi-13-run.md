Mutants not caught before this row: 2; killed by this row: 1 (only in a `--no-default-features` test of the C package); listed as equivalent: 1.

Both MISSED mutants are in the `no_std` form of `run` (`capi/src/lib.rs:176`, body at line 177).
The default features include `std`, so `#[cfg(not(feature = "std"))]` removes this body from the
scanned build. The scan therefore reports both as MISSED again after this row.

| Location | Mutation | Result | Checkable reason |
|---|---|---|---|
| `capi/src/lib.rs:177`, `run` | `None` | Killed in the `no_std` build | `call` maps `None` to code 5, but `capi/tests/mutants_13_run.rs` requires code 0 and the core output bits. |
| `capi/src/lib.rs:177`, `run` | `Some(Ok(Default::default()))` | Equivalent | No build can run this change: `cfg` removes it with `std`, and without `std` it does not compile (`E0277`) because `T` has no `Default` bound. |

| Timeout location | Mutation | Loop limit |
|---|---|---|
| `capi/src/lib.rs:120`, `copy_text` | `end -= 1` to `end /= 1` | None: `while !text.is_char_boundary(end)` has no iteration limit, and division by 1 does not change `end`, so the changed loop does not stop inside a character. |

The real decrement stops after at most 3 steps, because index 0 is a character boundary and a
UTF-8 character has at most 4 bytes.

The gate does not run the C package without default features: its `--no-default-features` test
step names no package and tests only the root package. To check the `None` mutant, run
`cargo test --offline -p ricemath-stability-capi --no-default-features`.
