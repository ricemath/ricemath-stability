# PLAN: ricemath-stability

Status 2026-12-01: all rows of release 0.1 are done; the owner publishes
(`docs/release-checklist-0.1.md`). The rows below are drafted for the SkyBuild project of this repository; a row key is written here by
its tail (the service adds the project prefix `STAB-`). Nothing is published. Plan source: the owner's
`ricemathplan` directory (domains/struct-structural-architectural.md row STRUCT-4, risk "low-medium").

## Why this crate is still worth it (risk and overlap check)

1. The shelf table lists no Rust crate for elastic stability; PyNite (MIT) does frame analysis, not these
   closed forms, and the design-code packages mix them with code factors. A pure-mechanics crate is a gap.
2. `no_std`, `f32` and no allocation: the functions run in calculator pages (WebAssembly) and on small
   devices, and they are the base of a later, separate design-code crate (owner decision D13).
3. Every value is checked by two mpmath routes at 60 digits (largest difference 4e-41 of the value) and
   by numpy and scipy, with committed fixtures that any port can replay.
4. Provenance is clean: written from the mathematics, no code of another program and no design standard
   read. The "low-medium" risk of the plan row (users design with it) is met by the D13 rule below, the
   README notice, and elastic values only.

## Scope of release 0.1

Elastic stability of members, pure mechanics, for `f32` and `f64`:

- `euler_load`, `euler_stress`, `euler_slenderness` (seed).
- `secant_max_stress`, `secant_yield_stress` (seed): the secant formula and its inverse.
- `johnson_transition`, `johnson_stress`, `rankine_stress`.
- `k_braced`, `k_sway`: effective length factors from the alignment chart equations.
- `torsional_load`, `flexural_torsional_symmetric`, `flexural_torsional_load`.
- `ltb_moment`, `ltb_length`: elastic lateral-torsional buckling under uniform moment.
- `plate_k_compression`, `plate_k_biaxial`, `plate_critical_stress`: simply supported plates.
- `amplification_uniform_load`, `amplification_point_load`, `amplification_end_moments`.

Owner rules: licence `MIT OR Apache-2.0`, copyright holder Kevin J. Rice; all transcendental math through
`libm`; `no_std` with the default feature `std`; no allocation; no unsafe code; `publish = false` until the
owner publishes; dependency `libm` only, no dev-dependency, no other ricemath crate. The crate is
unit-neutral (one consistent unit system; radians). Section properties (`I`, `J`, `Cw`, `r0`, shear
centre) are caller inputs: `ricemath-sections` (STRUCT-1) computes them, but it is not a dependency.

Adjustments to the plan row STRUCT-4 (2026-12-01). The owner can change each one:

1. Owner gate D13: no factor, curve, table, clause or recommended value of a design code. The alignment
   chart equations are used as the exact solution of their stated elastic model (checked by an
   independent derivation from the stability functions); the crate gives no recommended `G` for a pinned
   or fixed end. `G = 0` and an infinite `G` are not inputs (the caller gives `1e-6` or `1e6`).
2. Johnson and Rankine-Gordon are kept as formulas of mechanics texts (with the yield stress as an input);
   no column curve of a code (AISC, Eurocode buckling curves) is in the crate.
3. Lateral-torsional buckling: doubly symmetric sections under uniform moment, with the effective length
   factors `k` and `kw`. Moment gradient factors (C1, Cb), load height and monosymmetric sections are
   later (their common values come from code tables or numerical studies).
4. Plate buckling: all edges simply supported (exact forms). Other edge conditions, shear buckling and
   the post-buckling (effective width) are later: their coefficients need numerical solutions or code
   formulas.
5. Beam-columns: the exact elastic amplification of a pinned member (uniform load, point load, end
   moments). The approximate `1 / (1 - P / Pe)` and `Cm` factors are design-code forms: not included.
6. The books of Timoshenko and Gere and of Timoshenko and Woinowsky-Krieger were not read (`read: none`).

## Design points

| Point | Rule |
|---|---|
| D1 | `Float` (`src/float.rs`): a sealed trait for `f32` and `f64` with the constants and the `libm` functions the crate needs (sqrt, sin, cos, tan, floor, hypot); `from_f64` rounds to the type. |
| D2 | Unit-neutral inputs; radians; no unit types. |
| D3 | `Error` (`src/error.rs`, `#[non_exhaustive]`): `InvalidInput { name, reason }`, `NotFinite` (the result overflows the type), `NotConverged { steps }`. Inputs are checked first, in the order of the arguments; helpers `crate::error::{invalid, check_finite, check_positive, check_nonnegative, finite}`. |
| D4 | Input rules: moduli, lengths, loads, section constants finite and > 0; `cw`, `ecc` (forward), slenderness of Johnson/Rankine, `p` finite and >= 0; shear centre offsets finite; ratios with their stated range (`h` in (0, 1], `nu` in (-1, 0.5], `phi` <= 2, `beta` in [-1, 1], `p` < 1). |
| D5 | Root searches use `crate::solve::bisect` (seed): bisection to the last bit, sure on every bracket, the same bits on every platform. Each equation is written without poles before the search (stub docs). |
| D6 | Euler (seed): `q = pi / l`, `q * q * e * i`; slenderness `pi * (sqrt(e) / sqrt(stress))` so that no intermediate overflows. |
| D7 | Secant (seed): the inverse searches `g(s) = (s - sy) cos(u) + s ecc` (the relation times `cos u > 0`) on `[0, min(sy, sigma_euler)]`. |
| D8 | Results with two values (`[k, m]` of the plate) are arrays; `m` is a float. |
| D9 | No allocation and no slice indexing in `src/` (lint `indexing_slicing`). |
| D10 | Accuracy. Each fixture row holds its bound `|y - o| <= k * eps * |o|` (eps of the type). `k` is the smallest power of two at least 4 times the largest error of a float mirror of the stated method (`tools/oracle/mirror.py`, numpy, same type), at least 16. A throwaway Rust version of every stub method (not committed) passed every row of both files in the seed session (largest error 2.2 units of `eps * |o|`, 436 near `p = 0.999` of the beam-column and 4990 near `0.9999` of the Euler stress of the secant formula, where the problem itself is ill-conditioned). |
| D11 | Hard cases in the fixtures: `f32` overflow of a result (`NotFinite` rows) and of an intermediate (the methods avoid it); slenderness at and near the Johnson transition; the secant formula at 0.9999 of the Euler stress and its inverse at `lambda` = 89 (Euler stress near the yield stress) and `ecc` = 1e-6; `G` = 1e-6 and 1e6; a double root (`h = 1`, `Py = Pz`); a decoupled section (`x0 = y0 = 0`); `cw = 0`; plate ratios at a crossing `sqrt(m (m + 1))` (value rows only, no `m` row) and from 0.1 to 1e6; `p` from 1e-12 to 0.999. |
| D12 | One public module per row, declared in the seed. A stub holds only its doc (row, signatures, method). Only the seed items are re-exported at the crate root now; the report row adds the other re-exports, so no function row edits `src/lib.rs`. |

## Sources and validation routes

No source text was read in the seed session, and nothing was downloaded. Each spec cites its book or
paper with `read: none` and no locator (`PROVENANCE.md`).

| Route | What | Where |
|---|---|---|
| O | mpmath at 60 digits of the stated formula, or the root of the stated equation by mpmath bisection, with the inputs rounded to the type | `tools/oracle/formulas.py`, the `o` column |
| S | An independent mpmath calculation: Rayleigh quotients by `mpmath.quad` (Euler, Rankine); the beam-column equation by `mpmath.expm` with a shooting condition (secant, the three amplifications); the touch conditions of the Johnson parabola by `mpmath.findroot`; a column with end springs `2 / G` and `6 / G` and the stability functions `s`, `s c` (alignment chart); the twist equation (torsional, lateral-torsional); `mpmath.polyroots` and the 3 by 3 coupled determinant (flexural-torsional); the crossing rule and a search over `m` and `n` = 1 to 4 (plates, which also proves `n = 1` for `phi <= 2`). The generator stops when O and S differ by more than 1e-30 of the value (largest 3.5e-41 over 534 values) | the generator only |
| X | numpy float64 of the closed forms (without the stable rearrangements), `scipy.optimize.brentq` of the printed equations, numpy polynomial roots: a coarse check | the `x` column |
| P | Properties in the test files: inverse round trips, limits, symmetry, monotony, the input error rows | the test files |

Fixture rows: 656 (f64) and 655 (f32); function counts are in the row drafts and the test files.

## Fixture rule for the rows

The rows of 0.1 may NOT change a fixture, the generator or `tests/common/`. The tolerances of the stub
items are set from a float mirror of the method stated in the stub doc, not from the code of the row. If a
row cannot meet a tolerance with a correct method, the author does not change the fixture and writes in the
commit message: the function, the fixture rows (case, index), the largest measured error in units of the
fixture bound, and the method used. The owner then decides on a new generator run.

## Rows

| Row (key tail) | Content | Depends on |
|---|---|---|
| seed | Shared API, bisection, Euler, secant, oracle, fixtures, stubs, specs, gate | - |
| JOHNSON-RANKINE | `johnson`: 3 items | - |
| ALIGNMENT-CHART-K | `alignment`: `k_braced`, `k_sway` | - |
| TORSIONAL-BUCKLING | `torsional`: 3 items | - |
| LATERAL-TORSIONAL | `ltb`: `ltb_moment`, `ltb_length` | - |
| PLATE-BUCKLING | `plate`: 3 items | - |
| BEAM-COLUMN-AMPLIFICATION | `beamcolumn`: 3 items | - |
| ROOT-RE-EXPORTS-AND-VALIDATION-REPORT | Root re-exports, `tests/validation_report.rs`, `docs/validation-report.json` | all rows above |
| RELEASE-0-1-DRY-RUN | README table, CHANGELOG, PLAN status, version 0.1.0, `docs/release-checklist-0.1.md` (the owner publishes) | report row |
| C-LIBRARY-1 to -7 | C library `capi/`: C functions for all 21 functions in f64 and f32, error details, generated header, C test, fixture replay through C, thread test, docs/c-api.md | RELEASE-0-1-DRY-RUN |
| WASM-1 to -4 | WebAssembly module `wasm/`, private JavaScript wrapper, types check, fixture replay and documented Node example | C-LIBRARY-1 to -7 |
| PYTHON-1 to -4 | Python ctypes package, f64 and f32 fixture replay, thread test and checked example in docs/python.md (not published; no wheel) | C-LIBRARY-1 to -7 |

Each function row edits only its own module file and spec file and creates its own test file, so the six
rows without a dependency run in parallel without conflicts.

## Later (not 0.1)

Implemented after the 0.1 list above, and so not "Later" any more: monosymmetric beams under uniform
moment (`ltb_moment_monosymmetric`), plates with a clamped or a free edge (`plate_k_compression_clamped`,
`plate_k_compression_free_edge`), stepped columns (`stepped_column_factor`), columns on elastic
foundations (`euler_load_foundation`), unequal end eccentricities (`secant_*_unequal`), inelastic
(tangent modulus) buckling (`tangent_modulus`,
`tangent_modulus_stress`), fixed-end beam-columns and deflection amplification, and the inverse
alignment functions (`g_for_k_braced`, `g_for_k_sway`, `stability_functions`). Binding folders
(`python`, `wasm`, `capi`, `go`, `matlab`, `perl`, `excel-xll`) are present in the repository.

Still later: moment gradient factors and load height for lateral-torsional buckling, unsymmetric
beams, plates in shear, stiffened plates, columns with variable axial load, frame buckling by the
stiffness method (with `ricemath-frame`, STRUCT-3), design-code checks (separate crates after owner
decision D13 and the legal check R4-7), units, the platform matrix.

Arithmetic policy: each public function states in its rustdoc whether it evaluates in the caller type
`T` or with `f64` evaluation for a named step, and that the result is the last rounded value in `T`.
`tests/sverif.rs` checks that statement and an `f32` rustdoc example for every public function.

## Not measured or not done in the seed

- The stub methods were checked by a throwaway Rust version in the seed session (not committed): each
  row still writes and tests its own code.
- The float mirror uses the C library of the host for `sin`, `cos`, `tan`, the crate uses `libm`; the
  factor 4 covers the difference.
- No comparison with worked examples of the books (not read, not on this machine).
- The MSRV (1.85) is declared and kept by clippy's `incompatible_msrv` lint; no 1.85 toolchain build.
- No CI workflow file: adding one is an owner step.
- Speed is not measured.
