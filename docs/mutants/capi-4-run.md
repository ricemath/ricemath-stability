Previously uncaught: 2; killed by this row with no_std: 1; equivalent: 0; unviable with no_std: 1.

| Location | Mutation | Checkable reason |
|---|---|---|
| `capi/src/lib.rs:177`, no_std `run` | Return `None` | With `--no-default-features`, `call` maps `None` to panic code 5, so the new paired execution-boundary tests reject it because valid core calls require status 0 and matching output bits. |
| `capi/src/lib.rs:177`, no_std `run` | Return `Some(Ok(Default::default()))` | Compiling this body fails with E0277 because generic `T` has no `Default` bound. |

Neither replacement is equivalent across supported feature configurations.
Default-feature scans report both as MISSED because the entire function is
excluded by `#[cfg(not(feature = "std"))]`; tests cannot observe an excluded body.
The compile failure is unviable, rather than a runtime test kill.

The new `capi/tests/mutants_4_run.rs` tests compare both f64/f32 output bit patterns
of `stability_functions` against the core at the included zero boundary and an
interior point. At the excluded upper boundary they require the exact error
code, core field and reason, unchanged outputs and cleared unused detail fields.
They also check omitted detail, null second-output precedence, and every exported
kind and kind name with and without argument-position bits.

| Timeout location | Mutation | Loop limit |
|---|---|---|
| `capi/src/lib.rs:120`, `copy_text` | Replace `end -= 1` with `end /= 1` | Division by one leaves `end` unchanged when it is inside a UTF-8 character, so the mutated loop has no limit and cannot terminate for that input. |

The real loop decreases `end` until a UTF-8 boundary, taking at most three
decrements for a valid Rust string. The existing private
`copy_text_short_buffers_and_utf8_boundary` test exercises the stuck mutated
case and covers zero, one-byte, truncated, exact-fit and UTF-8 buffers, including
the final NUL. No production defect was found or changed.

Validation uses cargo-mutants 27.1.0, offline, with two workers to obey the
repository CPU limit:

```sh
CARGO_NET_OFFLINE=true nice -n 10 cargo mutants -p ricemath-stability-capi -f capi/src/lib.rs --no-shuffle -j 2 -o target/mutants-capi-4
CARGO_NET_OFFLINE=true nice -n 10 cargo mutants --no-config -p ricemath-stability-capi -f capi/src/lib.rs --no-shuffle -j 2 --jobserver-tasks 2 --no-default-features -F 'replace run ->' --cargo-test-arg=--test --cargo-test-arg=mutants_4_run --caught --unviable -o target/mutants-capi-4-nostd
nice -n 10 cargo test --offline --locked -j 2 -p ricemath-stability-capi --test mutants_4_run
nice -n 10 cargo test --offline --locked -j 2 -p ricemath-stability-capi --no-default-features
nice -n 10 cargo test --offline --locked -j 2 --workspace
nice -n 10 tools/gate.sh
```

All three new tests pass in both feature modes in 0.00 seconds.

The targeted no_std scan tested five mutants: two caught, one unviable and two
MISSED in the std-only `run` body:

| Location | Mutation | Checkable reason |
|---|---|---|
| `capi/src/lib.rs:172`, std `run` | Return `None` | `#[cfg(feature = "std")]` excludes this body in the no_std scan, while the default-feature tests require successful paired core results rather than panic code 5. |
| `capi/src/lib.rs:172`, std `run` | Return `Some(Ok(Default::default()))` | This body is excluded in the no_std scan, while compiling it with std rejects the replacement because generic `T` has no `Default` bound. |

The other caught mutant deletes `code` in `Fault::detail`; the exact detail-code
assertions reject it. The no_std `None` replacement was caught using only the new
integration test target; no existing helper test was needed.

The initial full default-feature scan tested 48 mutants: 41 caught, two MISSED
(the excluded no_std entries above), four unviable and one `copy_text` TIMEOUT.

The final full scan, using output directory `target/mutants-capi-4-final` and
`--jobserver-tasks 2`, reproduced the initial totals: 48 tested, 41 caught,
two MISSED, four unviable and one TIMEOUT. Workspace tests, the complete C API
no_std suite and clippy pass.

The gate cannot reach `GATE GREEN` in this environment: it exits 1 at
`XLL: UDF harness under wine`, where wineserver cannot create
`/run/user/1000/wine/server-fc02-138b34f1` on the read-only filesystem.
All preceding steps passed, including workspace/no_std tests, clippy, C checks,
Go checks and cross-builds, WebAssembly replay, Python and Perl tests, MATLAB
replay, and XLL cross-build and lint checks. The first attempt also hit a transient
one-second prerequisite subprocess timeout; the next two attempts passed all
66 prerequisite tests and reached Wine.

The gate was run with writable caches under `target/` using `XDG_CACHE_HOME`,
`STATICCHECK_CACHE`, `GOLANGCI_LINT_CACHE` and `GOCACHE`. A final full retry also
set `XDG_RUNTIME_DIR` to a writable `target/runtime` directory, but Wine still
selected the read-only runtime path above. No gate check was skipped or weakened.
The remaining validation is the Wine harness and subsequent gate steps on an
environment with a writable Wine runtime directory. No production source was
changed; the only additions are the new integration tests, this report and the
required worker notes.
