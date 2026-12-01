# ricemath-stability

Elastic stability of structural members in Rust for `f32` and `f64`: the Euler load and stress of an
ideal column, the secant formula of an eccentrically loaded column and its inverse at the yield stress,
the Johnson parabola and the Rankine-Gordon formula, the effective length factors of the alignment chart
equations (braced and sway frames), torsional and flexural-torsional buckling loads of open sections, the
elastic lateral-torsional buckling moment of a beam, the buckling coefficients of a simply supported
plate, and the exact moment amplification of beam-columns. No allocation, `no_std`, no unsafe code,
results bit-identical on every platform (all transcendental math through `libm`).

## Status: release 0.1 is ready for the owner

Every item of release 0.1 (`PLAN.md`) is written and checked. Nothing is on crates.io yet; the crate has
`publish = false`. The owner does the first publish (`docs/release-checklist-0.1.md`).

Every function is checked against an mpmath oracle at 60 digits with a second, independent mpmath route
(for example a Rayleigh quotient by quadrature, the beam-column equation solved by a matrix exponential,
the stability functions of a column with end springs), with bounds of a few units of rounding measured
with a float mirror of the stated method, and against numpy and scipy values as a coarse check.

```rust
use ricemath_stability::{euler_load, secant_yield_stress};

// E = 200 GPa, I = 8e-6 m^4, pinned ends, L = 4 m: P = 987 kN.
let p = euler_load(200e9_f64, 8e-6, 4.0).unwrap();
assert!((p - 986_960.440_108_935_8).abs() < 1e-6);
// Average stress at first yield for lambda = 100 and e c / r^2 = 0.25 (MPa).
let s = secant_yield_stress(250.0_f64, 200_000.0, 100.0, 0.25).unwrap();
assert!(s > 100.0 && s < 197.4);
```

The crate is unit-neutral: the caller gives every value in one consistent unit system (for example
newtons and millimetres); angles are in radians.

This crate is a calculation library of pure mechanics, not a design tool. It holds no factor, curve,
table or clause of a design code (AISC, ACI, Eurocode, ASCE 7, ISO), and its results are elastic values,
not design strengths. Check every result that a design depends on.

## Functions

Every item is exported at the crate root. "What it gives" is the `summary` of the spec of the module
(`spec/`), so the items of one module share it. "Range" is the short form of the spec's `range_note`.
The last two columns are the largest route O (mpmath) error over the fixture rows, from
`docs/validation-report.json`, in units of `eps * scale` of the row (`eps` of the type, `scale` set by
the fixture row). Each row has its own bound; a large number marks an ill-conditioned point, for example
near the Euler load (`PLAN.md`, D10).

| Item | What it gives | Range | f64 | f32 |
|---|---|---|---|---|
| `euler_load` | the Euler critical load and stress of an ideal elastic column, and the slenderness of a given Euler stress | all inputs finite and > 0; f32 overflow gives `NotFinite` | 1.632 | 1.699 |
| `euler_stress` | the Euler critical load and stress of an ideal elastic column, and the slenderness of a given Euler stress | all inputs finite and > 0; f32 overflow gives `NotFinite` | 0.8703 | 0.9075 |
| `euler_slenderness` | the Euler critical load and stress of an ideal elastic column, and the slenderness of a given Euler stress | all inputs finite and > 0; f32 overflow gives `NotFinite` | 0.8583 | 0.6306 |
| `secant_max_stress` | the secant formula of an eccentrically loaded pinned column and its inverse at the yield stress | sigma 0 to 0.9999 of the Euler stress; ecc 0 to 2; lambda 10 to 400 | 4709 | 4991 |
| `secant_yield_stress` | the secant formula of an eccentrically loaded pinned column and its inverse at the yield stress | ecc 1e-6 to 2; lambda 10 to 400 | 0.9907 | 0.8097 |
| `johnson_transition` | the Johnson parabola with its transition slenderness, and the Rankine-Gordon formula | yield stress, e finite and > 0 | 0.8435 | 0.2435 |
| `johnson_stress` | the Johnson parabola with its transition slenderness, and the Rankine-Gordon formula | yield stress, e > 0; slenderness >= 0; all finite | 1.438 | 1.033 |
| `rankine_stress` | the Johnson parabola with its transition slenderness, and the Rankine-Gordon formula | yield stress, e > 0; slenderness >= 0; all finite | 0.8833 | 0.9279 |
| `k_braced` | effective length factors of a frame column from the braced and sway alignment chart equations | ga, gb finite and > 0 (1e-6 to 1e6 tested); K in (0.5, 1) | 0.8126 | 0.6285 |
| `k_sway` | effective length factors of a frame column from the braced and sway alignment chart equations | ga, gb finite and > 0 (1e-6 to 1e6 tested); K > 1 | 1.000 | 0.8204 |
| `torsional_load` | the torsional buckling load and the flexural-torsional buckling loads of open sections | e, g, j, l_z, r0 > 0; cw >= 0; all finite (from the item doc; `range_note` speaks of loads) | 0.7396 | 1.240 |
| `flexural_torsional_symmetric` | the torsional buckling load and the flexural-torsional buckling loads of open sections | loads finite and > 0; h in (0, 1] | 1.000 | 0.5150 |
| `flexural_torsional_load` | the torsional buckling load and the flexural-torsional buckling loads of open sections | loads finite and > 0; r0^2 > x0^2 + y0^2 | 0.5854 | 0.3809 |
| `ltb_moment` | the elastic lateral-torsional buckling moment of a doubly symmetric beam under uniform moment, and its inverse in the span | e, g, iy, j, l, k, kw > 0; cw >= 0; all finite | 1.616 | 1.624 |
| `ltb_length` | the elastic lateral-torsional buckling moment of a doubly symmetric beam under uniform moment, and its inverse in the span | e, g, iy, j, m, k, kw > 0; cw >= 0; all finite | 1.638 | 1.248 |
| `plate_k_compression` | buckling coefficients of a simply supported rectangular plate in compression and biaxial stress, and the critical stress | alpha finite and > 0 (0.1 to 1e6 tested) | 1.000 | 1.638 |
| `plate_k_biaxial` | buckling coefficients of a simply supported rectangular plate in compression and biaxial stress, and the critical stress | alpha > 0 (0.1 to 1e6 tested); phi <= 2; finite | 1.000 | 0.9527 |
| `plate_critical_stress` | buckling coefficients of a simply supported rectangular plate in compression and biaxial stress, and the critical stress | k, e, t, b finite and > 0; nu in (-1, 0.5] | 1.049 | 2.171 |
| `amplification_uniform_load` | the exact moment amplification of an elastic pinned beam-column under a uniform load, a mid-span point load and end moments | p finite in [0, 1) (0 to 0.999 tested) | 433.6 | 415.9 |
| `amplification_point_load` | the exact moment amplification of an elastic pinned beam-column under a uniform load, a mid-span point load and end moments | p finite in [0, 1) (0 to 0.999 tested) | 434.5 | 416.1 |
| `amplification_end_moments` | the exact moment amplification of an elastic pinned beam-column under a uniform load, a mid-span point load and end moments | p in [0, 1) (0 to 0.999 tested); beta in [-1, 1] | 435.2 | 416.3 |
| `Float` | the sealed trait of the two number types (no spec) | `f32`, `f64` | - | - |
| `Error` | the error of every function: invalid input, result not finite, not converged (no spec) | - | - | - |
| `VERSION` | the crate version (no spec) | - | - | - |

The effective length factor of a braced column in the Euler load (one unit system, here N and m):

```rust
use ricemath_stability::{euler_load, k_braced};

// Stiffness ratios G = 1 at both ends of a column of a braced frame.
let k = k_braced(1.0_f64, 1.0).unwrap();
assert!(k > 0.5 && k < 1.0);
// E = 200 GPa, I = 8e-6 m^4, L = 4 m: the effective length is k * L.
let p = euler_load(200e9_f64, 8e-6, k * 4.0).unwrap();
let pinned = euler_load(200e9_f64, 8e-6, 4.0).unwrap();
assert!(p > pinned);
```

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.
