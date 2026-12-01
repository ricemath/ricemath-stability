# Compute pinned beam-column moment amplification

Compute the moment amplification factor of a pinned beam-column (axial load plus bending) with `amplification_uniform_load`, `amplification_point_load` or `amplification_end_moments`. The factor multiplies the first-order moment to give the second-order (P-delta) moment. It depends on the ratio `p = P/P_e` of axial load to the Euler load.

## Compute the amplification factor

This block returns `Result<(), Box<dyn core::error::Error>>`; `?` propagates errors.

```rust
use ricemath_stability::{
    amplification_end_moments, amplification_point_load, amplification_uniform_load, euler_load,
};
use std::io::Write;
// N and mm. P_e is the Euler load of the pinned column.
let pe = euler_load(200_000.0_f64, 1.0e6, 3000.0)?;
let axial = 100_000.0; // axial load P in N
let p = axial / pe; // load ratio P/P_e, dimensionless
let uniform = amplification_uniform_load(p)?;
let point = amplification_point_load(p)?;
let ends = amplification_end_moments(p, 0.0)?; // beta = M_A/M_B
assert!(uniform > 1.0 && point > 1.0 && ends >= 1.0 - 1e-12);
writeln!(
    std::io::stdout(),
    "uniform = {uniform}; point = {point}; ends = {ends}"
)?;
Ok(())
```

## Inputs and units

| Input | Unit | Valid range | Outside range |
|---|---|---|---|
| `p = P/P_e` | dimensionless | `0 <= p < 1` (0 to 0.999 tested) | `InvalidInput` |
| `beta = M_A/M_B` | dimensionless | `-1 <= beta <= 1` | `InvalidInput` |

`abs(M_B)` is the larger end moment. See the [spec](../../spec/beamcolumn.yaml).

## Handle errors

Correct the input named by `Error::InvalidInput { name, reason }`. Checks run in argument order. `Error::NotFinite` means the result is not finite in the selected type. A match on the non-exhaustive `Error` needs a fallback arm.

## Accuracy for the amplification functions

The [validation report](../validation-report.json) gives these worst errors in units of `eps * scale`:

| Function | f64 | f32 |
|---|---|---|
| `amplification_uniform_load` | 433.6 | 415.9 |
| `amplification_point_load` | 434.5 | 416.1 |
| `amplification_end_moments` | 435.2 | 416.3 |

These are observed fixture errors, not decimal digits or a uniform guarantee. The factors grow without bound as `p` approaches 1, so errors grow there.

## Pitfalls

Compute `P_e` for the same effective length as the beam-column. The factors apply to pinned members only. Keep `p` away from 1.

## Related

[Euler column buckling](euler-column-buckling.md) · [API and assumptions](../../src/beamcolumn.rs) · [Function index](../../README.md#find-a-function).
