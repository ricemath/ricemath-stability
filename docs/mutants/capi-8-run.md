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

| Additional MISSED location in the targeted no_std scan | Mutation | Checkable reason |
|---|---|---|
| `capi/src/lib.rs:172`, std `run` | Return `None` | no_std excludes this body, while enabling std makes the new scalar tests require code 0 rather than code 5. |
| `capi/src/lib.rs:172`, std `run` | Return `Some(Ok(Default::default()))` | no_std excludes this body, while enabling std rejects the replacement because generic `T` has no `Default` bound. |

The targeted no_std scan uses only `mutants_8_run`: five mutants tested,
two caught, two MISSED in the excluded std body, and one unviable.
The listed no_std `None` replacement is caught by the new tests alone;
the default-value replacement fails compilation. The other caught mutation
removes the `code` member from `Fault::detail`.

All three new tests pass in 0.00 seconds in each feature mode. Formatting,
whitespace checks and default-feature focused clippy pass. A separate
no_std clippy run rejects the existing production `run` wrapper with
`clippy::unnecessary_wraps`; that code is outside the permitted test-only edits.

The final default-feature scan reports 48 tested: 41 caught, two MISSED,
four unviable and one TIMEOUT. Both MISSED entries are the excluded no_std
bodies documented above. The first full scan overlapped test authoring;
the final scan was rerun after the tests passed in both feature modes.
The gate exits 1 at `XLL: UDF harness under wine`: wineserver cannot
create `/run/user/1000/wine/server-…` on the read-only runtime filesystem.
It does not reach `GATE GREEN`. Writable target-local `TMPDIR`,
`XDG_RUNTIME_DIR`, `XDG_CACHE_HOME`, `GOCACHE`, `STATICCHECK_CACHE` and
`GOLANGCI_LINT_CACHE` were supplied without modifying the gate.
All earlier gate stages completed, including workspace tests, host no_std
tests, lint checks, documentation, embedded and Go cross-builds, C smoke
checks, WebAssembly replay, Python, Perl and MATLAB validation, and the
XLL build and lint. The Wine harness and subsequent stages still need an
environment with a writable Wine server runtime. No check was bypassed.

Reproduction commands (cargo-mutants 27.1.0):

```sh
CARGO_NET_OFFLINE=true CARGO_BUILD_JOBS=2 nice -n 10 cargo mutants -p ricemath-stability-capi -f capi/src/lib.rs --no-shuffle -j 4 -o target/mutants-capi-8
CARGO_NET_OFFLINE=true CARGO_BUILD_JOBS=2 nice -n 10 cargo mutants --no-config -p ricemath-stability-capi -f capi/src/lib.rs --no-shuffle -j 2 --jobserver-tasks 2 --no-default-features -F 'replace run ->' --cargo-test-arg=--test --cargo-test-arg=mutants_8_run -o target/mutants-capi-8-no-std
nice -n 10 cargo test --offline --locked -j 2 -p ricemath-stability-capi --test mutants_8_run
nice -n 10 cargo test --offline --locked -j 2 -p ricemath-stability-capi --test mutants_8_run --no-default-features
nice -n 10 tools/gate.sh
```
