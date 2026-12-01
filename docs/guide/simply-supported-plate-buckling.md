# Compute simply supported plate buckling stress

Compute the elastic critical buckling stress of a simply supported rectangular plate under compression, with the buckling coefficient `k` from `plate_k_compression` (uniaxial) or `plate_k_biaxial` (biaxial) and the stress from `plate_critical_stress`. The model follows Timoshenko and Woinowsky-Krieger. The result is an elastic stress, not a design strength.

## Compute k and the critical stress

This block returns `Result<(), Box<dyn core::error::Error>>`; `?` propagates errors.

```rust
use ricemath_stability::{plate_critical_stress, plate_k_compression};
use std::io::Write;
// alpha = a/b is dimensionless; a square plate has alpha = 1.
let [k, m] = plate_k_compression(1.0_f64)?;
// E in N/mm², nu dimensionless, thickness t and width b in mm; result in N/mm².
let stress = plate_critical_stress(k, 200_000.0, 0.3, 10.0, 500.0)?;
assert!((k - 4.0).abs() < 1e-9 && m >= 1.0 && stress > 0.0);
writeln!(
    std::io::stdout(),
    "k = {k}; half waves = {m}; stress = {stress} MPa"
)?;
Ok(())
```

## Inputs and units

| Input | Unit | Valid range | Outside range |
|---|---|---|---|
| `alpha = a/b` | dimensionless | finite and `> 0` (0.1 to 1e6 tested) | `InvalidInput` |
| `phi = sigma_y/sigma_x` | dimensionless | finite and `<= 2` | `InvalidInput` |
| `k` | dimensionless | finite and `> 0` | `InvalidInput` |
| `e` | F/L² | finite and `> 0` | `InvalidInput` |
| `nu` | dimensionless | `-1 < nu <= 0.5` | `InvalidInput` |
| `t`, `b` | L | finite and `> 0` | `InvalidInput` |

The coefficient functions return `[k, m]`, where `m` is the longitudinal half-wave count. See the [spec](../../spec/plate.yaml).

## Handle errors

Correct the input named by `Error::InvalidInput { name, reason }`. Checks run in argument order. `Error::NotFinite` means the result is not finite in the selected type. A match on the non-exhaustive `Error` needs a fallback arm.

## Accuracy for the plate functions

The [validation report](../validation-report.json) gives these worst errors in units of `eps * scale`:

| Function | f64 | f32 |
|---|---|---|
| `plate_k_compression` | 1.000 | 1.638 |
| `plate_k_biaxial` | 1.000 | 0.9527 |
| `plate_critical_stress` | 1.049 | 2.171 |

These are observed fixture errors, not decimal digits or a uniform guarantee.

## Pitfalls

These functions cover simply supported edges only. Use the same unit system for `e`, `t` and `b`. Do not treat `k` as a design value.

## Related

[Lateral-torsional beam buckling](lateral-torsional-beam-buckling.md) · [API and assumptions](../../src/plate.rs) · [Function index](../../README.md#find-a-function).
