Previously uncaught: 2; killed by this row with no_std: 1; equivalent: 0; unviable with no_std: 1.

| Location | Mutation | Reason |
|---|---|---|
| `capi/src/lib.rs:177`, no_std `run` | Return `None` | With no_std enabled, `load_f64_run_boundary` and `load_f32_run_boundary` require successful core result bits, but `call` maps `None` to panic code 5. |
| `capi/src/lib.rs:177`, no_std `run` | Return `Some(Ok(Default::default()))` | Enabling this body rejects the replacement at compilation because generic `T` has no `Default` bound. |

Neither replacement is equivalent across supported configurations. Both remain
MISSED in the requested default-feature scan because
`#[cfg(not(feature = "std"))]` excludes their function body. Tests cannot
execute a body removed by conditional compilation. The default replacement
is unviable with no_std enabled, not a runtime kill.

The tests in `capi/tests/mutants_6_run.rs` compare exported f64 and f32
uniform-load amplification with the core at the included zero boundary and
an interior load. They check exact output bits, codes, kind names, cleared
detail fields and set bits, and optional null detail. At the excluded upper
boundary they compare the core error field and reason, verify unchanged
output, and check null-output precedence. `all_kind_names_ignore_argument_position`
checks every defined kind and an unknown kind through the exported helpers.
Both feature modes run the same tests.

The private `run_evaluates_once_and_preserves_nondefault_results` test already
checks closure evaluation and error payloads. No new private test or
production change is necessary.

| Timeout location | Mutation | Loop limit |
|---|---|---|
| `capi/src/lib.rs:120`, `copy_text` | Replace `end -= 1` with `end /= 1` | Division by one leaves a non-boundary UTF-8 index unchanged, so the mutated loop has no iteration limit and never terminates. |

The real decrement reaches a UTF-8 boundary in at most three iterations.
The existing private `copy_text_short_buffers_and_utf8_boundary` test covers
zero-length and one-byte buffers, exact-fit text, truncation, trailing NUL,
and a partial UTF-8 character that triggers this timeout. The mutation has
an unbounded loop; the production implementation does not. No production
defect was found or changed.

Validation commands (cargo-mutants 27.1.0):

```sh
CARGO_NET_OFFLINE=true nice -n 10 cargo mutants -p ricemath-stability-capi -f capi/src/lib.rs --no-shuffle -j 4 -o target/mutants-capi-6
CARGO_NET_OFFLINE=true nice -n 10 cargo mutants --no-config -p ricemath-stability-capi -f capi/src/lib.rs --no-shuffle -j 2 --jobserver-tasks 2 --no-default-features -F 'replace run ->' --cargo-test-arg=--test --cargo-test-arg=mutants_6_run -o target/mutants-capi-6-no-std
nice -n 10 cargo test --offline --locked -j 2 -p ricemath-stability-capi --test mutants_6_run
nice -n 10 cargo test --offline --locked -j 2 -p ricemath-stability-capi --test mutants_6_run --no-default-features
nice -n 10 tools/gate.sh
```

All three new tests pass in 0.00 seconds in each feature mode.

The initial full scan reports 48 tested: 41 caught, two MISSED, four
unviable, and one TIMEOUT. Both MISSED entries appear in the first table.
The targeted no_std scan, using only the new integration target, reports
five tested: two caught, one unviable, and two MISSED in the excluded std
body. The second caught mutant deletes `code` from `Fault::detail`.

| Additional MISSED location in no_std scan | Mutation | Reason |
|---|---|---|
| `capi/src/lib.rs:172`, std `run` | Return `None` | The no_std scan excludes this body, while the new default-feature load tests require success code 0 instead of panic code 5. |
| `capi/src/lib.rs:172`, std `run` | Return `Some(Ok(Default::default()))` | The no_std scan excludes this body, while enabling it rejects the replacement because generic `T` has no `Default` bound. |

An extra no_std clippy check finds the existing `unnecessary_wraps` warning
in `capi/src/lib.rs:176`; it is outside this tests-only scope. The project
gate runs workspace clippy with default features.

The final full scan reproduces the initial totals: 48 tested, 41 caught,
two MISSED, four unviable, and one TIMEOUT. Every MISSED entry is documented
above. `cargo test --offline --locked -j 2 --workspace` passes. Formatting,
default-feature workspace clippy, and lint standard v1 pass.

The gate retry exits 1 at `XLL: UDF harness under wine`: wineserver cannot
create its server directory under `/run/user/1001/wine` because that runtime
filesystem is read-only. It does not reach `GATE GREEN`. All preceding
checks pass, including workspace tests and clippy, C lint and smoke checks,
Rust and Go cross-builds, WebAssembly replay, Python and Perl suites,
MATLAB replay, and XLL build and lint. The remaining validation requires a
writable Wine runtime for the XLL harness and subsequent gate steps.

The gate used writable caches under `target/` via `XDG_CACHE_HOME`,
`GOCACHE`, `STATICCHECK_CACHE`, and `GOLANGCI_LINT_CACHE`. No gate check was
skipped or weakened. Its first attempt hit the existing prerequisite
`invalid JSON fails release validation` scenario's one-second subprocess
timeout under concurrent mutation load; the retry passed all 66 scenarios.

Only the new integration tests, this report, and the required worker notes
were added. Production source, existing tests, fixtures, dependencies,
and gate configuration were not changed.
