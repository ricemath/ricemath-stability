# ricemath-stability

This Rust crate calculates elastic stability values for structural members.
It gives column buckling loads and stresses, beam buckling moments and plate buckling stress.
It is for engineers and scientists.
It uses the Euler, secant, Johnson and Rankine-Gordon formulas in one consistent unit system.
The results are mechanics values, not design strengths, and contain no design-code factors.

- `no_std`: the crate works without the standard library.
- No allocation: the library allocates nothing.
- No unsafe code in the Rust crate.
- `f32` and `f64`: every indexed function accepts both types.
- All transcendental operations go through `libm`.

## Install

Run this command in your project:

```sh
cargo add ricemath-stability
```

Or add this line to the `[dependencies]` section of your `Cargo.toml`:

```toml
ricemath-stability = "0.1"
```

For `no_std`, use `ricemath-stability = { version = "0.1", default-features = false }`.

The Python package is `pyrmathstability` on PyPI (platform wheels, see [docs/python.md](docs/python.md)).
It is prepared for release but has not been published yet.

The JavaScript package for npm is `@ricemath/stability` (Node 22 or later, see [docs/wasm.md](docs/wasm.md)).
The command works after the first npm release:

```sh
npm install @ricemath/stability
```

## Example

This example calculates the critical load of a pinned column.
Then it uses a braced alignment-chart factor to calculate the load for an effective length.
The example returns `Result<(), ricemath_stability::Error>`:

```rust
use ricemath_stability::{Error, euler_load, k_braced};
// Use N and mm throughout: modulus in N/mm², second moment in mm⁴.
let e = 200_000.0_f64;
let i = 1.0e6;
let length = 3000.0;
let pinned = euler_load(e, i, length)?;
let k = k_braced(1.0_f64, 1.0)?;
let braced = euler_load(e, i, k * length)?;
assert!(pinned > 0.0 && braced > pinned); // Both loads are in N.
Ok::<(), Error>(())
```

Use one consistent unit system. In the tables below, F is force and L is length.
With N and mm, stress is N/mm² (MPa), load is N and moment is N·mm.
Angles are in radians. Section properties and effective lengths are inputs that you supply.

## What you can calculate

Each link below is a how-to page. The [guide index](docs/guide/index.md) maps questions to pages.

- [Compute Euler column buckling load, stress and slenderness](docs/guide/euler-column-buckling.md).
- [Compute eccentric column stress with the secant formula](docs/guide/secant-column-stress.md).
- [Compute Johnson and Rankine-Gordon column stress](docs/guide/johnson-rankine-column-stress.md).
- [Compute braced and sway effective length factors](docs/guide/alignment-chart-effective-length.md).
- [Compute torsional and flexural-torsional buckling loads](docs/guide/torsional-column-buckling.md).
- [Compute lateral-torsional beam buckling moment and span](docs/guide/lateral-torsional-beam-buckling.md).
- [Compute simply supported plate buckling stress](docs/guide/simply-supported-plate-buckling.md).
- [Compute pinned beam-column moment amplification](docs/guide/beam-column-moment-amplification.md).

## Find a function

The [crate root](src/lib.rs) re-exports every function below.
All functions return `Result<value, Error>`. The mark “1” shows a dimensionless quantity.
`e` is Young's modulus, `g` is shear modulus, and `slenderness = L_eff / r`.

| Function | Returns (units) | Main inputs (units) | Note |
|---|---|---|---|
| `euler_load` | Critical load (F) | `e` (F/L²), `i` (L⁴), `l_eff` (L) | Ideal elastic column; supply effective length. |
| `euler_stress` | Critical stress (F/L²) | `e` (F/L²), `slenderness` (1) | Euler column stress. |
| `euler_slenderness` | Slenderness (1) | `e`, `stress` (F/L²) | Inverts the Euler stress. |
| `secant_max_stress` | Largest compressive stress (F/L²) | `sigma`, `e` (F/L²), `slenderness`, `ecc` (1) | Pinned eccentric column; `ecc = e_load c / r²`. |
| `secant_yield_stress` | Average stress at first yield (F/L²) | `yield_stress`, `e` (F/L²), `slenderness`, `ecc` (1) | Inverse secant formula; requires positive eccentricity. |
| `johnson_transition` | Transition slenderness (1) | `yield_stress`, `e` (F/L²) | Johnson parabola meets the Euler curve. |
| `johnson_stress` | Compressive stress (F/L²) | `yield_stress`, `e` (F/L²), `slenderness` (1) | J. B. Johnson parabola, then Euler above transition. |
| `rankine_stress` | Compressive stress (F/L²) | `yield_stress`, `e` (F/L²), `slenderness` (1) | Rankine-Gordon reciprocal stress formula. |
| `k_braced` | Effective length factor K (1) | `ga`, `gb` (1) | Julian–Lawrence braced alignment-chart equation. |
| `k_sway` | Effective length factor K (1) | `ga`, `gb` (1) | Julian–Lawrence sway alignment-chart equation. |
| `torsional_load` | Torsional buckling load (F) | `e`, `g` (F/L²), `j` (L⁴), `cw` (L⁶), `l_z`, `r0` (L) | St. Venant torsion plus warping stiffness. |
| `flexural_torsional_symmetric` | Smaller coupled buckling load (F) | `py`, `pz` (F), `h` (1) | One symmetry axis; `h = 1 - y0²/r0²`. |
| `flexural_torsional_load` | Smallest coupled buckling load (F) | `px`, `py`, `pz` (F), `x0`, `y0`, `r0` (L) | Cubic root; offsets measured from centroid to shear centre. |
| `ltb_moment` | Critical moment (F·L) | `e`, `g` (F/L²), `iy`, `j` (L⁴), `cw` (L⁶), `l` (L), `k`, `kw` (1) | Doubly symmetric beam under uniform moment. |
| `ltb_length` | Span between lateral supports (L) | `e`, `g` (F/L²), `iy`, `j` (L⁴), `cw` (L⁶), `m` (F·L) | Inverts `ltb_moment` for `k = kw = 1`. |
| `plate_k_compression` | `[k, m]` (both 1) | `alpha = a/b` (1) | Simply supported plate; coefficient and longitudinal half-wave count. |
| `plate_k_biaxial` | `[k, m]` (both 1) | `alpha = a/b`, `phi = sigma_y/sigma_x` (1) | Biaxial plate stress; one transverse half wave. |
| `plate_critical_stress` | Critical stress (F/L²) | `k` (1), `e` (F/L²), `nu` (1), `t`, `b` (L) | Plate thickness `t`, width `b`, Poisson ratio `nu`. |
| `amplification_uniform_load` | Moment amplification (1) | `p = P/P_e` (1) | Pinned beam-column under uniform transverse load. |
| `amplification_point_load` | Moment amplification (1) | `p = P/P_e` (1) | Pinned beam-column with a mid-span point load. |
| `amplification_end_moments` | Moment amplification (1) | `p = P/P_e`, `beta = M_A/M_B` (1) | End moments; `abs(M_B)` is the larger magnitude. |

For the alignment equations, `G = sum(E I / L)` of the columns divided by that of the beams at each end.
For torsional functions, `r0` is the polar radius of gyration about the shear centre.
Use the load definitions in [the module documentation](src/torsional.rs).
`Float` is the sealed numeric trait, `Error` is the error enum, and `VERSION` is the package version.

## Handle errors and choose a float type

Inputs must be finite. Moduli, effective lengths and positive section properties must be greater than zero.
The exceptions and ratio domains follow. The [module rustdoc](src/lib.rs) gives argument details.

- `cw` and forward secant `ecc` can be zero. Inverse secant `ecc` must be positive.
- Johnson and Rankine slenderness can be zero. Euler and secant slenderness must be positive.
- Forward secant `sigma` must be nonnegative and below the Euler stress, also when `ecc = 0`.
- Alignment `ga` and `gb` must be positive and finite. Fixed and pinned ends are limits.
- Coupling requires `0 < h <= 1`, or `r0² > x0² + y0²`. Shear centre offsets can have either sign.
- Plate `alpha` and `k` must be positive, `phi <= 2`, and `-1 < nu <= 0.5`.
- The beam-column load ratio requires `0 <= p < 1`. The end-moment ratio requires `-1 <= beta <= 1`.

`Error::InvalidInput { name, reason }` identifies a nonfinite or out-of-domain input.
The checks run in argument order.
`Error::NotFinite` means that the result is not finite in the selected type.
`Error::NotConverged { steps }` reports a failed root search in the inverse secant, alignment or coupled cubic calculation.
The enum is non-exhaustive, so your match needs a fallback arm.

Every indexed function accepts `f32` or `f64` through `Float`. All arguments of a call use the same type.
Select the type with a suffix, for example `200_000.0_f64` or `200_000.0_f32`.

## Check accuracy and validation

The [validation report](docs/validation-report.json) records 656 `f64` rows and 655 `f32` rows.
These include 72 and 76 error rows respectively.
Route O compares against mpmath at 60 digits.
Route S checks the mathematics independently with mpmath, as [the plan](PLAN.md) describes.
Route X supplies numpy/scipy comparisons for 580 `f64` rows and 576 `f32` rows.
Route P tests properties such as inverses, limits and symmetry.
Each fixture sets its own bound `abs(result - oracle) <= k * eps * scale`.
The `worst` value of the report is in units of `eps * scale`, not relative error or decimal digits.
Near critical loads, conditioning can magnify error.
The report is evidence for the tested cases, not a uniform accuracy guarantee.

## Other languages

### Python

The repository of this crate also contains a binding over the C library for Python (`pyrmathstability`, with ctypes).
Status: complete, not yet published. See [docs/python.md](docs/python.md).

### C

The repository of this crate also contains a C library over this crate for C (`capi/`), in `f64` and `f32`, also without `std`.
It uses `unsafe` only at the C boundary. Status: complete, not yet published. See [docs/c-api.md](docs/c-api.md).

### WebAssembly and JavaScript

The repository of this crate also contains a WebAssembly module with a JavaScript wrapper for Node and browsers (`wasm/`).
The npm package is `@ricemath/stability`. Install it with `npm install @ricemath/stability`.
Status: complete, not yet published. The install command works after the first npm release.
See [docs/wasm.md](docs/wasm.md).

### Go

The repository of this crate also contains a complete port for Go (`go/`, package `stability`, standard library only).
Status: complete, not yet published. Install: `go get ricemath.com/stability@latest`. Documentation: https://pkg.go.dev/ricemath.com/stability. See [docs/go.md](docs/go.md).

### Perl

The repository of this crate also contains a binding over the C library for Perl (`Math::RiceMath::Stability`, with FFI::Platypus).
Status: complete, not yet published. See [docs/perl.md](docs/perl.md).

### Excel (XLL add-in)

The repository of this crate also contains a binding over the C library for 64-bit Excel for Windows.
Status: complete, not yet published. See [docs/excel-xll.md](docs/excel-xll.md).

### MATLAB and Octave

The repository of this crate also contains a binding over the C library for MATLAB and Octave.
Status: partial. See [docs/matlab.md](docs/matlab.md).

## Citations and licence

The [specs](spec/) record these mechanics citations with `read: none` and `locator: missing`:

- S. P. Timoshenko and J. M. Gere, *Theory of Elastic Stability*.
- S. P. Timoshenko and S. Woinowsky-Krieger, *Theory of Plates and Shells*.
- W. C. Young and R. G. Budynas, *Roark's Formulas for Stress and Strain*.
- L. Euler, the elastic column; J. B. Johnson, the parabolic column formula.
- O. G. Julian and L. S. Lawrence, the alignment chart equations.
- Ramberg and Osgood, the stress-strain curve (module-only tangent modulus functions; not in the root index).

The oracle uses mpmath, numpy and scipy (BSD-3-Clause). Their spec citations also record `read: none`.
The oracle called the packages for values, and nobody read their source.
See [provenance](PROVENANCE.md) and [NOTICE](NOTICE) for the recorded source use. No upstream code was ported.

Licence: MIT OR Apache-2.0, as declared in [Cargo.toml](Cargo.toml).
