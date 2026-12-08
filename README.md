# ricemath-stability

Compute column buckling loads and stresses, beam buckling moments and plate buckling stress in Rust for engineers and scientists using Euler, secant, Johnson and Rankine-Gordon formulas in a consistent unit system.

## What you can compute

Each link below is a how-to page. The [guide index](docs/guide/index.md) maps questions to pages.

- [Compute Euler column buckling load, stress and slenderness](docs/guide/euler-column-buckling.md).
- [Compute eccentric column stress with the secant formula](docs/guide/secant-column-stress.md).
- [Compute Johnson and Rankine-Gordon column stress](docs/guide/johnson-rankine-column-stress.md).
- [Compute braced and sway effective length factors](docs/guide/alignment-chart-effective-length.md).
- [Compute torsional and flexural-torsional buckling loads](docs/guide/torsional-column-buckling.md).
- [Compute lateral-torsional beam buckling moment and span](docs/guide/lateral-torsional-beam-buckling.md).
- [Compute simply supported plate buckling stress](docs/guide/simply-supported-plate-buckling.md).
- [Compute pinned beam-column moment amplification](docs/guide/beam-column-moment-amplification.md).

## Install and compute an Euler buckling load

The Python package is `pyrmathstability` on PyPI (platform wheels, see [docs/python.md](docs/python.md)).

The package is prepared for release but has not been published. After the owner's first publish,
add this dependency to your `Cargo.toml`:

```toml
[dependencies]
ricemath-stability = "0.1.0"
```

Compute the critical load of a pinned column, then use a braced alignment-chart factor to
compute the load for an effective length. This example returns `Result<(), ricemath_stability::Error>`:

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

Use one consistent unit system. In the index below, F means force and L means length:
with N and mm, stress is N/mm² (MPa), load is N and moment is N·mm.
Angles are in radians. Section properties and effective lengths are caller inputs.
The results describe mechanics; they are not design strengths and contain no design-code factors.

## Find a function

Every function below is re-exported at the [crate root](src/lib.rs).
All return `Result<value, Error>`. Dimensionless quantities are marked “1”.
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

For the alignment equations, `G = sum(E I / L)` of the columns divided by that of the beams
at each end. For torsional functions, `r0` is the polar radius of gyration about the shear centre;
use the load definitions in [the module documentation](src/torsional.rs).
`Float` is the sealed numeric trait, `Error` is the error enum, and `VERSION` is the package version.

## Handle errors and choose a float type

Inputs must be finite. Moduli, effective lengths and positive section properties must be greater
than zero. Exceptions and ratio domains follow; [module rustdoc](src/lib.rs) gives argument details.

- `cw` and forward secant `ecc` may be zero; inverse secant `ecc` must be positive.
- Johnson and Rankine slenderness may be zero; Euler and secant slenderness must be positive.
- Forward secant `sigma` must be nonnegative and below the Euler stress, even when `ecc = 0`.
- Alignment `ga` and `gb` must be positive and finite; fixed and pinned ends are limits.
- Coupling requires `0 < h <= 1`, or `r0² > x0² + y0²`; shear centre offsets may have either sign.
- Plate `alpha` and `k` must be positive, `phi <= 2`, and `-1 < nu <= 0.5`.
- Beam-column load ratio requires `0 <= p < 1`; end-moment ratio requires `-1 <= beta <= 1`.

`Error::InvalidInput { name, reason }` identifies a nonfinite or out-of-domain input. Checks run
in argument order. `Error::NotFinite` means the computed result is not finite in the selected type.
`Error::NotConverged { steps }` reports a failed root search in the inverse secant, alignment or
coupled cubic calculation. The enum is non-exhaustive; callers need a fallback match arm.

Every indexed function accepts `f32` or `f64` through `Float`; all arguments of a call use the same
type. Select it with a suffix such as `200_000.0_f64` or `200_000.0_f32`. The library allocates
nothing. All transcendental operations go through `libm`.
For `no_std`, use `ricemath-stability = { version = "0.1.0", default-features = false }`.

## Check accuracy and validation

The [validation report](docs/validation-report.json) records 656 `f64` rows and 655 `f32` rows, including 72 and 76 error rows respectively.
Route O compares against mpmath at 60 digits; route S independently checks the mathematics with mpmath, as described in [the plan](PLAN.md).
Route X supplies numpy/scipy comparisons for 580 `f64` rows and 576 `f32` rows; route P tests properties such as inverses, limits and symmetry.
Each fixture sets its own bound `abs(result - oracle) <= k * eps * scale`; the report's `worst` is measured in units of `eps * scale`, not relative error or decimal digits.
Near critical loads, conditioning can magnify error; the report is evidence for the tested cases, not a uniform accuracy guarantee.

## C library

The C library `capi/` gives every function to C with the bits of the Rust result,
in f64 and f32, also without `std`; see [docs/c-api.md](docs/c-api.md).
It uses `unsafe` only at the C boundary; the Rust crate has no unsafe code.
The C library is not published.

A pure Go port of every function is in `go/` (package `stability`, standard library only, `float32` and `float64`); see [docs/go.md](docs/go.md).

## JavaScript and WebAssembly

The WebAssembly module `wasm/` and its JavaScript wrapper expose every function in f64 and f32 to Node and browsers.
The package is private and is not published; build and usage instructions, with a gate-checked Node example, are in [docs/wasm.md](docs/wasm.md).

## Python

The repository-local package `ricemath_stability` uses ctypes over the shared C library and is not published.
Setup, the API and a checked example are in [docs/python.md](docs/python.md).
The Perl binding `Math::RiceMath::Stability` uses FFI::Platypus over the shared C library; see [docs/perl.md](docs/perl.md).

- MATLAB/Octave functions, package build and a checked example: [docs/matlab.md](docs/matlab.md).
- [Excel XLL](docs/excel-xll.md)
## Citations and licence

The [specs](spec/) record these mechanics citations with `read: none` and `locator: missing`:

- S. P. Timoshenko and J. M. Gere, *Theory of Elastic Stability*.
- S. P. Timoshenko and S. Woinowsky-Krieger, *Theory of Plates and Shells*.
- W. C. Young and R. G. Budynas, *Roark's Formulas for Stress and Strain*.
- L. Euler, the elastic column; J. B. Johnson, the parabolic column formula.
- O. G. Julian and L. S. Lawrence, the alignment chart equations.
- Ramberg and Osgood, the stress-strain curve (module-only tangent modulus functions; not in the root index).

The oracle uses mpmath, numpy and scipy (BSD-3-Clause). Their spec citations also record `read: none`:
the packages were called for values, and their source was not read. See [provenance](PROVENANCE.md)
and [NOTICE](NOTICE) for the recorded source use. No upstream code was ported.

Licence: MIT OR Apache-2.0, as declared in [Cargo.toml](Cargo.toml).
