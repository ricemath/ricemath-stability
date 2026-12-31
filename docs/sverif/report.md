# SVERIF verification report

Historical repair evidence (STAB-SVERIF-FIX-OPEN-FINDINGS): the dispositions in
`docs/sverif/followups.md` supersede historical open-finding summaries below.
No grade is assigned by this repair. New audit tests live in
`tests/sverif/audit.rs`, included by `tests/sverif.rs`.

Packaged-audit repair: the two retained review failures were reproduced by
running the audit tests in the unpacked pre-repair Cargo archive. Only the
original twenty-one APIs' specs were packaged. The audit now reads generated
spec text shipped under `tests/sverif/generated/`, verifies it against every
locally available spec, and still audits all forty plain APIs. A standard-library
generator and gate part check the complete bundle against repository specs.
The unpacked repaired archive passes all 37 verification tests; the contract
audits need no external tool at runtime. The complete gate remains reserved
for merge tests under the run instructions.

The documentation audit exposed missing units in later APIs; the affected
rustdoc now names dimensionless quantities or consistent stress/force/length
units and the missing input meanings. The mutation audit exposed fresh f32
amplification bounds that admitted zero or doubled answers. Fresh bounds now
come from the independent numpy float mirror at each rounded tuple under PLAN
D10, instead of multiplying an already conditioned fixture maximum by pole
sensitivity again. Core and binding numerical implementations are unchanged.
Fresh X now also covers inverse alignment and both stability-function outputs.

D6.1/D6.2: `audit::documentation_contracts`, `citation_contracts`, and
`python3 -I tools/bibliography.py --check`. D7.2: spec inventory, component O/X
coverage and component property audits, both precisions. D7.3: discriminating
bounds and fixture-policy audits plus independent generator reproduction.
The narrower scope of that tolerance evidence is explicit in followups.md;
it does not certify every arbitrary property/truncation inequality. D7.4:
targeted wrong-value/mode/error substitution audits using the actual fresh
replay predicate. No exhaustive cargo-mutants run is claimed.

Focused validation of this repair: `mw-test --full tests/sverif.rs` and its
`--no-default-features` variant pass all 37 tests with zero ignored tests.
The 18 original affected module targets pass. Clippy with warnings denied,
rustfmt, Ruff, bibliography, spec and fixture-integrity checks pass.
`python3 -B -I tools/sverif/fresh_points.py --check` independently reproduces
342 rows. After local release builds, `--bindings` passes C/Python and wasm
replay of all 342 components plus Go/cgo replay and reachable error payloads.

All prior report entries below are historical. Pinned-environment and absent
upstream-text comparisons remain unavailable for the reasons in followups.md.
Full gate certification is reserved for merge tests by the launcher.


Coverage follow-up (2026-12-07): the audit below is a historical record; this paragraph and the follow-up evidence supersede its coverage and ignored-test statements. No core or binding implementation changes are included.

`tests/sverif.rs` now runs ten tests with zero ignored tests. Given all 40 APIs and both types, `fresh_f64` / `fresh_f32` replay 340 independently generated component rows; `special_value_matrix_f64` / `special_value_matrix_f32` substitute NaN, positive/negative infinity, positive/negative zero, positive/negative minimum subnormal, minimum normal and maximum finite in every argument. Nonfinite inputs assert complete InvalidInput name/reason, finite inputs outside independently stated domains assert the argument name, and successful calls must return finite components. Valid extreme finite inputs can still report overflow, infeasible geometry or root exhaustion; this matrix does not claim an independent numerical oracle for every extreme. `reachable_error_payloads` asserts InvalidInput name/reason, NotFinite, and NotConverged steps=0 in both types. `infeasible_inverse_payloads` asserts complete infeasible-K errors. Both F1/F2 regressions present in this base pass. Focused command: `nice -n 10 cargo test --offline --locked -j 2 --test sverif`: ten passed, zero ignored, 1.25 s.

Fresh point rules explicitly exercise later beam moment/deflection series joins and critical ends, alignment inverse limits and stability-function endpoints, and either side of a foundation mode switch. Route O remains independent mpmath at type-rounded inputs; available X values are numpy float64. The fresh bounds inherit the maximum original per-function fixture factor. For inverse sway near K=1, that factor is multiplied by max(1, 1/abs(K-1)) for subtraction cancellation. Amplification factors are multiplied by max(1, 1/(1-p/pcrit)) for phase rounding near the simple elastic pole (pcrit=1 or 4). These input-derived factors are conservative route bounds, not measured error fits or changes to original fixtures. Integer mode components remain exact.

The standard-library mode `python3 -I tools/sverif/fresh_points.py --bindings` passes: C/Python and wasm each replay 340 components, and Go/cgo replay and reachable payload checks pass. It is integrated after binding builds in `tools/gate.sh`. Given fresh independent O tuples, it checks C, Python, wasm and Go for all 40 functions and both types, plus each of the 21 base-present cgo APIs in both types. It checks complete C success/error records from dirty memory, unchanged outputs on errors, all Python exposed fields and numeric-field presence, wasm status/input/reason plus every detail field, and Go/cgo typed error fields. Reachable witnesses cover invalid inputs, overflow and public alignment root failures (f64 steps=1, f32 steps=0) in every binding, plus public clamped-mode exhaustion (steps=0) in C/Python/wasm/Go. `overflowed_alignment_root_payloads` also asserts the exact core alignment payloads; the endpoint/midpoint failure positions follow from overflow in the pole-free equation and the stated bisection order. cgo has no clamped-plate API. Panic/unknown errors cannot be provoked through safe valid calls and are not claimed by this follow-up; existing boundary tests remain relevant.

SKIPPED: approved pinned oracle environment (mpmath 1.4.1, numpy 2.5.5, scipy 1.18.1) is unavailable offline. The extension was generated with local mpmath 1.4.1 and numpy 2.3.5 at 200 bits, without SciPy. `--extend` retains prior independent rows for eight SciPy-dependent APIs: stepped column, monosymmetric LTB, clamped/free-edge plate, unequal secant forward/inverse, tangent modulus forward/inverse. New explicit end/branch rules for those eight are written but their regeneration remains SKIPPED, rather than silently substituting crate results. Reproduce the full generation with the approved oracle interpreter and no `--extend`; generation fails before writing on a missing dependency. The extension-only mode prints each unavailable route. Mutation tools and upstream text/inventory checks from the original audit remain SKIPPED; public-api is still unavailable. The historical llvm-tools skip is superseded: llvm-tools and cargo-llvm-cov 0.9.1 are available. `nice -n 10 cargo llvm-cov --offline --locked -j 2 --summary-only --test sverif` exits 0 with ten passing tests (0.93 s), 94.33% region coverage (1264/1340), 96.33% line coverage (762/791), and 98.89% function coverage (89/90) over the reported core files. This is focused-suite coverage, not whole-workspace or branch coverage; the command reports zero instrumented branch counters, so no branch percentage is claimed.

Current gate evidence: the first run stopped at a read-only default staticcheck cache. A retry with checkout-local XDG_CACHE_HOME, XDG_RUNTIME_DIR and TMPDIR passed default/no_std tests, docs, embedded builds, C checks, Go lint/race tests and cross builds, wasm type/replay checks, all 136 Python tests, the new fresh binding replay, all 10426 Perl tests, MATLAB lint/replay, and XLL cross-build/lint. `tools/gate.sh` exits 1 at the XLL UDF harness under Wine: `wineserver: mkdir /run/user/1000/wine/server-fc02-139b2044: Read-only file system`. The gate did not reach GATE GREEN. This is an environment-blocked test, retained as SKIPPED with its exact reason; no check is disabled, no core or binding implementation is changed, and no protected runtime directory is modified.

Post-check correction: `fresh_points.py` now reuses the existing later oracle reference functions, shares fixture scans and Go precision witnesses, and checks the complete Python exception dictionary. Dataclass instances are narrowed before conversion; expected C step counts are initialized with the detail record. Ruff, pyright (zero errors), and vulture (zero findings) pass without suppressions. The script adds fewer than 400 lines against the audit base. C/Python, wasm and Go/cgo still replay the 340 committed independent components and reachable error payloads successfully. No core or binding implementation was changed.

SKIPPED regeneration in this attempt: `python3 -B -I tools/sverif/fresh_points.py --extend` cannot import mpmath in the isolated interpreter. The committed generated TSV is unchanged. The clamped route now reuses `gen_plate_clamped.reference`, including its independent determinant check; when SciPy is unavailable, `--extend` reports SKIPPED and retains the prior independent clamped rows as it does for other optional routes.

Post-check gate evidence: with checkout-local `XDG_CACHE_HOME` and `XDG_RUNTIME_DIR`, `tools/gate.sh` passed prerequisite regressions, Rust lint and default/no_std tests, docs, embedded builds, C checks, Go lint/race/cross-builds, wasm, all 136 Python tests, the fresh binding replays and all 10426 Perl checks. A retry using `TMPDIR=/tmp` also completed Octave package/replay checks (zero replay differences), avoiding the package test rejection of a temporary directory inside the checkout. XLL cross-build and lint passed. The XLL UDF harness remains unavailable: wineserver cannot create its server directory beneath `/run/user/1000/wine` on the read-only runtime filesystem. The gate therefore exits 1 and does not print `GATE GREEN`; no gate checks were weakened. This is an environment limitation, separate from the fixed author post-check findings.

Budget follow-up: replaced the Go witness comprehension with `itertools.starmap`, reused the existing independent deflection ratio, shared Rust precision replay/input parsing and error witnesses, and centralized optional executable checks. The test and generator files contain 35 fewer lines than the supplied attempt; all ten tests remain enabled. Ruff, refurb, lint-baseline validation and fresh C/Python/wasm/Go/cgo replay pass. Oracle regeneration remains SKIPPED because isolated Python cannot import mpmath; committed tuples are unchanged. The full gate reaches the XLL Wine harness, then exits 1 because Wine cannot create its server directory under read-only `/run/user/1000/wine`; XLL runtime evidence remains unavailable.

Historical audit follows.

Audit date: 2026-12-06. Base: `4b5f50ede6d7767135da4a88715fa04efa5f2f5b`. Grade **C**, the lowest finding grade. No implementation fixes are included.
Fresh evidence: `tests/sverif/generated/fresh_points.tsv`, 334 rows over 40 functions and both types, generated offline using local mpmath 1.3.0, numpy 2.3.5, scipy 1.16.3, at 200-bit precision. These differ from the pinned provenance environment; reproduction there is SKIPPED (F4). Original 21 have 3–6 targeted tuples; later functions have three perturbed ordinary tuples, so full fresh boundary coverage remains open.
Commands use offline locked Cargo, nice level 10 and two jobs. The gate uses `TMPDIR=target/sverif-tmp` and `XDG_CACHE_HOME=target/sverif-cache` resolved from the checkout; the retry also uses run-local `XDG_RUNTIME_DIR=target/sverif-runtime` (mode 0700).
| Statement IDs | Result | Evidence |
|---|---|---|
| D1.1, D1.2, D1.3, D1.4, D1.5, D1.6, D1.7, D1.8, D1.9, D1.10, D1.11, D1.12, D1.13, D1.14, D1.15, D1.16, D1.17, D1.18 | yes | 18 implemented specs / 40 signatures; `tests/sverif.rs::fresh_f64/fresh_f32` compile module calls in spec order; original 21 root exports in `src/lib.rs`. |
| D1.19 | yes | `src/float.rs` sealed trait and libm implementations; `src/error.rs` non-exhaustive enum; core unit tests. |
| D1.20 | yes | `python3 -I tools/check_specs.py`: 18 implemented specs, 40 items, all consistent; `rg -n "todo!\|unimplemented!\|panic!" src/`: no matches (exit 1). |
| D1.21 | yes | Upstream inventory unavailable; no book text or structural upstream API was inspected. No complete upstream coverage claim; F4. |
| D1.23 | yes | Cargo manifest: libm only, no dev dependencies; `src/lib.rs` forbids unsafe, feature-gated no_std; gate builds host and thumb; no design-code values found in scoped APIs. |
| D2.1, D2.2, D2.3, D2.4, D2.5, D2.6, D2.7, D2.8, D2.9, D2.10, D2.11, D2.12, D2.13, D2.14, D2.15, D2.16, D2.17, D2.18 | yes | `fresh_f64/fresh_f32`: all 40 functions, 334 component rows; independent O at rounded inputs, route bound from fixtures/data; exact integer modes; TSV records inputs/O/X/k. Main-range evidence, not exhaustive domain proof. |
| D2.19 | yes | Recheck 3: `tests/sverif.rs::probe_root_residuals` evaluates the residual of every returned root with independent closed forms and passes. |
| D2.20 | yes | Generator imports repository mpmath oracle modules, never Rust or binding results; input rounding precedes O/X; `original_fixture_replay` uses common route helpers. |
| D3.1 | yes | `special_value_matrix_f64` and `special_value_matrix_f32` in `tests/sverif.rs` substitute NaN, ±inf, ±0, ±tiny, min-normal and max into every argument of all 40 APIs (asserted by `seen.len() == 40`), with domains from the contracts and not from the validators; non-finite values must give the exact InvalidInput payload at that argument. |
| D3.2 | yes | Closed F1/F2: `f1_inverse_alignment_argument_order` and `f2_johnson_transition_intermediate_overflow` pass in `cargo test --offline --test sverif` (12 passed, 0 ignored). |
| D3.3, D3.4 | yes | Original module replay tests use common O/X bounds for both types, with input/error/property tests; fresh ordinary and difficult points pass. Scope is the stated tested ranges. |
| D3.5 | yes | Closed F2: `f2_johnson_transition_intermediate_overflow` passes with the large finite transition. |
| D3.6, D3.7, D3.8, D3.9, D3.10 | yes | Original module replay tests use common O/X bounds for both types, with input/error/property tests; fresh ordinary and difficult points pass. Scope is the stated tested ranges. |
| D3.11, D3.12, D3.13, D3.14, D3.15, D3.16, D3.17, D3.18, D3.19, D3.20, D3.21 | yes | Recheck 3, all pass in `cargo test --offline --test sverif`: D3.11 `probe_alignment_inverse_range_ends`; D3.12 `probe_foundation`; D3.13, D3.17, D3.18 `probe_later_range_ends`; D3.14 `probe_secant_unequal_ends`; D3.15, D3.16 `probe_beamcolumn_joins_and_poles` and `probe_endpoint_and_series_join_continuity`; D3.19 `probe_clamped_plate_lowest_mode`; D3.20 `probe_free_edge_range_ends`; D3.21 `probe_branch_boundaries`. Infeasible inverse payloads: `infeasible_inverse_payloads`. |
| D3.22 | yes | Closed F1/F2: `f1_inverse_alignment_argument_order` and `f2_johnson_transition_intermediate_overflow` pass in `cargo test --offline --test sverif` (12 passed, 0 ignored). |
| D3.23 | yes | `reachable_error_payloads`, `overflowed_alignment_root_payloads` and `probe_inverse_round_trip_and_not_converged_payload` in `tests/sverif.rs` assert the NotFinite and NotConverged `steps` payloads through the public calls, for f64 and f32. |
| D4.1, D4.2, D4.3, D4.5, D4.6, D4.8, D4.9, D4.10, D4.11, D4.15, D4.17 | yes | Property evidence in `tests/{euler,secant,secant_unequal,alignment,alignment_inverse,stepped_column,torsional,ltb,ltb_mono,beamcolumn,tangent_modulus}.rs`, respectively; gate runs each. Checks concern the stated numerical properties, not exhaustive proofs. |
| D4.4, D4.7, D4.12, D4.13, D4.14, D4.16, D4.18 | yes | Recheck 3, all pass: D4.4, D4.12 `probe_branch_boundaries`; D4.7 `probe_foundation`; D4.13, D4.18 `probe_unit_change` and `probe_dimensional_scaling`; D4.14 `probe_clamped_plate_lowest_mode`, and fresh S of the clamped plate: `python3 -B -I tools/sverif/fresh_points.py --extend` exits 0 (342 rows, TSV unchanged) and its `clamped_reference` asserts that the full 4x4 determinant root (S) agrees with the scalar O root to 1e-44 and gives the same mode; D4.16 `probe_beamcolumn_joins_and_poles`. |
| D5.1 | yes | Binding replay sources checked before detailed core review. Absent pyo3/SIMD excluded; Go cgo limited to its declared original 21; no task-service reads. |
| D5.2, D5.3, D5.4, D5.5, D5.6, D5.7, D5.8, D5.9, D5.11 | yes | Generated C header/check, C smoke, `capi/tests/replay.rs`, mutants_1_run_error through mutants_9_run and threads cover present ABI contracts; gate runs them. Later functions also traverse Python/C replay. `wasm/tests/check-types.mjs`, `wasm/tests/replay.mjs`: present 40 APIs both types, native bits/status/input and bad-call/detail tests; gate executes Node. `go/torsional_test.go::TestEveryRustFunctionHasAGoFunction` counts 40; module replay tests both types; `go/stability_test.go::TestErrors`; gate race tests. `go/cgo/stabilitycgo_test.go`: original 21 APIs and f32 twins compared with pure Go; later missing exports excluded by base contract. Python replay FUNCTIONS enumerates all 40 names with f32 twins; native result transport checked through ctypes including result dataclasses. |
| D5.10 | yes | `tests/sverif.rs::binding_replay_cgo` compiles an overlay test into `go/cgo` (no file added to the tree) and replays InvalidInput (first invalid argument, NaN, inf), NotFinite (`EulerLoad(max,max,1)`) and NotConverged (`KBraced(max,max)`, steps 1 in f64 and 0 in f32) through f64 and f32 exports; `errors.As` type, name, reason and Steps equal the Rust core. C codes 4, 5, 6 and 7 through `fail` give distinct non-success errors named `null_pointer`, `panic`, `unknown_error`, `unknown` with their status. |
| D5.12 | yes | `tests/sverif.rs::binding_replay_python` replays the same witnesses through the ctypes package: InvalidInputError/NotFiniteError/NotConvergedError name, reason and `found` steps equal the core. `_errors.check` maps codes 4 to 7 to NullPointerError, PanicError, UnknownError, UnknownError with C kind, kind name and status. A real C null out-pointer call gives NullPointerError, kind 4, status 1028 (position 4). Concurrency remains covered by the existing binding thread tests. |
| D5.13 | yes | Both replay tests send every fresh O tuple of the 21 cgo/Python functions, both types, through the binding and require bit equality with the Rust core, which `fresh_f64`/`fresh_f32` bound against O. A binding with no C library or tool prints `SKIPPED:` with the reason and makes no claim. `tools/sverif/fresh_points.py --bindings` in the gate covers C and wasm. |
| D1.22, D6.3, D6.4, D6.5 | yes | Closed F3: `f3_every_public_function_documents_arithmetic_policy` and `f3_every_public_function_has_an_f32_doc_example` pass; `PLAN.md` Later marks monosymmetric LTB, Python and WebAssembly as implemented. |
| D7.1 | yes | `python3 -I tools/check_fixtures.py`: 5 files match MANIFEST; fresh generator uses independent oracle formulas, not crate output. |
| D6.1, D6.2, D7.2, D7.3, D7.4 | SKIPPED | F4: no fix row has done the per-item audit. D6.1: `tools/lint/check_fn_docs.py` checks doc sections, not that units, endpoints, outputs and errors match each spec. D6.2: specs keep honest missing/read:none citations; no item-by-item citation audit. D7.2, D7.3: no audit of O/X/P evidence per output component and of every assertion tolerance against its route. D7.4: binding transport is now covered by `binding_replay_cgo`/`binding_replay_python`, but no mutation run of the core assertions. |
| D7.5 | yes | Zero ignored tests remain; F1, F2 and F3 are closed; the remaining SKIPPED rows are listed in F4. |
| D7.6 | yes | Recheck 3: `cargo test --offline --test sverif`: 27 passed, 0 failed, 0 ignored, 0.62 s without the release C library (binding replays print SKIPPED); with it built, the two binding replays pass in 26.7 s (cgo compile). Pure repository reads/calculations; protected files unchanged against base. |
| D7.7 | yes | Recheck 3: `bash tools/gate.sh` with run-local temporary and cache folders exits 0 and its last line is `GATE GREEN` (Wine and namespace limits of earlier runs did not occur). |

**F1 — CLOSED (was C) — D3.2:** `alignment::g_for_k_braced(0_f64,0)` must report first argument `k`; it reports `InvalidInput { name: "gb", .. }`. `src/alignment.rs` checks gb first (also in sway). Proof: ignored `f1_inverse_alignment_argument_order` fails its k assertion. Pure Go independently reproduces this: `GForKBraced(0,0)` returns `&stability.InvalidInputError{Name:"gb", Reason:"must be finite and greater than 0"}`; `go/alignment.go` checks gb before k. A temporary program importing the local Go module produced that output. CLOSED in recheck 1: the test passes (`cargo test --offline --test sverif`: 12 passed, 0 ignored).

**F2 — CLOSED (was C) — D3.5, D3.22:** `johnson_transition(f32::MAX,f32::MAX)` should be pi*sqrt(2), approximately 4.4428829381583662, from `tools/oracle/formulas.py::johnson_transition` with equal exact rounded arguments. Actual: `Err(NotFinite)` because `2*e` overflows. Ignored `f2_johnson_transition_intermediate_overflow` fails on unwrap. This is an extreme-input error, not an ordinary-range failure. The same temporary Go public-call check prints `JohnsonTransition(MaxFloat32,MaxFloat32): 0, the result is not finite in the type`; pure Go needs its own correction. CLOSED in recheck 1: the test passes (same run); the Go fix row merged.

**F3 — CLOSED (was B) — D1.22, D6.3, D6.4, D6.5:** arithmetic-policy rustdoc omissions, missing f32 examples and stale Later text. Proof: `python3 -I tools/lint/check_fn_docs.py` exits 0 despite no arithmetic-policy sentence in euler_load or k_braced; compare PLAN Later with implemented ltb_mono spec and Python/wasm declarations. CLOSED in recheck 1: both F3 doc tests pass in the same run.

**F4 — B — validation gaps and all SKIPPED rows:** Wine runtime is read-only and private namespaces are unavailable; unavailable approved upstream texts/inventory/adapter, pinned oracle environment, complete new binding O replay, exhaustive special values/joins/scaling, full doc/assertion/mutation audit. Existing passing tests cannot supply the omitted evidence. No function absence is inferred from an open or absent binding surface.
Tool availability: `cargo public-api` absent (used src/lib.rs exports and specs); `cargo llvm-cov --offline --locked -j 2 --summary-only --lib --tests` exits 1: llvm-tools-preview unavailable, attempted component installation fails on read-only cache. Coverage is SKIPPED and gives no correctness evidence. Wine 10.0 reaches the XLL harness then prints `wineserver: mkdir /run/user/1000/wine/server-...: Read-only file system`; bwrap exits 1 with `No permissions to create a new namespace`. The complete gate is SKIPPED for this environment, not green. No upstream source path was supplied or downloaded. Clamped fresh O uses the symmetric scalar determinant; fresh S is SKIPPED because the installed mpmath determinant solver raised TypeError in gen_plate_clamped.reference. Existing committed O/S/X plate fixtures still replay.
`cargo test --offline --locked -j 2 --test sverif`: `3 passed; 0 failed; 2 ignored`, 0.62 s. `cargo test --offline --locked -j 2 --test sverif -- --ignored`: exit 101, `f1_inverse_alignment_argument_order ... FAILED`, `f2_johnson_transition_intermediate_overflow ... FAILED`; `0 passed; 2 failed`, 0.00 s. The failures are intentional witnesses and stay ignored until their follow-ups fix the core.

## Recheck 1
`cargo test --offline --test sverif`: 12 passed, 0 failed, 0 ignored. F1, F2, F3 closed. F4 stays open (grade B): the SKIPPED and no rows listed there still lack independent evidence; `python3 -I -c "import mpmath"` still fails in the default interpreter, so they stay SKIPPED. No code was changed in this row.

## Recheck 2
`cargo test --offline --test sverif`: 15 passed, 0 failed, 0 ignored (0.56 s). F1, F2, F3 stay closed. D3.1 and D3.23 were closed by the fix row and still pass.
`python3 -I -c 'import mpmath'` now succeeds. `python3 -B -I tools/sverif/fresh_points.py --extend` still fails with `TypeError: '>=' not supported between instances of 'NoneType' and 'int'` in the mpmath matrix code of the clamped plate reference, so fresh S regeneration is SKIPPED; the committed TSV is unchanged.
F4 stays open (grade B). Still SKIPPED or no, with no new independent evidence: D2.19, D3.11 to D3.21, D4.4, D4.7, D4.12, D4.13, D4.14, D4.16, D4.18, D5.10, D5.12, D5.13, D6.1, D6.2, D7.2 to D7.4, D7.7. The code was not changed in this row.

## Fix R3-2 (binding error replay)
New tests `binding_replay_cgo` and `binding_replay_python` in `tests/sverif.rs`: both pass with the release C library built (`cargo test --offline --test sverif binding_replay`: 2 passed, 12.5 s, mostly the cgo compile). D5.10, D5.12 and D5.13 are now yes. These tests also detect a wrong error kind, name, reason, step count or value in the cgo and Python transport, which is part of D7.4. D6.1, D6.2, D7.2, D7.3 and the full D7.4 mutation audit still need a documentation and assertion audit that this test-only row did not do, so they stay SKIPPED under F4.

## Recheck 3
`cargo test --offline --test sverif`: 27 passed, 0 failed, 0 ignored (0.62 s). With the release C library built, `binding_replay_cgo` and `binding_replay_python` pass (26.7 s). F1, F2, F3 stay closed.
`python3 -B -I tools/sverif/fresh_points.py --extend` exits 0 and writes 342 rows; the committed TSV is unchanged. Its clamped plate reference now checks the full determinant root (S) against the scalar root (O), so fresh S is no longer SKIPPED.
Closed by the R3-1 probes, which all pass: D2.19, D3.11 to D3.21, D4.4, D4.7, D4.12, D4.13, D4.14, D4.16, D4.18. D5.10, D5.12, D5.13 stay yes. D7.7 is yes: the gate is green.
F4 stays open (grade B) for D6.1, D6.2, D7.2, D7.3 and D7.4: no row has done the per-item documentation, citation, tolerance and mutation audit. Follow-ups: SVERIF-FIX-R4-1 and SVERIF-FIX-R4-2. No code was changed in this row.

Historical grade: B 2026-12-07 d0da056

## Independent recheck, 2026-12-31

Base inspected: `048bf65407f4b42188bb3a40f0d6b466ec01d90a`.
The current statement table and findings below supersede the historical audit above.
The checklist remains frozen to forty plain APIs and 45 output components per precision.
Measured-number, ratio, SIMD and later APIs are outside that checklist.
This recheck changes no production code, fixture, oracle or task plan.

Focused verification: `mw-test --full tests/sverif.rs` exits zero: 37 passed,
zero failed, zero ignored, 0.55 seconds of test execution. This first run lacks
the release C library; the two binding tests return early with SKIPPED messages.
Their harness status alone is not binding evidence.

`python3 -I tools/sverif/package_specs.py --check` reports 27 matching contracts.
`python3 -I tools/bibliography.py --check` reports `bibliography: ok`.
`python3 -I tools/check_specs.py` reports 27 implemented specs, 132 items, all consistent.
`python3 -I tools/check_fixtures.py` reports five files matching MANIFEST.

The final dispositions and statement table follow after the remaining focused checks.
