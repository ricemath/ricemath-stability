KEY_TAIL: SVERIF-FIX-R4-1-DOC-AND-CITATION-AUDIT
TITLE: Audit public docs and citations against each spec
SIZE: m
DEPENDS_ON: none
TEXT:
Findings: F4 (D6.1, D6.2). Turn on ignored tests: none. Add a test in tests/sverif.rs that reads each implemented spec and the rustdoc of its public items, and checks units (radians for angles), input meanings, accepted endpoints, output components, error conditions and the citation with source, locator and read status. A mismatch found in src/ is recorded as a finding, not fixed.
Files it may change: tests/sverif.rs, docs/sverif/report.md
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each implemented spec and its public items, when the new doc audit test in tests/sverif.rs runs, then every item names units, endpoints, outputs and errors that agree with its spec, or the test is ignored and names a new finding.
2. Given each public item, when the audit reads its citation, then it has source, locator and read status, and no item with read status none has an equation or page number.
3. Given docs/sverif/report.md, when it is read, then D6.1 and D6.2 are yes with the test name, or still open with the finding id.

KEY_TAIL: SVERIF-FIX-R4-2-ASSERTION-AND-MUTATION-AUDIT
TITLE: Audit test evidence, tolerances and wrong-result detection
SIZE: m
DEPENDS_ON: none
TEXT:
Findings: F4 (D7.2, D7.3, D7.4). Turn on ignored tests: none. Add tests in tests/sverif.rs that list, for each spec function and both types, the O, X and P evidence of every output component; that check each assertion tolerance against the tolerance of its route; and that call each public function with a swapped formula, mode, error or branch result through a local wrapper and show that the relevant assertion fails. Change no line of src/.
Files it may change: tests/sverif.rs, docs/sverif/report.md
Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given every function and output component named by a spec, when the evidence test runs, then each has O, X where available, and P evidence for f64 and f32.
2. Given every numerical assertion of the validation tests, when the tolerance test runs, then no tolerance is wider than its spec or fixture route permits and no expected value comes from the tested code.
3. Given a wrong formula, mode, error or branch result swapped in for a public result, when the relevant assertions run on it, then each wrong result is detected.
4. Given docs/sverif/report.md, when it is read, then D7.2, D7.3 and D7.4 are yes with the test names, or still open with the finding id.

## Disposition of open findings (STAB-SVERIF-FIX-OPEN-FINDINGS)

The task records above are retained as history. These dispositions cover every open
finding and historical SKIPPED/no statement; they do not assign a verification grade.
The checklist freezes the forty plain APIs. Later measured-number and ratio APIs
are outside that independent checklist, rather than silently counted as audited.

- Packaged-audit review findings: repaired. The standalone Cargo package carries
  only the original spec subset, which made `audit::documentation_contracts`
  panic and `audit::evidence_matches_frozen_spec_signatures` compare forty APIs
  against twenty-one. Both failures were reproduced in an unpacked pre-repair
  archive. `tools/sverif/package_specs.py` now generates the complete implemented
  spec text under `tests/sverif/generated/specs.yaml`, included in the package.
  The audit checks every available spec against that bundle before using all
  bundled contracts. `python3 -I tools/sverif/package_specs.py --check` checks
  the full repository correspondence in a new gate part. The repaired unpacked
  archive passes `mw-test --full tests/sverif.rs`, including both retained
  regressions, without loading Python or another tool for the contract audits.
  No package-file allowance or audit coverage was weakened.
- F1: repaired previously; `tests/sverif.rs::f1_inverse_alignment_argument_order`
  checks the first invalid argument in both precisions.
- F2: repaired previously; `tests/sverif.rs::f2_johnson_transition_intermediate_overflow`
  checks the finite transition for equal maximum f32 inputs.
- F3: repaired previously; `f3_every_public_function_documents_arithmetic_policy`
  and `f3_every_public_function_has_an_f32_doc_example` remain enabled.
- F4 / D6.1: repaired missing unit contracts and input meanings in later APIs.
  `audit::documentation_contracts` reads implemented specs and checks each frozen
  API's input names, meaningful contract fragments, units, endpoints, result
  components and error documentation. It failed on missing amplification units
  before repair. This is a regression audit of the reviewed contracts, not a
  general natural-language equivalence prover.
- F4 / D6.2: repaired the missing audit. `audit::citation_contracts` checks source,
  locator and read status in every implemented spec; `documentation_contracts`
  checks each frozen API's honest missing/unread references. The existing
  `python3 -I tools/bibliography.py --check` checks the register and generated
  citations. Unread books remain unread; no source locator is invented.
- F4 / D7.2: repaired. `audit::evidence_matches_frozen_spec_signatures`,
  `evidence_per_component`, `independent_x_evidence_per_component` and
  `component_properties_both_types` cover all forty APIs and all 45 components
  per precision. O is fresh mpmath; X is fresh numpy or existing independent
  generated fixture data; P includes finite outputs, positive mechanical values,
  integer modes, and the existing per-argument domain matrix and named probes.
  Missing X for inverse alignment and both stiffness components was detected
  before adding the direct numpy route to the generator.
- F4 / D7.3: repaired the concrete vacuous-bound defect. Fresh replay and mutation
  tests now use the same predicate. `fresh_tolerances_are_discriminating` rejects
  bounds admitting zero/doubled answers; `fresh_bounds_follow_fixture_policy`
  checks unchanged functions against their original fixture factors and the
  inverse-sway cancellation factor. Amplification bounds are now PLAN D10's
  smallest power of two at least max(16, four times the independent mirror error
  in eps units), measured at each rounded tuple. Previously, inheriting a
  near-pole fixture maximum and multiplying by pole sensitivity counted that
  sensitivity twice. `wrong_results_are_rejected` failed before regeneration.
  `python3 -B -I tools/sverif/fresh_points.py --check` independently recomputes
  tuples, references and factors without consulting Rust. This closes the
  audited route bounds. A universal semantic claim about every numerical
  assertion in every test is not made: property and truncation assertions use
  their own analytical limits, and require independent review of those limits;
  no automatic comparison can infer their intended mathematical statement.
- F4 / D7.4: repaired the missing local wrong-result audit.
  `audit::wrong_results_are_rejected` substitutes zero, NaN, sign reversal,
  doubled values, identity-branch witnesses, adjacent integer modes and error results in each component
  and both precisions. `wrong_error_kinds_and_arguments_are_rejected` substitutes
  success, different error kinds and wrong argument names for every invalid
  argument. The same numerical predicate is used by `fresh_f64`/`fresh_f32`.
  These are targeted mutations, not a claim of exhaustive source mutation.
- Historical D2.19, D3.11–D3.21, D4.4, D4.7, D4.12–D4.14, D4.16 and D4.18:
  repaired by the existing named `probe_*` tests in `tests/sverif.rs`; retained
  and run with this repair. No ignored test remains in that file or its audit.
- Historical D5.10, D5.12 and D5.13: repaired by the existing cgo/Python replay
  tests and `tools/sverif/fresh_points.py --bindings`. Binding executions still
  require their built artifacts; absence is a skip, never evidence of a pass.
- Historical fresh-S clamped determinant failure and missing local oracle imports:
  repaired; full offline generation now succeeds and writes 342 rows. The
  unsupported free-edge point near alpha=0.173, nu=0.4999 is explicitly reported
  outside the oracle's lowest-root interval, as the public API documents;
  existing supported free-edge boundary probes remain enabled.
- Pinned oracle reproduction: cannot be closed with repository contents alone.
  Local versions are mpmath 1.3.0, numpy 2.3.5, scipy 1.16.3; the generated header
  identifies them honestly. Reproduction in the separately pinned versions
  needs that installed environment. No version or source provenance was guessed.
- Upstream text/inventory/adapter comparison (including D1.21 and the opening
  SKIPPED statement in dod.md): cannot be closed from repository contents.
  Approved upstream text/inventory is absent. The audit makes no assertion of
  complete upstream coverage. No paid standard or prohibited source was read.
- Historical public-api, coverage, Wine/private-namespace and whole-gate skips:
  cannot be re-certified by these focused checks. Full gate/coverage/runtime
  execution belongs to merge tests under this task's launcher rules. Historical
  successful gate evidence remains historical; this repair adds no skip or
  weakened check. Cargo-mutants exhaustiveness similarly needs its own tool run;
  the local targeted mutation evidence above does not impersonate that run.

Validation evidence for this disposition: 37 verification tests pass in both
feature modes; all 18 original module test targets pass. Independent `--check`
reproduces 342 rows; `--bindings` passes 342 C/Python and wasm components plus
Go/cgo values and error payloads after local builds. Focused Clippy, rustfmt,
Ruff, bibliography, specs and fixture MANIFEST checks pass. The full gate was
not run, as required by the launcher; it remains a merge-test obligation.

Retained package-generator lint finding: repaired. The stale-bundle diagnostic
is assigned to a variable before raising `SystemExit`, preserving its text and
failure behavior. `ruff check --config tools/lint/ruff-baseline.toml tools tests`
and `python3 -I tools/lint/check_lints.py` pass without a new exception or a
baseline change. `python3 -I tools/sverif/package_specs.py --check` confirms all
27 contracts match. A temporary-root check confirms a matching bundle passes,
a stale bundle raises the original diagnostic, and neither check writes output.
The unpacked archive again passes `mw-test --full tests/sverif.rs` (37 passed,
zero ignored), including both retained audit regressions. Default and no_std
repository runs also pass all 37 tests; workspace and SIMD Clippy pass with
warnings denied. The full gate remains reserved for merge tests.
