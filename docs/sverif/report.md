# SVERIF verification report

Independent recheck after R5: 2027-01-01.
Base inspected: `99044dbb77ddc50f3c4baef4a79eb87df3224c98`.
Grade **B**, the lowest grade of the open findings and limits below.
This report supersedes the historical repair dispositions and earlier rechecks.
The checklist in `dod.md` is unchanged: forty plain APIs, both precisions,
and 45 output components per precision. Later measured-number, ratio and SIMD
surfaces are outside that frozen checklist. No implementation is corrected here.

## Commands and results

- **V1:** `RICEMATH_REPO_TESTS=1 mw-test --full tests/sverif.rs`:
  Final run: 45 passed, zero failed, zero ignored, 1.25 seconds after native
  release artifacts were built (the first successful artifact-enabled run took
  15.95 seconds). Both native binding tests execute; missing artifacts
  are failures. The initial run failed those two tests and passed 43; the
  cause was the absent C release library, not a numerical failure.
- **V2:** `RICEMATH_REPO_TESTS=1 mw-test --full tests/sverif.rs --no-default-features`:
  45 passed, zero failed, zero ignored, 1.26 seconds (10 seconds including
  compilation). `RICEMATH_REPO_TESTS=1` makes missing C libraries or binding
  tools a failure instead of an early-return skip.
- **V3:** `python3 -B -I tools/sverif/fresh_points.py --check`:
  exits zero, `342 rows independently reproduced`. This recomputes tuples,
  independent references and bounds; it does not rewrite the committed TSV.
  Versions printed by the same isolated `python3 -B -I` interpreter before
  running the check: mpmath 1.3.0, numpy 2.3.5, scipy 1.16.3; precision 200 bits.
  They differ from pinned mpmath 1.4.1, numpy 2.5.5, scipy 1.18.1, so F4-L1
  remains LIMIT B. Nothing was installed or downloaded.
- **V4:** `python3 -B -I tools/sverif/fresh_points.py --bindings` after native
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
  exits zero, all eighteen selected targets pass, 16 seconds including compilation.
- **V8:** Package-generator regression, evaluated with `runpy.run_path` and a
  temporary root: matching bundle passes; stale bundle raises exactly
  `packaged specs differ: run tools/sverif/package_specs.py`; both check paths
  preserve file contents and modification times. Result:
  `package_specs: matching pass, stale rejected, check mode never writes`.
- **V9:** `python3 -I tools/lint/check_lints.py`: `lint standard v1: ok,
  1 baseline exceptions`. `ruff check --config tools/lint/ruff-baseline.toml
  tools tests`: `All checks passed!`. No lint exception is added.

- **V10:** `python3 -B -I tools/sverif/recheck_estimates.py --check`:
  `independent R5 calculations: all analytical cross-checks pass`. The 80-digit
  independent supplement [recheck_calculations.md](recheck_calculations.md)
  checks secant/Johnson truncation terms, all four alignment endpoint leading
  terms against separately solved characteristic equations, the nearest-integer
  foundation correction, fixed-end/deflection Taylor remainders and both
  caller-type clamped arithmetic envelopes. It calls no crate or binding and
  reads none of the old recorded estimates. Its own checks are below one second.
- **V11:** `node tools/sverif/recheck_report.mjs`:
  `R5 report: B; 67 keyed recalculations; 4 open findings/limits; versions and exclusions explicit`.

The preceding recheck's first default/no_std runs had no release C library.
Their two binding tests returned early, despite reporting harness success.
Those historical runs are not accepted as binding evidence. Current V1/V2 with built artifacts and V4 supersede those skips.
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
| D7.3 | partial, OPEN B | V10 independently recalculates all 67 property/root-residual/truncation sites; six supported envelopes agree, 61 total numerical budgets remain missing. The 216-site inventory and all fresh-bound audits pass; inventory coverage does not close F4-T. |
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

- **F4-T — OPEN B, D7.3:** the R5 inventory repair is independently verified:
  all 216 assertion sites match source and packaged evidence, and the eighteen
  validation suites pass (V7). All 67 requested property/root-residual/truncation
  sites have a new keyed calculation in [recheck_bounds.md](recheck_bounds.md).
  Six supported bounds agree; 61 sites still lack a certified total numerical
  error bound. Every new or differing partial estimate is identified per key.
  V10 independently recomputes the quantitative terms and checks them against
  high-precision formulas. Passing the numerical checks does not close the
  missing caller-arithmetic, libm, branch and root enclosures. No assertion,
  implementation or generated R5 bound inventory is changed.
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
f32-rounded tuple `(0.17299999296665192, 0.4999000132083893)`. Their lowest
root lies outside the oracle interval. Neither is counted among the 342 passing rows. Supported free-edge endpoint probes pass;
this documented interval limit is retained, not silently extrapolated.

`node tools/sverif/recheck_report.mjs` checks all 67 keys against the TSV,
rejects duplicates, computes the lowest OPEN/LIMIT grade, checks the inspected
base/date, versions and excluded tuples, and requires each open ID in follow-ups.
It failed before the report update on the historical final line; its passing
result is recorded in V11. D7.7 remains SKIPPED, not a local GATE GREEN claim.

## Historical packaged-audit evidence (retained)

V5 freshly checks the complete generated bundle against all 27 implemented
repository specs; V8 freshly checks matching/stale/no-write generator behavior.
The archive execution below is retained evidence from the preceding recheck,
not an archive build or run of this inspected base.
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

SVERIF: B 2027-01-01 99044dbb77ddc50f3c4baef4a79eb87df3224c98
