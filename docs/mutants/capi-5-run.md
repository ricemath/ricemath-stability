Previously uncaught: 2; killed by this row with no_std: 1; equivalent: 0; unviable with no_std: 1.

| Location | Mutation | Reason |
|---|---|---|
| `capi/src/lib.rs:177`, no_std `run` | Return `None` | The new scalar tests require successful output bits matching the core, while `call` maps `None` to panic status 5. |
| `capi/src/lib.rs:177`, no_std `run` | Return `Some(Ok(Default::default()))` | Compiling this replacement with no_std fails because generic `T` has no `Default` bound. |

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
| `capi/src/lib.rs:120`, `copy_text` | Replace `end -= 1` with `end /= 1` | Division by one cannot advance an index inside a UTF-8 character, so the mutated loop has no iteration limit and never terminates for that input. |

The real loop decreases `end` to a UTF-8 boundary in at most three steps.
The existing private `copy_text_short_buffers_and_utf8_boundary` test
exercises this case, zero-length and one-byte buffers, truncation, exact-fit
text, and the final NUL. No production defect was found or changed.

Validation uses cargo-mutants 27.1.0, offline:

```sh
CARGO_NET_OFFLINE=true nice -n 10 cargo mutants -p ricemath-stability-capi -f capi/src/lib.rs --no-shuffle -j 4 -o target/mutants-capi-5
CARGO_NET_OFFLINE=true nice -n 10 cargo mutants --no-config -p ricemath-stability-capi -f capi/src/lib.rs --no-shuffle -j 2 --jobserver-tasks 2 --no-default-features -F 'replace run ->' --cargo-test-arg=--test --cargo-test-arg=mutants_5_run -o target/mutants-capi-5-nostd
CARGO_NET_OFFLINE=true nice -n 10 cargo mutants -p ricemath-stability-capi -f capi/src/lib.rs --no-shuffle -j 4 --jobserver-tasks 2 -o target/mutants-capi-5-final
nice -n 10 cargo test --offline --locked -j 2 -p ricemath-stability-capi --test mutants_5_run --no-default-features
nice -n 10 cargo test --offline --locked -j 2 --workspace
nice -n 10 tools/gate.sh
```

The initial full scan tested 48 mutants: 41 caught, two MISSED, four unviable,
and one TIMEOUT. Both MISSED entries and the TIMEOUT are in the tables above.
The targeted no_std scan, using only the new integration target, tested five:
two caught, one unviable, and two MISSED in the excluded std implementation:

| Location | Mutation | Reason |
|---|---|---|
| `capi/src/lib.rs:172`, std `run` | Return `None` | The no_std scan excludes this body with `#[cfg(feature = "std")]`, while the default-feature scalar tests require status 0 rather than panic status 5. |
| `capi/src/lib.rs:172`, std `run` | Return `Some(Ok(Default::default()))` | The no_std scan excludes this body, while enabling it rejects this replacement because generic `T` has no `Default` bound. |

The additional caught mutant deletes `code` from `Fault::detail`; the new
detail assertions reject it. All three new tests pass in both feature modes
in 0.00 seconds. The workspace suite, formatting, and workspace clippy pass.

The final full scan reproduced the initial totals: 48 tested, 41 caught,
two MISSED, four unviable, and one TIMEOUT. All MISSED entries have a table
entry above.

The gate exits 1 at `XLL: UDF harness under wine`: wineserver cannot create
`/run/user/1001/wine/server-801-4c825d` because the runtime filesystem is
read-only. It does not reach `GATE GREEN`. All preceding checks pass,
including workspace tests, clippy, Rust cross-builds, C checks, Go checks,
WebAssembly replay, Python and Perl suites, MATLAB replay, and XLL build
and lint checks. The remaining validation is the XLL Wine harness and
subsequent gate steps in an environment with a writable Wine runtime.

The gate ran with writable cache directories under `target/`, using
`XDG_CACHE_HOME`, `GOCACHE`, `STATICCHECK_CACHE`, and `GOLANGCI_LINT_CACHE`.
`XDG_RUNTIME_DIR` also pointed to a writable directory under `target/`, but
Wine still selected the read-only runtime path. No gate check was skipped
or weakened. The first gate attempt found a misplaced safety comment after
formatting; the comment was corrected, and the full retry passed that check.

Only the new integration tests, this report, and the required worker notes
were added. Production source, fixtures, dependencies, and existing tests
were not changed.
