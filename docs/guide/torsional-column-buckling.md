# Compute torsional and flexural-torsional buckling loads

Compute the elastic torsional buckling load of a column with `torsional_load`, and the coupled flexural-torsional buckling load with `flexural_torsional_symmetric` (one symmetry axis) or `flexural_torsional_load` (no symmetry axis). The model is St. Venant torsion plus warping stiffness, from the Timoshenko and Gere elastic stability theory. These are elastic loads of the stated model, not design strengths.

## Compute torsional and coupled loads

This block returns `Result<(), Box<dyn core::error::Error>>`; `?` propagates errors.

```rust
use ricemath_stability::{flexural_torsional_symmetric, torsional_load};
use std::io::Write;
// N and mm: E, G in N/mm², J in mm⁴, Cw in mm⁶, lengths in mm.
let pz = torsional_load(200_000.0_f64, 77_000.0, 1.0e5, 1.0e10, 3000.0, 100.0)?;
// Loads in N; h = 1 - y0²/r0² is dimensionless.
let coupled = flexural_torsional_symmetric(1.0e6, pz, 0.8)?;
assert!(pz > 0.0 && coupled > 0.0 && coupled <= 1.0e6_f64.min(pz));
writeln!(std::io::stdout(), "P_z = {pz} N; coupled = {coupled} N")?;
Ok(())
```

## Inputs and units

Use one consistent unit system. `r0` is the polar radius of gyration about the shear centre.

| Input | Unit | Valid range | Outside range |
|---|---|---|---|
| `e`, `g`, `j`, `l_z`, `r0` | F/L², F/L², L⁴, L, L | finite and `> 0` | `InvalidInput` |
| `cw` | L⁶ | finite and `>= 0` | `InvalidInput` |
| `py`, `pz`, `px` | F | finite and `> 0` | `InvalidInput` |
| `h` | dimensionless | `0 < h <= 1` | `InvalidInput` |
| `x0`, `y0` | L | finite, either sign; `r0² > x0² + y0²` | `InvalidInput` |

The [spec](../../spec/torsional.yaml) tests equal loads and a double root. `flexural_torsional_load` takes `px`, `py`, `pz`, `x0`, `y0`, `r0`, and returns the smallest root of a cubic.

## Handle errors

Correct the input named by `Error::InvalidInput { name, reason }`. Checks run in argument order. `Error::NotFinite` means the result is not finite in the selected type. `Error::NotConverged { steps }` reports a failed root search in the coupled cubic. A match on the non-exhaustive `Error` needs a fallback arm.

## Accuracy for the torsional functions

The [validation report](../validation-report.json) gives these worst errors in units of `eps * scale`:

| Function | f64 | f32 |
|---|---|---|
| `torsional_load` | 0.7396 | 1.240 |
| `flexural_torsional_symmetric` | 1.000 | 0.5150 |
| `flexural_torsional_load` | 0.5854 | 0.3809 |

These are observed fixture errors, not decimal digits or a uniform guarantee.

## Pitfalls

Measure shear-centre offsets from the centroid to the shear centre. Do not pass `h` greater than 1. Section properties are caller inputs; the crate does not compute them.

## Related

[Euler column buckling](euler-column-buckling.md) · [API and load definitions](../../src/torsional.rs) · [Function index](../../README.md#find-a-function).
