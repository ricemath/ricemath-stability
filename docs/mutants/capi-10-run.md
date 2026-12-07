Previously uncaught: 2; killed by this row (no_std run): 1; equivalent: 0; unviable when its code is compiled: 1.

The default-feature scan reports both mutants of the no_std `run` (`capi/src/lib.rs:176`,
reported line 177) as MISSED, because `#[cfg(not(feature = "std"))]` removes the mutated
body from that build. No runtime test can execute code that is not compiled. The gate runs
`cargo test --no-default-features`, which compiles this body.

| Location | Mutation | Checkable reason |
|---|---|---|
| `capi/src/lib.rs:177`, no_std `run` | Return `None` | Killed in the no_std build: `run_passes_core_success_f64` and `run_passes_core_success_f32` require code 0 and the core output bits, but `call` maps `None` to panic code 5 and writes no output. |
| `capi/src/lib.rs:177`, no_std `run` | Return `Some(Ok(Default::default()))` | Not equivalent but unviable: with the body compiled, the change does not build because the generic `T` of `run` has no `Default` bound. |

| Timeout location | Mutation | Loop limit |
|---|---|---|
| `capi/src/lib.rs:120`, `copy_text` | Replace `end -= 1` with `end /= 1` | The `while !text.is_char_boundary(end)` loop has no iteration limit, and division by one keeps a non-boundary index, so the mutant can loop forever. |

The real decrement reaches a UTF-8 char boundary in at most three steps, so the real
code stops. The existing private test `copy_text_short_buffers_and_utf8_boundary` in
`capi/src/lib.rs` drives the mutant into this loop with a cut multi-byte character, which
is why the scan reports a TIMEOUT and not a MISSED. No production code was changed.
No mutant showed a defect in the real code.

Results (cargo-mutants 27.1.0):

- Default scan, `CARGO_NET_OFFLINE=true cargo mutants -p ricemath-stability-capi -f capi/src/lib.rs --no-shuffle -j 4 -o target/mutants-capi-10`:
  48 mutants, 41 caught, 4 unviable, 1 timeout, 2 MISSED. The two MISSED are the no_std
  `run` mutants of the first table; the timeout is the `copy_text` mutant above.
- Targeted no_std scan, `cargo mutants --no-config -p ricemath-stability-capi -f capi/src/lib.rs --no-shuffle -j 2 --no-default-features -F 'replace run ->' --cargo-test-arg=--test --cargo-test-arg=mutants_10_run -o target/mutants-capi-10-nostd`:
  5 mutants, 2 caught, 1 unviable, 2 MISSED. The `None` mutant at line 177 is caught by
  `capi/tests/mutants_10_run.rs` alone; the `Default` mutant is unviable. The two MISSED are
  the std `run` mutants at line 172, whose body the no_std build removes; in the default
  build the same tests catch them.

The three new tests in `capi/tests/mutants_10_run.rs` pass in 0.00 seconds with default
features and with `--no-default-features`.
