# ricemath-stability

Elastic stability of structural members in Rust for `f32` and `f64`: the Euler load and stress of an
ideal column, the secant formula of an eccentrically loaded column and its inverse at the yield stress,
the Johnson parabola and the Rankine-Gordon formula, the effective length factors of the alignment chart
equations (braced and sway frames), torsional and flexural-torsional buckling loads of open sections, the
elastic lateral-torsional buckling moment of a beam, the buckling coefficients of a simply supported
plate, and the exact moment amplification of beam-columns. No allocation, `no_std`, no unsafe code,
results bit-identical on every platform (all transcendental math through `libm`).

## Status: started, nothing published

The repository is seeded: the shared API (`Float`, `Error`), Euler buckling and the secant formula, the
oracle fixtures of every planned item and the gate. The SkyBuild factory writes the other items row by
row (`PLAN.md`). Nothing is on crates.io; the crate has `publish = false`.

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

The release row fills this table (item, what it gives, stated range, measured agreement).

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.
