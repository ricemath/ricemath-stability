Previously uncaught: 2; killed by this row with no_std: 1; equivalent: 0; unviable with no_std: 1.

| Location | Mutation | Checkable reason |
|---|---|---|
| `capi/src/lib.rs:177`, no_std `run` | Return `None` | In a no-default-features build, `call` converts `None` to panic code 5, which the new `point_load_f64_limits` and `point_load_f32_limits` tests reject because successful core calls require code 0 and matching output bits. |
| `capi/src/lib.rs:177`, no_std `run` | Return `Some(Ok(Default::default()))` | When this function is compiled, its unconstrained generic `T` does not implement `Default`, so the replacement fails compilation with E0277. |

Neither mutant is equivalent across supported feature configurations. Both remain
MISSED in the requested default-feature scan because `#[cfg(not(feature = "std"))]`
excludes their entire function. A test cannot observe an excluded function body.
The no_std scan distinguishes a caught mutant from an unviable mutant; it would
be incorrect to claim that a runtime test killed the latter or that it is an
equivalent implementation. No production bounds or feature settings were changed.

The new integration tests in `capi/tests/mutants_3_run.rs` check f64 and f32
point-load amplification at the accepted zero-load boundary and at an interior
load, comparing output bits against the core crate. They check the excluded Euler
limit, unchanged output on error, exact numeric status, exported kind and kind
name, all detail fields and set bits, padded strings, omitted detail, and null
output precedence. The private test
`run_evaluates_once_and_preserves_nondefault_results` checks closure evaluation
and preservation of a result without `Default` and a convergence-error payload
in both feature modes. Existing tests cover every kind name and text-copy buffer
lengths, including zero length, one byte, exact length and UTF-8 truncation.

| Timeout location | Mutation | Loop limit |
|---|---|---|
| `capi/src/lib.rs:120`, `copy_text` | Replace `end -= 1` with `end /= 1` | Division by 1 leaves `end` unchanged at a non-boundary UTF-8 byte, so the mutated loop has no limit and never terminates for that input. |

The real loop decreases `end` to a UTF-8 boundary, requiring at most three
decrements for valid Rust strings. The existing
`copy_text_short_buffers_and_utf8_boundary` test reaches the nonterminating
mutated case. No defect in the original production code was found.

Validation uses cargo-mutants 27.1.0, offline, with two workers to respect the
project CPU limit:

```sh
CARGO_NET_OFFLINE=true nice -n 10 cargo mutants -p ricemath-stability-capi -f capi/src/lib.rs --no-shuffle -j 2 -o target/mutants-capi-3
CARGO_NET_OFFLINE=true nice -n 10 cargo mutants --no-config -p ricemath-stability-capi -f capi/src/lib.rs --no-shuffle -j 2 --jobserver-tasks 2 --no-default-features -F 'replace run ->' --cargo-test-arg=--test --cargo-test-arg=mutants_3_run -o target/mutants-capi-3-nostd
nice -n 10 cargo test --offline --locked -j 2 -p ricemath-stability-capi --test mutants_3_run
nice -n 10 cargo test --offline --locked -j 2 -p ricemath-stability-capi --no-default-features
nice -n 10 tools/gate.sh
```

The initial default-feature scan reports 48 mutants: 41 caught, the two MISSED
entries above, four unviable, and the one `copy_text` TIMEOUT above.

The focused no_std scan reports five mutants: two caught, one unviable, and two
MISSED replacements in the std-only `run` at `capi/src/lib.rs:172`:

| Location | Mutation | Checkable reason |
|---|---|---|
| `capi/src/lib.rs:172`, std `run` | Return `None` | `#[cfg(feature = "std")]` excludes this body during the no_std scan, while the default-feature C tests require success from valid core inputs. |
| `capi/src/lib.rs:172`, std `run` | Return `Some(Ok(Default::default()))` | The std body is excluded during the no_std scan, while compiling it with default features rejects this replacement because generic `T` has no `Default` bound. |

These additional MISSED entries are configuration exclusions, not equivalent
implementations. Both feature configurations are needed to assess `run`.

The final default-feature scan reproduced the initial counts: 48 tested,
41 caught, two MISSED, four unviable and one TIMEOUT. The new integration tests
and the private helper test pass in both feature modes in 0.00 seconds each.
The complete no-default-features C API suite also passes.

The project gate exited 1 at the XLL clang-tidy step, so it did not reach
`GATE GREEN`. `misc-include-cleaner` reports missing direct headers for `size_t`
in `excel-xll/src/xll.c:70` and `excel-xll/tests/harness.c:41`. Neither file is
changed by this row, and both are outside its permitted file set. All preceding
gate steps passed, including workspace tests, no_std tests, clippy, C smoke
tests, Go checks, WebAssembly replay, Python tests, Perl tests and Octave replay.
The gate used writable caches under `target/` via `XDG_CACHE_HOME`,
`STATICCHECK_CACHE`, `GOLANGCI_LINT_CACHE` and `GOCACHE`.
