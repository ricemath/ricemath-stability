Previously uncaught: 3; killed by new tests: 2; equivalent: 0; unviable with no_std: 1.

| Location | Mutation | Checkable reason and regression test |
|---|---|---|
| `capi/src/lib.rs:177`, no_std `run` | Return `None` | `call` maps `None` to panic code 5, so `run_preserves_core_results_and_boundary_errors` in `capi/tests/mutants_1_run_error.rs` rejects it when run with `--no-default-features` because a valid Euler call must return 0 and the core result bits. |
| `capi/src/lib.rs:177`, no_std `run` | Return `Some(Ok(Default::default()))` | With `--no-default-features` this mutation is unviable (E0277) because generic `run<T>` does not require `T: Default`, so no test can execute this replacement without also changing its signature. |
| `capi/src/lib.rs:456`, `rm_stability_error_kind` | Return `1` | `every_kind_has_exact_code_and_exported_name` in `capi/tests/mutants_1_run_error.rs` checks exact low-byte kinds and exported names for kinds 0 through 7 and 255 with several argument-position bit patterns, so returning 1 fails immediately for success. |

None of the three is equivalent. The default-feature scan still reports the two
`run` mutations as MISSED because their function is removed by
`#[cfg(not(feature = "std"))]`; the no-default-feature scan is needed to execute
the `None` replacement and reject the default-return replacement at compilation.
These are feature coverage gaps, not equivalent behavior; the unviable mutation
is not counted as killed by a new test.

The integration tests also compare successful output bits with the core crate,
check zero-valued invalid inputs at each Euler argument position, overflow,
unchanged outputs on errors, null output precedence, optional null detail, and
complete detail text, numeric fields and set bits.

Timeout: `capi/src/lib.rs:120`, `copy_text`, replacing `end -= 1` with
`end /= 1` has no iteration limit and leaves `end` unchanged when truncation
splits a UTF-8 character, so the mutated loop can run forever. The real code
strictly decreases `end` until a character boundary (at most three decrements
for UTF-8). No production change is made. The unit test
`copy_text_short_buffers_and_utf8_boundary` covers zero-length, one-byte,
short, exact-fit and split-character buffers, including the final NUL;
`faults_and_utf8` also exercises this timeout. A mutation timeout is not
counted as a test-killed survivor.

Validation uses cargo-mutants 27.1.0, offline, with two workers (the final
and focused scans also use a two-task jobserver limit) to respect the
repository CPU limit. Commands:

```sh
CARGO_NET_OFFLINE=true cargo mutants -p ricemath-stability-capi -f capi/src/lib.rs --no-shuffle -j 2 --jobserver-tasks 2 -o target/mutants-capi-1
CARGO_NET_OFFLINE=true cargo mutants -p ricemath-stability-capi -f capi/src/lib.rs --no-shuffle -j 2 --jobserver-tasks 2 --no-default-features -F ':177:' --cargo-test-arg=--test --cargo-test-arg=mutants_1_run_error --caught -o target/mutants-capi-1-nostd
cargo test --offline --locked -j 2 -p ricemath-stability-capi --no-default-features
nice -n 10 tools/gate.sh
```

The initial default-feature scan reproduced 3 MISSED and 1 TIMEOUT among 48
mutations (40 caught, 4 unviable). The focused no_std scan caught the `None`
replacement; the default-return replacement was unviable. Its regex also
selected an unrelated `Fault::detail` mutation, which was caught. A temporary
manual default-return replacement confirmed compiler error E0277; the original
production source was restored immediately. No defect in the real code was found.

The final default-feature scan tested 48 mutations: 41 caught, 2 MISSED
(the two no_std `run` replacements listed above), 4 unviable and 1 TIMEOUT
(the `copy_text` division replacement listed above). Compared with the initial
scan, the error-kind survivor is now caught. Default and no-default-feature
C API tests pass; every new test completes in less than one second.

The project gate exited 0 with final line `GATE GREEN`. Its first run reached
Go static analysis but could not write the default cache; rerunning with
`XDG_CACHE_HOME`, `STATICCHECK_CACHE` and `GOLANGCI_LINT_CACHE` pointing to
writable temporary directories completed every gate step.
