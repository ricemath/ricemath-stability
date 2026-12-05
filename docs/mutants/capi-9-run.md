Previously uncaught: 2; killed by this row with no_std: 1; equivalent: 0; unviable with no_std: 1.

| Location | Mutation | Checkable reason |
|---|---|---|
| `capi/src/lib.rs:176`, no_std `run` (reported line 177) | Return `None` | In a no_std build, `paired_f64_run_boundary` and `paired_f32_run_boundary` require code 0 and both core result bits, but `call` maps `None` to panic code 5 without writing outputs. |
| `capi/src/lib.rs:176`, no_std `run` (reported line 177) | Return `Some(Ok(Default::default()))` | Enabling this body makes the replacement fail compilation because generic `T` has no `Default` bound. |

Neither replacement is equivalent across supported feature configurations.
Default-feature scans report both as MISSED because
`#[cfg(not(feature = "std"))]` excludes the mutated body entirely.
A runtime test cannot execute excluded code. The enabled default-value
replacement is unviable, rather than a runtime test kill.

The new integration tests in `capi/tests/mutants_9_run.rs` call exported
functions in both precisions. Given zero and positive loads, the paired
boundary scenarios require exact core result bits and zeroed error detail.
Given negative, upper-bound or NaN loads, they require exact status 257,
kind 1, name `invalid_input`, core field/reason and unchanged output bits.
Given either null output, they require the exact positional null code,
field and reason before core validation. Every numeric detail member and
set bit is checked, as are text NUL termination and trailing zero padding.
The helper scenario checks all six error kinds, success, an unknown kind
and nonzero upper code bits through exported kind/name functions.

| Timeout location | Mutation | Loop limit |
|---|---|---|
| `capi/src/lib.rs:120`, `copy_text` | Replace `end -= 1` with `end /= 1` | Division by one leaves a non-boundary UTF-8 index unchanged, so the loop can run forever and has no iteration limit. |

The original decrement reaches a UTF-8 boundary in at most three steps.
The existing private `copy_text_short_buffers_and_utf8_boundary` test
already exercises the timeout with a partial UTF-8 character and checks
zero-length, one-byte, short and exact-fit buffers and their final NUL.
No production code was changed and no defect in the original behavior
was found.

Reproduction commands (cargo-mutants 27.1.0):

```sh
mkdir -p target/mutants-capi-9
CARGO_NET_OFFLINE=true CARGO_BUILD_JOBS=2 nice -n 10 cargo mutants -p ricemath-stability-capi -f capi/src/lib.rs --no-shuffle -j 4 -o target/mutants-capi-9
CARGO_NET_OFFLINE=true CARGO_BUILD_JOBS=2 nice -n 10 cargo mutants --no-config -p ricemath-stability-capi -f capi/src/lib.rs --no-shuffle -j 2 --jobserver-tasks 2 --no-default-features -F 'replace run ->' --cargo-test-arg=--test --cargo-test-arg=mutants_9_run -o target/mutants-capi-9-nostd
nice -n 10 cargo test --offline --locked -j 2 -p ricemath-stability-capi --test mutants_9_run
nice -n 10 cargo test --offline --locked -j 2 -p ricemath-stability-capi --test mutants_9_run --no-default-features
nice -n 10 tools/gate.sh
```

The targeted no_std scan tested five mutants: two caught, two MISSED,
and one unviable. The new paired tests alone catch the enabled no_std
`None` replacement; the default-value replacement is unviable. The
filter also selects removal of `code` from `Fault::detail`, caught by
these tests, and the two excluded std replacements listed below.

| Additional MISSED location in the targeted no_std scan | Mutation | Checkable reason |
|---|---|---|
| `capi/src/lib.rs:171`, std `run` (mutation line 172) | Return `None` | no_std excludes this body, while enabling std makes the paired tests require success and core output bits instead of panic code 5. |
| `capi/src/lib.rs:171`, std `run` (mutation line 172) | Return `Some(Ok(Default::default()))` | no_std excludes this body, while enabling std makes the replacement fail because `T` has no `Default` bound. |

The final default-feature scan tested 48 mutants: 41 caught, four
unviable, two MISSED and one TIMEOUT. Both MISSED mutations are the
excluded no_std replacements in the first table; the TIMEOUT is the
unbounded mutated UTF-8 loop documented above. An earlier scan overlapped
test authoring, so only this final stable scan supplies these counts.

All three new tests pass in 0.00 seconds in both feature modes.
Workspace tests, focused clippy, formatting and whitespace checks pass.

The gate exits 1 at `XLL: UDF harness under wine`: wineserver cannot
create its server directory under read-only `/run/user/1000/wine`.
It does not reach `GATE GREEN`; the XLL UDF harness still needs an
environment with a writable Wine runtime. No gate check was bypassed.
The gate reached that final check after Rust, C, Go, WebAssembly, Python,
Perl, MATLAB replay, and XLL build/lint validation. Checkout-local cache
and runtime environment variables were supplied without changing the gate.

The checkout-local `TMPDIR` caused a MATLAB packaging diagnostic because
that test requires its package output outside the checkout. Repeating the
complete Octave test step with `TMPDIR=/tmp` exits 0, including packaging
and replay with no differences:

```sh
TMPDIR=/tmp RICEMATH_STABILITY_RESULTS="$PWD/target/matlab/fixture_results.tsv" nice -n 10 octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"
```
