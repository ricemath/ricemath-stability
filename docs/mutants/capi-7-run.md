Previously uncaught: 2; killed by this row with no_std: 1; equivalent: 0; unviable with no_std: 1.

| Location | Mutation | Checkable reason |
|---|---|---|
| `capi/src/lib.rs:177`, no_std `run` | Return `None` | With no_std enabled, `pair_f64_run_boundary` and `pair_f32_run_boundary` require code 0 and both core result bit patterns, whereas `call` maps `None` to code 5. |
| `capi/src/lib.rs:177`, no_std `run` | Return `Some(Ok(Default::default()))` | Enabling this body makes the replacement fail compilation because generic `T` has no `Default` bound. |

Neither replacement is equivalent across supported configurations. The
requested default-feature scan excludes this body through
`#[cfg(not(feature = "std"))]`, so its two MISSED results are coverage gaps
between feature configurations. A test cannot execute an excluded body.
The default-value replacement is unviable when enabled, rather than a
runtime test kill. Production code and feature settings remain unchanged.

`capi/tests/mutants_7_run.rs` compares exported f64 and f32 paired stability
functions with the core at zero and an interior load. Tests assert exact
output bits, return codes, kind names, every detail member and set bits,
and optional null detail. At the excluded upper bound they check the core
error field and reason and unchanged outputs. A null second output checks
pointer-error precedence and the precise argument position. The third test
checks all kind names and an unknown kind with and without position bits.
The same three tests run in both feature modes.

| Timeout location | Mutation | Loop limit |
|---|---|---|
| `capi/src/lib.rs:120`, `copy_text` | Replace `end -= 1` with `end /= 1` | Division by one preserves a non-boundary UTF-8 index forever, and the loop has no iteration limit. |

The original decrement reaches a UTF-8 boundary in at most three steps.
The existing private `copy_text_short_buffers_and_utf8_boundary` test covers
empty and one-byte buffers, exact-fit text, truncation, final NUL and a
partial UTF-8 character that exposes this timeout. No additional private
helper test is needed. No production defect was found or changed.

Validation commands (cargo-mutants 27.1.0):

```sh
CARGO_NET_OFFLINE=true CARGO_BUILD_JOBS=2 nice -n 10 cargo mutants -p ricemath-stability-capi -f capi/src/lib.rs --no-shuffle -j 4 -o target/mutants-capi-7
CARGO_NET_OFFLINE=true CARGO_BUILD_JOBS=2 nice -n 10 cargo mutants --no-config -p ricemath-stability-capi -f capi/src/lib.rs --no-shuffle -j 2 --jobserver-tasks 2 --no-default-features -F 'replace run ->' --cargo-test-arg=--test --cargo-test-arg=mutants_7_run -o target/mutants-capi-7-nostd
nice -n 10 cargo test --offline --locked -j 2 -p ricemath-stability-capi --test mutants_7_run
nice -n 10 cargo test --offline --locked -j 2 -p ricemath-stability-capi --test mutants_7_run --no-default-features
nice -n 10 tools/gate.sh
```

All three new tests pass in 0.00 seconds in each feature mode.

| Additional MISSED location in the no_std scan | Mutation | Checkable reason |
|---|---|---|
| `capi/src/lib.rs:172`, std `run` | Return `None` | The no_std scan excludes this body, while enabling std makes the new paired-output tests require code 0 instead of code 5. |
| `capi/src/lib.rs:172`, std `run` | Return `Some(Ok(Default::default()))` | The no_std scan excludes this body, while enabling std rejects the replacement because generic `T` has no `Default` bound. |

The targeted no_std scan, restricted to the new integration target, reports
five tested: two caught, one unviable and two MISSED in the excluded std
body. One caught mutation is the listed no_std `run` returning `None`;
the other deletes `code` from `Fault::detail`. This proves the new tests
alone detect the executable listed mutant. The generic Default replacement
is unviable as described above.

Both full scans report 48 tested: 41 caught, two MISSED, four unviable,
and one TIMEOUT. Every MISSED entry is documented above. Workspace tests,
formatting, whitespace checks and focused default-feature clippy pass.
The first gate attempt hit the existing prerequisite invalid-JSON test's
one-second subprocess timeout under concurrent mutation load; the unchanged
gate was retried after mutation testing finished.

The gate uses writable directories under `target/` for `XDG_RUNTIME_DIR`,
`XDG_CACHE_HOME`, `GOCACHE`, `STATICCHECK_CACHE`, and `GOLANGCI_LINT_CACHE`.
No gate check is skipped or weakened. Only the new integration test, this
report and the required worker notes are added; production source, existing
tests, fixtures and dependencies are unchanged.

The gate retry exits 1 at `XLL: UDF harness under wine`: wineserver cannot
create `/run/user/1000/wine/server-802-1440206` on the read-only runtime
filesystem, even with a writable target-local `XDG_RUNTIME_DIR`. It does
not reach `GATE GREEN`. All preceding checks pass, including workspace
and no_std tests, documentation, lint checks, embedded and Go cross-builds,
C smoke checks, WebAssembly replay, Python and Perl suites, MATLAB checks,
and XLL build/lint. The XLL harness and subsequent gate stages require an
environment with a writable Wine server runtime; no protected path was
changed to bypass this limitation.
