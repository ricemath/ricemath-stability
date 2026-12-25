# Guide index: which buckling function do I need?

This index lists every how-to page of ricemath-stability, grouped like the [README](../../README.md#what-you-can-compute), and maps common questions to pages.

## Column buckling

- [Euler column buckling](euler-column-buckling.md): critical load, stress and slenderness of an ideal elastic column.
- [Secant column stress](secant-column-stress.md): largest stress of an eccentrically loaded pinned column.
- [Johnson and Rankine-Gordon column stress](johnson-rankine-column-stress.md): stress of short and intermediate columns.
- [Effective length factors](alignment-chart-effective-length.md): braced and sway K from the alignment chart equations.
- [Torsional and flexural-torsional buckling](torsional-column-buckling.md): torsional and coupled buckling loads.

## Beams, plates and beam-columns

- [Lateral-torsional beam buckling](lateral-torsional-beam-buckling.md): critical moment and span between lateral supports.
- [Simply supported plate buckling](simply-supported-plate-buckling.md): buckling coefficient and critical stress of a plate.
- [Beam-column moment amplification](beam-column-moment-amplification.md): P-delta amplification of a pinned member.

## Numbers with an uncertainty

- [Numbers with an uncertainty](numbers-with-an-uncertainty.md): give each input a value and a `std_dev`, and get the result with its `std_dev`.

## Which function do I need?

| Question or synonym | Function | Page |
|---|---|---|
| Euler critical load, buckling load of a pinned column | `euler_load` | [Euler](euler-column-buckling.md) |
| Critical stress, slenderness ratio | `euler_stress`, `euler_slenderness` | [Euler](euler-column-buckling.md) |
| Eccentric load, secant formula | `secant_max_stress`, `secant_yield_stress` | [Secant](secant-column-stress.md) |
| Short column, parabolic formula, Johnson, Rankine, Gordon | `johnson_stress`, `johnson_transition`, `rankine_stress` | [Johnson and Rankine](johnson-rankine-column-stress.md) |
| Effective length factor K, alignment chart, nomograph, braced, sway | `k_braced`, `k_sway` | [Effective length](alignment-chart-effective-length.md) |
| Torsional buckling, flexural-torsional buckling, warping | `torsional_load`, `flexural_torsional_symmetric`, `flexural_torsional_load` | [Torsional](torsional-column-buckling.md) |
| Lateral-torsional buckling, LTB, critical moment, unbraced length | `ltb_moment`, `ltb_length` | [LTB](lateral-torsional-beam-buckling.md) |
| Plate buckling, buckling coefficient k, local buckling | `plate_k_compression`, `plate_k_biaxial`, `plate_critical_stress` | [Plate](simply-supported-plate-buckling.md) |
| Moment amplification, P-delta, second-order moment | `amplification_uniform_load`, `amplification_point_load`, `amplification_end_moments` | [Beam-column](beam-column-moment-amplification.md) |

## Pages still to write

None. Every task group of the README has a page.
