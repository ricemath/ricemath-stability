# Expansion plan after release 0.1 (package `ricemath-stability`)

Scope: useful functions to add after the crates of the catalog reach their done bar (shelf row STRUCT-4).
This document writes no code. Inputs: PLAN.md (the section "Later (not 0.1)"), spec/ (18 files), the
`pub use` lines of src/lib.rs, PROVENANCE.md. No network was used: `SKIPPED: download of upstream
sources; the repository holds the names, specs and PROVENANCE rows, and no upstream module of a
pinned version exists for this crate (it is written from the mathematics).` No reference value is typed
here; every value comes from a generator in tools/oracle in the work row.

## State of the "Later" list

Some items of the PLAN.md list are already built as extra modules (spec/ status `implemented`):
monosymmetric LTB (`ltb_mono`), clamped and free plate edges (`plate_clamped`, `plate_free`), column on
an elastic foundation (`foundation`), tangent modulus (`tangent_modulus`), stepped column, unequal-end
secant, fixed-end beam-columns, inverse alignment charts. They are not candidates. What remains of the
list: moment gradient and load height, shear buckling, stiffened plates, tapered or axially varying
columns, frame buckling, design-code checks, units.

## Candidates

Routes: O = mpmath 60 digits of the stated formula; S = independent mpmath calculation; X = numpy or
scipy; P = properties in the tests. Size in rows of size m for the Rust function with spec, oracle and
fixtures; each done-bar binding (C, wasm, Go, ctypes, pyo3) adds work, about 1 row per binding family.
Licence "paper" means the method is cited and the code is written new; no text is copied.

| # | Kind | Name and sketch | Why a user wants it (source) | Source and licence | Route | Size | Needs |
|---|---|---|---|---|---|---|---|
| 1 | Convenience | `euler_load_k(e, i, l, k)`, `euler_stress_k(e, slenderness, k)` | users hold `k` from `k_braced` / `k_sway`, not an effective length (frequent use) | Timoshenko and Gere; textbook, as published | O, X, P | 1 | nothing |
| 2 | Convenience | `euler_inertia_required(p, e, l)`, `euler_length_max(p, e, i)` | sizing: load known, section or length wanted (inverse form) | Timoshenko and Gere; textbook | O, X, P | 1 | nothing |
| 3 | Convenience | `euler_load_shear(e, i, l, s)` | built-up and laced columns: shear lowers the load (textbook topic) | Timoshenko and Gere; textbook | O, S, X, P | 1 | nothing; the caller gives `s` |
| 4 | Convenience | `reduced_modulus_rectangle(e, et)`, `reduced_modulus_load_rectangle(...)` | companion of `tangent_modulus`; the upper bound of inelastic buckling | Timoshenko and Gere; textbook | O, S, P | 1 | nothing |
| 5 | Convenience | `plate_width_thickness(e, nu, k, stress)`, `plate_critical_stress_ratio(...)` | users work in b/t, not in k (frequent use); no code limit inside | Timoshenko and Woinowsky-Krieger; textbook | O, X, P | 1 | nothing |
| 6 | Convenience | `*_slice` batch forms: `euler_load_slice(e, i, l, out: &mut [T])` for the closed-form items | calculator pages and wasm fill tables without a call per value | none (API design) | P | 1 per 5 items | lint rule for no slice indexing (use iterators); a decision on the C and wasm shape |
| 7 | Convenience | `ltb_moment_kb(e, g, iy, j, cw, l, kb)` with the moment in `ltb_moment` units and a unit-free ratio `m / mcr` helper `ltb_slenderness` | users compare the load with the critical value; one number out | Timoshenko and Gere; textbook | O, P | 1 | owner check: ratio only, no curve |
| 8 | Sibling | `ltb_moment_gradient(e, g, iy, j, cw, l, psi)`: end moments, ratio `psi` in [-1, 1] | PLAN.md: "moment gradient factors ... later"; the reason was that common values come from code tables or numerical studies. Still holds for table values; does not hold for the exact elastic value, which a solved twist equation gives, with no table | paper (Timoshenko and Gere; Trahair) | S (mpmath ODE by series), P | 3 | research: shooting solver in the oracle; no code factor `C1` |
| 9 | Sibling | `plate_k_shear(alpha)`: simply supported plate in pure shear | PLAN.md: "shear is later; coefficients need numerical solutions". Holds: no closed form, only a series or an eigen solution | Timoshenko and Woinowsky-Krieger; paper | S (mpmath eigen solve of a Galerkin matrix), P | 2 | research: Galerkin oracle; convergence proof of the series |
| 10 | Sibling | `plate_k_orthotropic(alpha, theta, delta)`: plate with stiffeners smeared as an orthotropic plate | PLAN.md: "stiffened plates later". Holds; the smeared form is exact for the stated model | Timoshenko and Woinowsky-Krieger; paper | O, S | 2 | research: choice of the model; owner check of data terms |
| 11 | Sibling | `column_self_weight_height(e, i, q)`: critical height of a column under its own weight | PLAN.md: "axial load varying along the column". Holds; the root of a Bessel relation of order 1/3 | Timoshenko and Gere; textbook | O, S | 2 | `libm` has integer-order Bessel only: write the function by series or by a root of the equation by `bisect`; research |
| 12 | Sibling | `tapered_column_load(e, i0, l, ratio, shape)`: linear taper | PLAN.md: "variable section ... later". Holds; `stepped_column` covers steps only | Timoshenko and Gere; paper | S (mpmath ODE), P | 3 | research: Bessel-type solutions, or a numeric method with a proved bound |
| 13 | Adjacent | `ring_pressure_critical`, `tube_pressure_critical`: thin ring and long tube under external pressure. Owner: this crate (stability of members) | pipes, tunnels and tanks (textbook topic) | Timoshenko and Gere; textbook | O, S, P | 1 | nothing |
| 14 | Adjacent | `shell_axial_critical(e, nu, t, r)`: classical axial stress of a cylinder. Owner: this crate | tanks and silos (textbook topic); the classical value is an upper bound | Timoshenko and Gere; textbook | O, P | 1 | owner check: reduction (knockdown) factors are code data and stay out |
| 15 | Adjacent | `brace_stiffness_required(p, l, n)`: ideal stiffness of a lateral brace of a column | bracing design (frequent use) | Timoshenko and Gere; paper | O, S (mpmath eigen solve), P | 2 | research: the closed form for one brace and for equal braces |
| 16 | Adjacent | `arch_pressure_critical(e, i, r, alpha)`: two-hinged circular arch under radial pressure. Owner: this crate | arches and curved beams (textbook topic) | Timoshenko and Gere; textbook | S (root of a trigonometric relation), P | 2 | research: root bracket per mode |
| 17 | Adjacent | Frame and multi-member buckling by the stiffness method. Owner: `ricemath-frame` (STRUCT-3) | frames beyond the alignment chart | PyNite is MIT: shelf row, not read | S | 5 or more | another crate; a matrix eigen solver without allocation |
| 18 | Adjacent | Section constants `J`, `Cw`, `r0`, shear centre. Owner: `ricemath-sections` (STRUCT-1) | inputs of 8 existing functions | catalog row | O | not this crate | another crate |

## Notes on licence and data

- All candidates 1 to 16 are formulas of mechanics: no code, table or factor of a design code (owner
  decision D13), and no data file with its own terms. Items 8 and 9 use no published table; if a later
  row wants a table of a paper for a check, the owner checks its terms first.
- No GPL or LGPL code, Numerical Recipes or Boost is read for any item. Oracle packages are those of
  PROVENANCE.md (mpmath 1.4.1, numpy 2.5.5, scipy 1.18.1, BSD-3-Clause).
- Candidates 17 and 18 belong to other catalog crates; they are listed so no row adds them here.

## Ranked list (best ratio of use to size first)

Draft specs are in docs/sverif/proposed/. One line each: what must be decided before work starts.

1. `euler_load_k` (euler_load_k.yaml): decide the argument order (`k` last) and whether `euler_stress_k` takes slenderness or radius of gyration.
2. `euler_inverse` (euler_inverse.yaml): decide the names (`_required` and `_max`) and that no safety factor is applied.
3. `plate_slenderness` (plate_slenderness.yaml): decide that no b/t limit of a code is returned, only the mechanics value for a given stress.
4. `euler_shear` (euler_shear.yaml): decide that the caller gives the shear stiffness `S` and the crate gives no shear factor per section.
5. `reduced_modulus` (reduced_modulus.yaml): decide the module (`tangent_modulus` or a new one) and whether only the rectangle is in scope.
6. Candidate 13 (`ring_pressure_critical`, no draft; the draft was cut for the file budget): decide the owner crate (this one or a shell crate) and the thin-wall limit (stated, not checked).
7. Candidate 14 (`shell_axial_critical`, no draft): decide that knockdown factors are out.
8. Candidate 6 (batch forms, no draft): decide the C, wasm and Go shape before any Rust code.
9. Candidate 7 (no draft): decide that only a ratio, no curve, is returned.
10. Candidates 8, 9, 10, 11, 12, 15, 16 (no draft): each needs a research row first (oracle method and a proved bound); decide the order after the first five are done.
