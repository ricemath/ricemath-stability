# Changelog

## Unreleased

- Python package `python/ricemath_stability/` using ctypes, f64 and f32 fixture replay, thread checks and a checked example in `docs/python.md` (not published; no wheel).
- WebAssembly module `wasm/` and private JavaScript wrapper, f64 and f32, fixture replay and a gate-checked Node example in `docs/wasm.md` (not published).

- C library `capi/` (static and shared library, no_std static library, generated header `capi/include/ricemath_stability.h`, every function in f64 and f32, not published).

## 0.1.0 (not yet published)

Items of release 0.1, all for `f32` and `f64` and exported at the crate root:

- `euler_load`, `euler_stress`, `euler_slenderness`.
- `secant_max_stress`, `secant_yield_stress`.
- `johnson_transition`, `johnson_stress`, `rankine_stress`.
- `k_braced`, `k_sway`.
- `torsional_load`, `flexural_torsional_symmetric`, `flexural_torsional_load`.
- `ltb_moment`, `ltb_length`.
- `plate_k_compression`, `plate_k_biaxial`, `plate_critical_stress`.
- `amplification_uniform_load`, `amplification_point_load`, `amplification_end_moments`.
- Validation report `docs/validation-report.json` (rows and largest route O error of each function, f64
  and f32), compared by `tests/validation_report.rs`.

History of the work (the stubs of the first step are now implemented):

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
