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
The suites of the other frozen APIs remain open.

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
