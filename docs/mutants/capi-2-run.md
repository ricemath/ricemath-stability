Previously uncaught: 2; killed by this row: 1; equivalent: 0; unviable with no_std: 1.

| Location | Mutation | Checkable reason |
|---|---|---|
| `capi/src/lib.rs:177`, no_std `run` | Return `None` | With no default features, `call` maps `None` to panic code 5, which both `paired_f64_results_and_errors` and `paired_f32_results_and_errors` in `capi/tests/mutants_2_run.rs` reject because a successful core plate calculation must return code 0 and write both core result bits. |
| `capi/src/lib.rs:177`, no_std `run` | Return `Some(Ok(Default::default()))` | With no default features, generic `run<T>` has no `T: Default` bound, so this replacement is rejected at compilation with E0277 rather than reaching any test. |

Neither replacement is equivalent. Both remain MISSED in a default-feature
scan because `#[cfg(not(feature = "std"))]` removes their function; no test in
that configuration can observe a change to that body. The focused no_std scan
is required to distinguish the caught replacement from the unviable one.
Adding a `Default` bound or changing feature selection in production would be
outside this tests-only row.

The new tests compare paired f64 and f32 outputs against the core crate for
three successful inputs, including alpha 1; test alpha exactly at its excluded
lower bound 0; and check that a null second output takes precedence over that
invalid input. They check exact return codes, exported kinds and kind names,
all detail fields and set bits, padded text, and preservation of both outputs
on a core error. Existing tests in `capi/tests/mutants_1_run_error.rs` cover
every error kind and name, and existing unit tests cover text buffers of zero,
one, short and exact lengths with their final NUL.

Timeout: `capi/src/lib.rs:120`, `copy_text`, replacing `end -= 1` with
`end /= 1` leaves `end` unchanged when truncation splits a UTF-8 character.
The mutated loop has no iteration limit and can run forever; the real loop
strictly decreases `end` to a UTF-8 boundary, taking at most three decrements.
The existing `copy_text_short_buffers_and_utf8_boundary` unit test reaches
that case. No production fix is needed or made.

Validation commands (offline):

```sh
CARGO_NET_OFFLINE=true nice -n 10 cargo mutants -p ricemath-stability-capi -f capi/src/lib.rs --no-shuffle -j 4 -o target/mutants-capi-2
CARGO_NET_OFFLINE=true nice -n 10 cargo mutants --no-config -p ricemath-stability-capi -f capi/src/lib.rs --no-shuffle -j 2 --jobserver-tasks 2 --no-default-features -F 'replace run ->' --cargo-test-arg=--test --cargo-test-arg=mutants_2_run --caught --unviable -o target/mutants-capi-2-nostd-exact
nice -n 10 cargo test --offline --locked -j 2 -p ricemath-stability-capi --no-default-features
nice -n 10 tools/gate.sh
```

The default scan reproduces the two MISSED replacements above and the
`copy_text` TIMEOUT. The new tests pass in both feature modes in 0.00 seconds.
The focused no_std scan catches the `None` replacement at line 177 and
reports its default-return replacement as unviable. That scan also reports
two MISSED replacements at `capi/src/lib.rs:172`: std `run` returning `None`
and std `run` returning `Some(Ok(Default::default()))`; each is excluded by
`#[cfg(feature = "std")]` in that scan, so neither is equivalent and both
require default-feature testing. An additional `Fault::detail` mutation is
caught. No defect in the original production code was found.

The final default-feature scan tested 48 mutants: 41 caught, 2 MISSED
(the no_std replacements at line 177), 4 unviable and 1 TIMEOUT
(the division replacement at line 120). Full no_std C API tests and
workspace tests pass; each new test completes in 0.00 seconds.
The project gate exited 0 with final line `GATE GREEN`. It also ran the
existing C, Go, Python, Perl and MATLAB/Octave checks successfully. The
microcontroller and WebAssembly runtime checks were skipped because their
Rust targets are not installed. Writable temporary caches were selected with
`XDG_CACHE_HOME`, `STATICCHECK_CACHE`, `GOLANGCI_LINT_CACHE` and `GOCACHE`.
No production source, fixtures, dependencies or gate configuration changed.
