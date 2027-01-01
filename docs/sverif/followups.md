# SVERIF follow-ups after the independent R5 recheck

Date: 2027-01-01. Inspected base: `99044dbb77ddc50f3c4baef4a79eb87df3224c98`.
Grade B: F4-T and F4-L1/L2/L3 remain open. No production repair was made.

The new independent calculation is in `recheck_bounds.md`, with reproducible
80-digit calculations in `recheck_calculations.md`. All 67 requested sites
were recalculated: six supported envelopes agree; the 61 keyed missing total
bounds below remain open. The new estimates include finite-step, implicit-root,
pole-distance and integer-mode contributions; none supplies an unproved libm
or branch error budget. The following F4-T inventory record is preserved exactly
because the packaged assertion audit compares it with generated evidence.
It records remaining obligations, not newly authorized changes or a task plan.
All 45 sverif tests pass with required binding artifacts in std and no_std;
all eighteen validation suites and all fresh binding replays also pass.

## F4-T — B — independent tolerance review remains open

Given every numerical assertion for the forty frozen APIs, when its expected
value and tolerance are reviewed independently, then each bound is traced to
its applicable spec, fixture policy or analytical property/truncation estimate.
Record every assertion location and the supporting derivation. The fresh TSV
bound audits and independent regeneration pass, but do not inspect every
property/root-residual/truncation inequality. Do not mark D7.3 wholly yes from
those narrower tests. No production repair is authorized by this recheck.

First nine suites (euler, secant, johnson, alignment, alignment_inverse,
torsional, ltb, plate, beamcolumn) are reviewed: `assertion_bounds.tsv` has
every assertion and `assertion_bounds.md` has the statement, estimate and result
of each property, root residual and truncation assertion. Four bounds were
tightened to 0 (exact derivation; tests pass): euler:doubling_the_length_quarters_the_load:1
and :2, alignment:symmetric_in_the_two_ends:1 and :2. No code defect was found.
The remaining nine suites (foundation, stepped_column, secant_unequal,
beamcolumn_fixed, beamcolumn_deflection, tangent_modulus, ltb_mono,
plate_clamped, plate_free) now add 108 keyed assertion sites, bringing the
inventory to 216. Counts are of macro sites per function, not runtime loop
iterations. The first-batch records and unresolved findings remain intact.
The plate_clamped:properties:3 identity bound was tightened from 32 to 16
caller-type epsilons by the basic-arithmetic derivation in assertion_bounds.md.
No production-code defect was identified. Missing error estimates below keep
D7.3 open; the inventory alone does not close the independent bound review.

Assertion coverage is repaired: `audit::assertion_inventory_covers_all_eighteen_suites`
checks all 216 macro sites by file, function and ordinal, including text/count
assertions. Missing, extra, duplicate and displaced keys and empty numeric
fields have in-memory regression cases. `audit::assertion_test_bounds_match_source`
rejects stale recorded predicates; `audit::supported_property_bounds_are_no_wider_than_permitted`
checks the supported envelopes from both reviews.
`audit::assertion_derivations_cover_combined_inventory` checks every keyed
property/root-residual/truncation statement, estimate and prescribed result
in both the packaged review and the combined document, and requires every
missing estimate below to remain in this section.
Proving command: `RICEMATH_REPO_TESTS=1 mw-test --full tests/sverif.rs -- audit::`.
The eighteen validation suites also pass through the focused Rust runner.
`RICEMATH_REPO_TESTS=1 mw-test --full tests/sverif.rs` passes all 45 tests
in 12.26 seconds, including both binding replays after the C library is built.
The two assertion-review suites pass all ten tests; focused clippy is clean.
The mathematical estimates listed below stay open; no unsupported tolerance
was tightened, no tolerance widened, no check removed and no production result
changed. Whole-gate certification remains the separate merge-test obligation.

Assertions with `no estimate found` (key `file:function:number`; no tolerance was
widened, no check deleted, and the bound stays as the test has it; no input was
measured in permitted-bound units because no permitted bound exists):

- `euler:slenderness_inverts_stress:1`
- `secant:inverse_gives_the_yield_stress_back:1`
- `secant:inverse_gives_the_yield_stress_back:2`
- `secant:stress_rises_with_load_and_eccentricity:1`
- `secant:stress_rises_with_load_and_eccentricity:2`
- `secant:stress_rises_with_load_and_eccentricity:3`
- `johnson:parabola_meets_euler_at_the_transition:1`
- `johnson:parabola_meets_euler_at_the_transition:2`
- `johnson:parabola_meets_euler_at_the_transition:3`
- `johnson:parabola_meets_euler_at_the_transition:4`
- `johnson:rankine_is_below_yield_and_euler:1`
- `alignment:factor_rises_with_equal_end_restraint:1`
- `alignment:factor_rises_with_equal_end_restraint:2`
- `alignment:end_limits:1`
- `alignment:end_limits:2`
- `alignment:end_limits:3`
- `alignment:end_limits:4`
- `alignment_inverse:round_trips_and_properties:1`
- `alignment_inverse:round_trips_and_properties:2`
- `alignment_inverse:round_trips_and_properties:4`
- `torsional:coupled_load_is_below_each_flexural_load:1`
- `torsional:symmetric_at_full_h_is_the_minimum:1`
- `torsional:zero_x_offset_matches_the_symmetric_root:1`
- `ltb:length_inverts_moment:1`
- `ltb:moment_falls_with_span:1`
- `ltb:zero_warping_has_the_torsional_limit:1`
- `plate:whole_numbers_have_coefficient_four:1`
- `plate:whole_numbers_have_coefficient_four:2`
- `plate:coefficient_is_at_least_four:1`
- `plate:continuous_across_a_crossing:1`
- `plate:biaxial_with_phi_zero_matches_compression:1`
- `plate:biaxial_with_phi_zero_matches_compression:2`
- `beamcolumn:properties:4`
- `beamcolumn:equal_end_moments_give_the_secant:1`

Second-batch assertions with `no estimate found` (same disposition as above):

- `foundation:foundation_properties_and_input_errors:2`
- `foundation:foundation_properties_and_input_errors:3`
- `foundation:foundation_properties_and_input_errors:4`
- `stepped_column:properties:1`
- `stepped_column:properties:2`
- `secant_unequal:rows_and_properties:8`
- `secant_unequal:rows_and_properties:9`
- `beamcolumn_fixed:properties:3`
- `beamcolumn_fixed:properties:4`
- `beamcolumn_fixed:properties:5`
- `beamcolumn_deflection:properties:2`
- `beamcolumn_deflection:properties:3`
- `beamcolumn_deflection:properties:4`
- `tangent_modulus:properties:2`
- `tangent_modulus:properties:3`
- `tangent_modulus:properties:4`
- `ltb_mono:route_p_properties:1`
- `ltb_mono:route_p_properties:2`
- `ltb_mono:route_p_properties:3`
- `plate_clamped:properties:1`
- `plate_clamped:properties:2`
- `plate_clamped:properties:5`
- `plate_clamped:extreme_aspect_ratios_terminate:1`
- `plate_free:properties:1`
- `plate_free:properties:2`
- `plate_free:properties:3`
- `plate_free:properties:4`

## F4-L1 — B — pinned oracle environment is unavailable

Given the named pinned oracle environment, when its isolated interpreter prints
mpmath 1.4.1, numpy 2.5.5 and scipy 1.18.1 and runs
`python3 -B -I tools/sverif/fresh_points.py --check`, then record reproduction
of all 342 supported rows. This recheck instead printed mpmath 1.3.0, numpy
2.3.5 and scipy 1.16.3, and reproduced 342 rows with exit zero. That does not
close pinned reproduction. Install and download nothing in this task.
Keep the exclusions `(0.173, 0.4999)` and
`(0.17299999296665192, 0.4999000132083893)` explicit and outside the pass count.

## F4-L2 — B — approved source text and upstream inventory are absent

Given an approved public academic paper, government publication or work with
an MIT/Apache-2.0-compatible licence and an upstream function inventory, when
comparison is possible, then record the read source, actual locator, functions
and exclusions. The repository has neither the required mechanics text nor
that inventory. Paid standards and GPL/LGPL material cannot close this limit
under the owner decision. No source, locator or complete coverage is invented;
this limit cannot be closed by a numerical repair in this repository.

## F4-L3 — B — current-head merge certification is outstanding

Given this head, when merge tests run `tools/gate.sh`, then require exit zero
and final line `GATE GREEN`. D7.7 is SKIPPED locally because the final launcher
instruction explicitly prohibits whole-gate execution here. Coverage and full
runtime/mutation certification remain separate merge obligations. Focused
verification, tool presence or a gate result from an older commit is not a
substitute. No gate step, pause control or service was changed.
