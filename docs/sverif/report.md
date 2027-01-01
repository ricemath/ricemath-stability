# SVERIF verification report

Independent recheck: 2026-12-31.
Base inspected: `048bf65407f4b42188bb3a40f0d6b466ec01d90a`.
Grade **B**, the lowest grade of the open findings and limits below.
This report supersedes the historical repair dispositions and earlier rechecks.
The checklist in `dod.md` is unchanged: forty plain APIs, both precisions,
and 45 output components per precision. Later measured-number, ratio and SIMD
surfaces are outside that frozen checklist. No implementation is corrected here.

## Commands and results

- **V1:** `RICEMATH_REPO_TESTS=1 mw-test --full tests/sverif.rs -- --nocapture`:
  37 passed, zero failed, zero ignored, 1.49 seconds. Both native binding
  tests execute after the release build; missing artifacts/tools are failures.
  An earlier artifact-enabled run also passed all 37 tests in 19.39 seconds,
  including the initial Go compilation.
- **V2:** `RICEMATH_REPO_TESTS=1 mw-test --full tests/sverif.rs --no-default-features`:
  37 passed, zero failed, zero ignored, 1.86 seconds. The flag makes missing C
  libraries or binding tools a failure instead of an early-return skip.
- **V3:** `python3 -B -I tools/sverif/fresh_points.py --check`:
  exits zero, `342 rows independently reproduced`. This recomputes tuples,
  independent references and bounds; it does not rewrite the committed TSV.
  Local versions: mpmath 1.3.0, numpy 2.3.5, scipy 1.16.3; precision 200 bits.
- **V4:** `python3 -I tools/sverif/fresh_points.py --bindings` after native
  and wasm release builds: exits zero; C/Python each replay 342 components,
  wasm replays 342 components, and Go/cgo fresh replay and reachable payloads pass.
  The builds use `nice -n 10 cargo build --offline --locked -j 2 --release`
  with `-p ricemath-stability-capi -p ricemath-stability-wasm`, plus a separate
  wasm build with `-p ricemath-stability-wasm --target wasm32-unknown-unknown`.
  The wasm artifact is copied to `target/wasm/` before replay.
- **V5:** `python3 -I tools/sverif/package_specs.py --check`:
  exits zero, `packaged specs: 27 contracts match repository`.
- **V6:** `python3 -I tools/bibliography.py --check`: `bibliography: ok`.
  `python3 -I tools/check_specs.py`: 27 implemented specs, 132 items, all consistent.
  `python3 -I tools/check_fixtures.py`: five files match MANIFEST.
- **V7:** `mw-test --full` with the eighteen original module test files:
  `tests/{euler,secant,johnson,alignment,alignment_inverse,torsional,ltb,plate,
  beamcolumn,foundation,stepped_column,secant_unequal,beamcolumn_fixed,
  beamcolumn_deflection,tangent_modulus,ltb_mono,plate_clamped,plate_free}.rs`:
  exits zero, all selected targets pass, five seconds including compilation.
- **V8:** Package-generator regression, evaluated with `runpy.run_path` and a
  temporary root: matching bundle passes; stale bundle raises exactly
  `packaged specs differ: run tools/sverif/package_specs.py`; both check paths
  preserve file contents and modification times. Result:
  `package_specs: matching pass, stale rejected, check mode never writes`.
- **V9:** `python3 -I tools/lint/check_lints.py`: `lint standard v1: ok,
  1 baseline exceptions`. `ruff check --config tools/lint/ruff-baseline.toml
  tools tests`: `All checks passed!`. No lint exception is added.

The first default/no_std runs had no release C library. Their two binding tests
returned early, despite reporting harness success. Those runs are not accepted
as binding evidence. V1/V2 with built artifacts and V4 supersede those skips.
The isolated interpreter imports mpmath successfully, so the alternate oracle
interpreter is unnecessary.

## Current statement table

“Yes” below applies to the frozen checklist and tested ranges. “Retained”
identifies earlier evidence not independently repeated in this focused recheck;
it is not a new gate or whole-surface certification.

| Statement IDs | Result | Evidence and limit |
|---|---|---|
| D1.1–D1.18 | yes | V1/V2 compile and replay forty plain APIs; `audit::evidence_matches_frozen_spec_signatures` checks the bundled contracts. V5/V6 check repository correspondence. |
| D1.19 | retained | Earlier sealed-Float/Error review; no shared API implementation changes in this task. |
| D1.20 | yes | V6: 27 implemented specs, 132 items, all consistent; the numerical replay and probes run in V1/V2. |
| D1.21 | yes, limit recorded | No upstream inventory is present under `docs/sources/`; no complete upstream API coverage is claimed. F4-L2 remains B. |
| D1.22 | yes | F3 policy/example tests pass; PLAN.md Later separates implemented extensions from deferred design-code content. |
| D1.23 | partial, retained | V1/V2 verify std/no_std host tests. Embedded builds, all-feature safety and complete dependency policy are not re-certified here; the approved num_core exception applies. Whole-gate evidence awaits merge tests. |
| D2.1–D2.18 | yes | `fresh_f64`, `fresh_f32`, `original_fixture_replay`, independent V3 and V7; 342 fresh component rows. Oracle exclusions below remain explicit. |
| D2.19 | yes | `probe_root_residuals`, V1/V2, and the independent clamped determinant comparison in V3. |
| D2.20 | yes | V3 uses independent mpmath/numpy oracle modules; no crate or binding output supplies an expected value. |
| D3.1 | yes | `special_value_matrix_f64`, `special_value_matrix_f32`; every argument of all forty APIs, V1/V2. |
| D3.2, D3.22 | yes | F1/F2 regressions and both fresh precision replays, V1/V2. |
| D3.3–D3.10 | yes | V7 input/property tests, V1/V2 special-value matrices and fresh replay; F2 regression covers D3.5. |
| D3.11–D3.21 | yes | `probe_alignment_inverse_range_ends`, `probe_foundation`, `probe_later_range_ends`, `probe_secant_unequal_ends`, `probe_beamcolumn_joins_and_poles`, `probe_clamped_plate_lowest_mode`, `probe_free_edge_range_ends`, `probe_branch_boundaries`, V1/V2. |
| D3.23 | yes | `reachable_error_payloads`, `infeasible_inverse_payloads`, `overflowed_alignment_root_payloads`, `probe_inverse_round_trip_and_not_converged_payload`, V1/V2. |
| D4.1–D4.3, D4.5, D4.6, D4.8–D4.11, D4.15, D4.17 | yes | V7 named module property tests; V1/V2 component properties supplement rather than replace mechanical identities. |
| D4.4, D4.12 | yes | `probe_branch_boundaries`, V1/V2. |
| D4.7 | yes | `probe_foundation`, V1/V2. |
| D4.13, D4.18 | yes | `probe_unit_change`, `probe_dimensional_scaling`, V1/V2. |
| D4.14 | yes within oracle interval | `probe_clamped_plate_lowest_mode`, `probe_free_edge_range_ends`, V1/V2; V3 clamped full determinant and scalar root agree. Two unsupported free-edge tuples remain excluded explicitly. |
| D4.16 | yes | `probe_endpoint_and_series_join_continuity`, `probe_beamcolumn_joins_and_poles`, V1/V2. |
| D5.1 | retained | Earlier binding-first review and frozen declaration inventory; no task-service reads or added binding surface. |
| D5.2–D5.9, D5.11 | partial, retained | V4 freshly checks numerical transport and reachable payloads. Original C boundary, concurrent-call and complete binding declaration tests remain earlier evidence, not a new full binding certification. |
| D5.10, D5.12 | yes for tested payloads | `binding_replay_cgo`, `binding_replay_python`, V1/V2 with artifacts; V4 extends reachable payload replay. |
| D5.13 | yes for new-point replay; concurrency retained | V4 covers all forty C/Python/wasm/Go APIs and the twenty-one base cgo APIs, both precisions. Earlier thread tests are not rerun here. |
| D6.1 | yes for audited contracts | `audit::documentation_contracts`, V1/V2. Reads specs, input names, reviewed contract fragments, units, endpoints, result shapes and errors; not a general prose-equivalence proof. |
| D6.2 | yes | `audit::citation_contracts`, `audit::documentation_contracts`, V1/V2, and V6 bibliography check. Unread sources keep missing locators. |
| D6.3, D6.4, D6.5 | yes for F3 regressions | Both `f3_*` tests, V1/V2; policy and f32 example presence plus current PLAN Later text. Full rustdoc execution remains a gate obligation. |
| D7.1 | yes | V3 independent regeneration and V6 MANIFEST check; committed fixture and oracle files are unchanged. |
| D7.2 | yes for frozen APIs | `audit::evidence_per_component`, `evidence_matches_frozen_spec_signatures`, `independent_x_evidence_per_component`, `component_properties_both_types`, V1/V2; 45 components per precision. |
| D7.3 | partial, OPEN B | Fresh route bounds reproduce in V3; `fresh_tolerances_are_discriminating` and `fresh_bounds_follow_fixture_policy` pass. No exhaustive independent audit of every property/truncation tolerance exists: F4-T. |
| D7.4 | yes for targeted substitutions | `audit::wrong_results_are_rejected`, `wrong_error_kinds_and_arguments_are_rejected`, V1/V2: zero, NaN, sign, doubled value, identity branch, adjacent mode and error substitutions. No exhaustive source-mutation claim. |
| D7.5 | yes, limits explicit | Zero ignored verification tests. Actual initial binding skips, oracle exclusions, missing source/environment checks and deferred gate/coverage are disclosed here. |
| D7.6 | yes for focused verification | V1/V2 and all V7 targets finish under one minute per test; no task-plan, Petri-net, fixture or oracle changes, and no board reads. |
| D7.7 | SKIPPED in this recheck | Launcher explicitly prohibits running the whole gate. Earlier GATE GREEN claims concern older heads. Current-head gate certification belongs to merge tests and is not claimed. |

## Findings and limits

**F1 — CLOSED, formerly C — inverse-alignment validation order.**
`f1_inverse_alignment_argument_order` passes in V1/V2: the first invalid
argument is `k` in both precisions. This is executed evidence, not a repair label.

**F2 — CLOSED, formerly C — intermediate overflow in Johnson transition.**
`f2_johnson_transition_intermediate_overflow` passes in V1/V2 for equal maximum
finite f32 inputs. The representable transition is returned instead of NotFinite.

**F3 — CLOSED, formerly B — arithmetic-policy docs and f32 examples.**
`f3_every_public_function_documents_arithmetic_policy` and
`f3_every_public_function_has_an_f32_doc_example` pass in V1/V2.
PLAN.md Later explicitly lists the implemented extensions and bindings.

**F4 — B — remaining validation scope and evidence limits.**
The documentation/citation audit (D6.1/D6.2), per-component O/X/P inventory
(D7.2), targeted mutation detection (D7.4), historical boundary/root/unit probes,
missing local oracle import, clamped determinant generation and fresh binding
replay are closed within the scopes recorded in the statement table.
The following parts remain open or limited, and prevent grade A:

- **F4-T — OPEN B, D7.3:** `tests/sverif/audit.rs` bound tests inspect fresh TSV factors, not
  every numerical assertion in the validation tests. Their passing result and
  V3 reproduction close the repaired vacuous amplification-bound defect only.
  Property, root-residual and truncation inequalities still need a per-assertion
  independent mathematical review. The repair's own disposition expressly
  excludes those inequalities. No universal tolerance pass is inferred.
- **F4-L1 — LIMIT B, pinned oracle reproduction:** installed versions differ
  from mpmath 1.4.1, numpy 2.5.5 and scipy 1.18.1 named in the earlier report.
  V3 proves local independent reproduction only. The pinned environment is not
  supplied offline. No version is relabelled and no source value is guessed.
- **F4-L2 — LIMIT B, upstream text/inventory/adapter:** `docs/sources/` contains
  CI-template material, not approved mechanics texts or an upstream numerical
  inventory. `dod.md` explicitly records that missing input. Complete upstream
  comparison remains unavailable; permitted repository oracle values verify
  the stated formulas, not absent upstream coverage. Prohibited standards and
  GPL/LGPL sources cannot close this limit under the owner rules. No such
  material is read, requested as a workaround, or attributed a fabricated locator.
- **F4-L3 — LIMIT B, full certification:** gate, coverage, Wine/private-namespace
  runtime and exhaustive mutation checks are not executed here. The launcher
  reserves the gate and coverage for merge tests. Availability checks find
  cargo-llvm-cov, cargo-mutants, wine and bwrap, but tool presence does not prove
  execution. cargo-public-api is absent; frozen spec/signature inventory is
  checked instead, with no full exported-surface claim. Historical runtime
  failures and subsequent gate successes are not reproduced or counted as
  current-head evidence. No new gate skip or weaker check is introduced.

V3 also reports two SKIPPED free-edge tuples: alpha=0.173, nu=0.4999 and their
f32-rounded tuple. Their lowest root lies outside the oracle interval. Neither
is counted among the 342 passing rows. Supported free-edge endpoint probes pass;
this documented interval limit is retained, not silently extrapolated.

The report consistency check reads all explicit OPEN/LIMIT grades, takes the
lowest grade, and compares it with the final SVERIF line. It also verifies
that each open finding ID appears in the rewritten follow-ups. Result:
`report consistency: B; 4 open findings/limits; follow-ups match`.

## Packaged-audit review findings

V5 checks the complete generated bundle against all 27 implemented repository
specs. V8 independently verifies matching/stale/no-write generator behavior.
**CLOSED — packaged spec inventory/contract regressions:** a new local archive
from `cargo package --offline --locked --allow-dirty --no-verify -p
ricemath-stability` was extracted under `target/sverif-recheck/`.
`mw-test --full tests/sverif.rs` in that extracted package passes all 37 tests,
zero failed and zero ignored, 0.37 seconds. In particular,
`audit::documentation_contracts` and
`audit::evidence_matches_frozen_spec_signatures` pass with only the archive's
original spec subset plus its generated complete bundle. Those audit tests
require no Python or other external tool at runtime.
The extracted manifest alone receives an empty `[workspace]` table to isolate
it from the ancestor checkout; a command-line Cargo patch points num_core to
the approved vendored dependency. No library, test, spec or bundled contract
is modified. The first archive attempts stopped at the wrapper's rejection
of parent-directory config paths and Cargo's ancestor-workspace detection;
those were invocation failures, not passing tests. The extracted archive lacks
release binding artifacts, so its two binding early returns certify nothing;
repository V1/V2 and V4 provide the actual binding evidence.

SVERIF: B 2026-12-31 048bf65407f4b42188bb3a40f0d6b466ec01d90a
