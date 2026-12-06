# SVERIF verification report

Audit date: 2026-12-06. Base: `4b5f50ede6d7767135da4a88715fa04efa5f2f5b`. Grade **C**, the lowest finding grade. No implementation fixes are included.
Checks below refer to the fixed [definitions of done](dod.md); grouped IDs share the same verdict and evidence. A yes applies only to the stated check, not all possible floating-point inputs.
Fresh evidence: `tests/sverif/generated/fresh_points.tsv`, 334 rows over 40 functions and both types, generated offline using local mpmath 1.3.0, numpy 2.3.5, scipy 1.16.3, at 200-bit precision. These differ from the pinned provenance environment; reproduction there is SKIPPED (F4). Original 21 have 3–6 targeted tuples; later functions have three perturbed ordinary tuples, so full fresh boundary coverage remains open.
Commands use offline locked Cargo, nice level 10 and two jobs. The gate uses `TMPDIR=target/sverif-tmp` and `XDG_CACHE_HOME=target/sverif-cache` resolved from the checkout.

| Statement IDs | Result | Evidence |
|---|---|---|
| D1.1, D1.2, D1.3, D1.4, D1.5, D1.6, D1.7, D1.8, D1.9, D1.10, D1.11, D1.12, D1.13, D1.14, D1.15, D1.16, D1.17, D1.18 | yes | 18 implemented specs / 40 signatures; `tests/sverif.rs::fresh_f64/fresh_f32` compile module calls in spec order; original 21 root exports in `src/lib.rs`. |
| D1.19 | yes | `src/float.rs` sealed trait and libm implementations; `src/error.rs` non-exhaustive enum; core unit tests. |
| D1.20 | yes | `python3 -I tools/check_specs.py`: 18 implemented specs, 40 items, all consistent; `rg -n "todo!|unimplemented!|panic!" src/`: no matches (exit 1). |
| D1.21 | yes | Upstream inventory unavailable; no book text or structural upstream API was inspected. No complete upstream coverage claim; F4. |
| D1.22 | no | F3: `PLAN.md` Later still lists monosymmetric LTB, Python and WebAssembly although corresponding specs/surfaces exist. |
| D1.23 | yes | Cargo manifest: libm only, no dev dependencies; `src/lib.rs` forbids unsafe, feature-gated no_std; gate builds host and thumb; no design-code values found in scoped APIs. |
| D2.1, D2.2, D2.3, D2.4, D2.5, D2.6, D2.7, D2.8, D2.9, D2.10, D2.11, D2.12, D2.13, D2.14, D2.15, D2.16, D2.17, D2.18 | yes | `fresh_f64/fresh_f32`: all 40 functions, 334 component rows; independent O at rounded inputs, route bound from fixtures/data; exact integer modes; TSV records inputs/O/X/k. Main-range evidence, not exhaustive domain proof. |
| D2.19 | SKIPPED | F4: fresh root values pass; a complete independent residual and physical-branch audit for every root API was not performed. |
| D2.20 | yes | Generator imports repository mpmath oracle modules, never Rust or binding results; input rounding precedes O/X; `original_fixture_replay` uses common route helpers. |
| D3.1 | no | F4: existing non-finite/error tests do not establish the full nine-value matrix for every argument of all 40 APIs. |
| D3.2 | no | F1 first-invalid ordering; F2 representable Johnson result lost to intermediate overflow. |
| D3.3, D3.4 | yes | Original module replay tests use common O/X bounds for both types, with input/error/property tests; fresh ordinary and difficult points pass. Scope is the stated tested ranges. |
| D3.5 | no | F2: large finite E/yield transition fails, although transition fixtures and ordinary fresh points pass. |
| D3.6, D3.7, D3.8, D3.9, D3.10 | yes | Original module replay tests use common O/X bounds for both types, with input/error/property tests; fresh ordinary and difficult points pass. Scope is the stated tested ranges. |
| D3.11, D3.12, D3.13, D3.14, D3.15, D3.16, D3.17, D3.18, D3.19, D3.20, D3.21 | SKIPPED | F4: later-spec fixtures and fresh ordinary points pass, but every endpoint/series join, infeasible inverse and mode boundary was not independently re-probed. |
| D3.22 | no | F1 first-invalid ordering; F2 representable Johnson result lost to intermediate overflow. |
| D3.23 | yes | InvalidInput and NotFinite witnesses: core tests; public NotConverged witness: `tests/plate_clamped.rs` huge consecutive-mode precision case; payload assertions there. |
| D4.1 | yes | `tests/euler.rs` property/replay evidence; existing property assertions pass in gate; no exhaustive mathematical proof claimed. |
| D4.2 | yes | `tests/secant.rs` property/replay evidence; existing property assertions pass in gate; no exhaustive mathematical proof claimed. |
| D4.3 | yes | `tests/secant_unequal.rs` property/replay evidence; existing property assertions pass in gate; no exhaustive mathematical proof claimed. |
| D4.4 | SKIPPED | `tests/johnson.rs` property/replay evidence; F4: strict full derivative/scaling/determinant/join obligation not fully established. |
| D4.5 | yes | `tests/alignment.rs` property/replay evidence; existing property assertions pass in gate; no exhaustive mathematical proof claimed. |
| D4.6 | yes | `tests/alignment_inverse.rs` property/replay evidence; existing property assertions pass in gate; no exhaustive mathematical proof claimed. |
| D4.7 | SKIPPED | `tests/foundation.rs` property/replay evidence; F4: strict full derivative/scaling/determinant/join obligation not fully established. |
| D4.8 | yes | `tests/stepped_column.rs` property/replay evidence; existing property assertions pass in gate; no exhaustive mathematical proof claimed. |
| D4.9 | yes | `tests/torsional.rs` property/replay evidence; existing property assertions pass in gate; no exhaustive mathematical proof claimed. |
| D4.10 | yes | `tests/ltb.rs` property/replay evidence; existing property assertions pass in gate; no exhaustive mathematical proof claimed. |
| D4.11 | yes | `tests/ltb_mono.rs` property/replay evidence; existing property assertions pass in gate; no exhaustive mathematical proof claimed. |
| D4.12, D4.13 | SKIPPED | `tests/plate.rs` property/replay evidence; F4: strict full derivative/scaling/determinant/join obligation not fully established. |
| D4.14 | SKIPPED | `tests/plate_clamped / plate_free.rs` property/replay evidence; F4: strict full derivative/scaling/determinant/join obligation not fully established. |
| D4.15 | yes | `tests/beamcolumn.rs` property/replay evidence; existing property assertions pass in gate; no exhaustive mathematical proof claimed. |
| D4.16 | SKIPPED | `tests/beamcolumn_fixed / beamcolumn_deflection.rs` property/replay evidence; F4: strict full derivative/scaling/determinant/join obligation not fully established. |
| D4.17 | yes | `tests/tangent_modulus.rs` property/replay evidence; existing property assertions pass in gate; no exhaustive mathematical proof claimed. |
| D4.18 | SKIPPED | F4: no complete dimensional rescaling matrix across all load, stress, moment and mode APIs. |
| D5.1 | yes | Binding replay sources checked before detailed core review. Absent pyo3/SIMD excluded; Go cgo limited to its declared original 21; no task-service reads. |
| D5.2, D5.3, D5.4 | yes | Generated C header/check, C smoke, `capi/tests/replay.rs`, mutants_1_run_error through mutants_9_run and threads cover present ABI contracts; gate runs them. Later functions also traverse Python/C replay. |
| D5.5, D5.6 | yes | `wasm/tests/check-types.mjs`, `wasm/tests/replay.mjs`: present 40 APIs both types, native bits/status/input and bad-call/detail tests; gate executes Node. |
| D5.7, D5.8 | yes | `go/torsional_test.go::TestEveryRustFunctionHasAGoFunction` counts 40; module replay tests both types; `go/stability_test.go::TestErrors`; gate race tests. |
| D5.9 | yes | `go/cgo/stabilitycgo_test.go`: original 21 APIs and f32 twins compared with pure Go; later missing exports excluded by base contract. |
| D5.10 | SKIPPED | F4: cgo InvalidInput and concurrency tested; NotFinite/NotConverged/boundary mapping lacks a complete public-call payload witness matrix. |
| D5.11 | yes | Python replay FUNCTIONS enumerates all 40 names with f32 twins; native result transport checked through ctypes including result dataclasses. |
| D5.12 | SKIPPED | F4: Python replay tests status/name; part tests cover invalid and loading failures; all six error kinds and complete detail payloads lack independent witnesses. |
| D5.13 | no | F4: fixture transport and C/Python/Go concurrency tests exist; new O tuples are replayed only through Rust, not all binding surfaces. |
| D6.1, D6.2 | SKIPPED | F4: doc-section checker passes; specs retain honest missing/read:none citations. Full per-item units/endpoints/citation agreement not established by that checker. |
| D6.3 | no | F3: e.g. euler_load and k_braced rustdoc lack an explicit caller-type arithmetic statement; current doc checker accepts them. |
| D6.4 | yes | 40 numerical doctests plus two crate examples compile and run; gate also checks C/Node/Python/Go examples. Examples do not prove every f32 policy. |
| D6.5 | no | F3: `PLAN.md` Later still lists monosymmetric LTB, Python and WebAssembly although corresponding specs/surfaces exist. |
| D7.1 | yes | `python3 -I tools/check_fixtures.py`: 5 files match MANIFEST; fresh generator uses independent oracle formulas, not crate output. |
| D7.2, D7.3, D7.4 | SKIPPED | F4: existing replays and `tests/replay_guard.rs` reject wrong values/errors; complete assertion-tolerance and mutation audit of every component/property not performed. |
| D7.5 | yes | Exactly two ignored tests, linked to C findings F1/F2; coverage, upstream and unavailable checks explicitly listed in F4. |
| D7.6 | yes | Focused run: 3 passed, 2 ignored, 0.62 s total; pure repository reads/calculations; no board/API/Petri/plan changes; protected files unchanged against base. |
| D7.7 | SKIPPED | Gate running; final exit and last line pending. |

**F1 — C — D3.2:** `alignment::g_for_k_braced(0_f64,0)` must report first argument `k`; it reports `InvalidInput { name: "gb", .. }`. `src/alignment.rs` checks gb first (also in sway). Proof: ignored `f1_inverse_alignment_argument_order` fails its k assertion.
**F2 — C — D3.5, D3.22:** `johnson_transition(f32::MAX,f32::MAX)` should be pi*sqrt(2), approximately 4.4428829381583662, from `tools/oracle/formulas.py::johnson_transition` with equal exact rounded arguments. Actual: `Err(NotFinite)` because `2*e` overflows. Ignored `f2_johnson_transition_intermediate_overflow` fails on unwrap. This is an extreme-input error, not an ordinary-range failure.
**F3 — B — D1.22, D6.3, D6.5:** arithmetic-policy rustdoc omissions and stale Later text. Proof: `python3 -I tools/lint/check_fn_docs.py` exits 0 despite no arithmetic-policy sentence in euler_load or k_braced; compare PLAN Later with implemented ltb_mono spec and Python/wasm declarations.
**F4 — B — validation gaps and all SKIPPED rows:** unavailable approved upstream texts/inventory/adapter, pinned oracle environment, complete new binding O replay, exhaustive special values/joins/scaling, full doc/assertion/mutation audit. Existing passing tests cannot supply the omitted evidence. No function absence is inferred from an open or absent binding surface.
Tool availability: `cargo public-api` absent (used src/lib.rs exports and specs); `cargo llvm-cov --offline --locked -j 2 --summary-only --lib --tests` exits 1: llvm-tools-preview unavailable, attempted component installation fails on read-only cache. Coverage is SKIPPED and gives no correctness evidence. No upstream source path was supplied or downloaded. Clamped fresh O uses the symmetric scalar determinant; fresh S is SKIPPED because the installed mpmath determinant solver raised TypeError in gen_plate_clamped.reference. Existing committed O/S/X plate fixtures still replay.
`cargo test --offline --locked -j 2 --test sverif`: `3 passed; 0 failed; 2 ignored`, 0.62 s. `cargo test --offline --locked -j 2 --test sverif -- --ignored`: exit 101, `f1_inverse_alignment_argument_order ... FAILED`, `f2_johnson_transition_intermediate_overflow ... FAILED`; `0 passed; 2 failed`, 0.00 s. The failures are intentional witnesses and stay ignored until their follow-ups fix the core.

SVERIF: C 2026-12-06 4b5f50ede6d7767135da4a88715fa04efa5f2f5b
