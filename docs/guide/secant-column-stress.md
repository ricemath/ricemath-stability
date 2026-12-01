# Compute eccentric column stress with the secant formula

Compute maximum compressive stress in MPa for an eccentrically loaded pinned column with the secant formula, or invert it to find average stress at first yield. Use `secant_max_stress` for the forward calculation and `secant_yield_stress` for the inverse. The model applies equal load eccentricity at both ends, with single curvature.

## Compute the average stress at first yield

This block returns `Result<(), Box<dyn core::error::Error>>`; `?` propagates errors.

```rust
use ricemath_stability::{euler_stress, secant_max_stress, secant_yield_stress};
use std::io::Write;
// E and yield stress in MPa; slenderness and ecc = e_load*c/r² have no units.
let e = 200_000.0_f64;
let yield_stress = 250.0;
let average = secant_yield_stress(yield_stress, e, 100.0, 0.25)?;
let maximum = secant_max_stress(average, e, 100.0, 0.25)?;
assert!(average < yield_stress && average < euler_stress(e, 100.0)?);
assert!((maximum - yield_stress).abs() < 1e-12);
writeln!(
    std::io::stdout(),
    "Average stress at first yield = {average} MPa; maximum = {maximum} MPa"
)?;
Ok(())
```

## Inputs and units

All inputs must be finite. Stress units must agree; the example uses MPa.

| Input | Unit | Valid range | Outside range |
|---|---|---|---|
| `sigma = P/A`, forward average stress | MPa | `>= 0`, strictly below Euler stress | `InvalidInput`, name `sigma` |
| `yield_stress`, inverse target | MPa | `> 0` | `InvalidInput`, name `yield_stress` |
| `e`, Young's modulus | MPa | `> 0` | `InvalidInput`, name `e` |
| `slenderness = L_eff/r` | dimensionless | `> 0` | `InvalidInput`, name `slenderness` |
| `ecc = e_load*c/r²` | dimensionless | forward `>= 0`; inverse `> 0` | `InvalidInput`, name `ecc` |

## Handle errors

Correct the argument named by `Error::InvalidInput { name, reason }`. A load at or above the Euler stress is invalid even with zero eccentricity. `Error::NotFinite` means the computed stress is not finite; check units and consider `f64` for `f32` overflow. The inverse can return `Error::NotConverged { steps }`. Report the inputs and failure rather than using a stress from a failed search. The example propagates errors. A match on the non-exhaustive `Error` enum needs a fallback arm.

## Accuracy near the Euler stress

The [validation report](../validation-report.json) gives these worst errors in units of `eps * scale`:

| Function | f64 | f32 |
|---|---|---|
| `secant_max_stress` | 4709 | 4991 |
| `secant_yield_stress` | 0.9907 | 0.8097 |

The [spec](../../spec/secant.yaml) tests forward load ratios through 0.9999 of Euler stress, slenderness from 10 to 400, and `ecc` from 0 to 2; inverse `ecc` starts at 1e-6. These are tested ranges, not API limits. Near the Euler pole, conditioning magnifies error, especially in `f32`. Report values are observed fixture errors, not decimal digits or a uniform guarantee; each fixture has its own bound.

## Pitfalls with eccentricity and units

`ecc` is a ratio, not the eccentricity length. Use the same length unit for `e_load`, extreme-fibre distance `c` and radius `r`. Do not mix Pa and MPa. Zero load is allowed in the forward call; zero slenderness is not. First yield here is a stress condition, not a design strength.

## Related

Use [`euler_stress`](euler-column-buckling.md) to check the elastic load limit. Compare yield-dependent relations with [Johnson and Rankine-Gordon](johnson-rankine-column-stress.md). [API and formulas](../../src/secant.rs) · [Function index](../../README.md#find-a-function).
