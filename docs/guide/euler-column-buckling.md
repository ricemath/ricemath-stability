# Compute Euler column buckling load, stress and slenderness

Compute Euler critical column load in N, critical stress in MPa, or dimensionless slenderness with `euler_load`, `euler_stress` and `euler_slenderness` using N and mm. The model is a straight, prismatic, linear elastic column under axial load. Supply the effective length `L_eff = K L`.

## Compute the load and invert the stress

This block returns `Result<(), Box<dyn core::error::Error>>`; `?` propagates calculation and output errors.

```rust
use ricemath_stability::{euler_load, euler_slenderness, euler_stress};
use std::io::Write;
// N and mm: E in N/mm² (MPa), I in mm⁴, effective length in mm.
let e = 200_000.0_f64;
let load = euler_load(e, 1.0e6, 3000.0)?;
let stress = euler_stress(e, 100.0)?; // Slenderness L_eff/r is dimensionless.
let slenderness = euler_slenderness(e, stress)?;
assert!(load > 0.0 && (slenderness - 100.0).abs() < 1e-12);
writeln!(
    std::io::stdout(),
    "P_cr = {load} N; stress = {stress} MPa; slenderness = {slenderness}"
)?;
Ok(())
```

## Inputs and units

All inputs must be finite. Use one consistent unit system; the table uses N and mm.

| Input | Unit | Valid range | Outside range |
|---|---|---|---|
| `e`, Young's modulus | MPa = N/mm² | `> 0` | `InvalidInput`, name `e` |
| `i`, second moment of area | mm⁴ | `> 0` | `InvalidInput`, name `i` |
| `l_eff`, effective length | mm | `> 0` | `InvalidInput`, name `l_eff` |
| `slenderness = L_eff/r` | dimensionless | `> 0` | `InvalidInput`, name `slenderness` |
| `stress`, inverse target | MPa | `> 0` | `InvalidInput`, name `stress` |

## Handle errors

Correct the named argument on `Error::InvalidInput { name, reason }`; NaN and infinity also fail. `Error::NotFinite` means the result overflows the selected type. Check units and use `f64` if `f32` is too small. The example propagates errors. If matching `Error`, include a fallback arm because the enum is non-exhaustive.

## Accuracy for Euler functions

The [validation report](../validation-report.json) gives these worst errors in units of `eps * scale`:

| Function | f64 | f32 |
|---|---|---|
| `euler_load` | 1.632 | 1.699 |
| `euler_stress` | 0.8703 | 0.9075 |
| `euler_slenderness` | 0.8583 | 0.6306 |

These are observed fixture errors, not decimal digits or a uniform guarantee. Each fixture has its own bound. See the [Euler spec](../../spec/euler.yaml) and [validation routes](../../PLAN.md#sources-and-validation-routes).

## Pitfalls when choosing inputs

Do not pass member length when `K` differs from unity, or a length in place of slenderness. Do not mix Pa with MPa, or m⁴ with mm⁴. Zero slenderness and zero inverse target stress are invalid. `f32` overflow is tested. These mechanics results are not design strengths.

## Related

Use [alignment factors](alignment-chart-effective-length.md) to obtain `K`, then call `euler_load` with `K L`. For eccentric load, use [the secant formula](secant-column-stress.md); for yield-dependent relations, use [Johnson and Rankine-Gordon](johnson-rankine-column-stress.md). [API and formulas](../../src/euler.rs) · [Function index](../../README.md#find-a-function).
