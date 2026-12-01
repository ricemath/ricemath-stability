# Changelog

## Unreleased

- Repository seeded (gate with lint standard v1, rules, licences, plan).
- Shared API: the sealed `Float` trait (f32, f64, libm), `Error`, and a private bisection solver.
- `euler_load`, `euler_stress`, `euler_slenderness`: Euler buckling of an ideal elastic column.
- `secant_max_stress`, `secant_yield_stress`: the secant formula of an eccentrically loaded column and
  its inverse at the yield stress, with unit tests and the replay of every fixture row (f64 and f32).
- Stub modules and specs for the Johnson parabola and the Rankine-Gordon formula, the alignment chart
  effective length factors, torsional and flexural-torsional buckling, lateral-torsional buckling,
  plate buckling coefficients and beam-column moment amplification; fixtures for all of them from an
  mpmath oracle, an independent mpmath route and numpy and scipy values; fixture, spec and lint checks
  in the gate.
