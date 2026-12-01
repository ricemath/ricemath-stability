# Compute Johnson and Rankine-Gordon column stress

Compute compressive column stress in MPa with the J. B. Johnson parabola or Rankine-Gordon reciprocal formula from yield stress, Young's modulus and slenderness. `johnson_stress` uses the parabola through its tangent transition to Euler, then the Euler curve; `rankine_stress` combines reciprocal yield and Euler stresses.

## Compute stress and the Johnson transition

This block returns `Result<(), Box<dyn core::error::Error>>`; `?` propagates errors.

```rust
use ricemath_stability::{johnson_stress, johnson_transition, rankine_stress};
use std::io::Write;
// Yield stress and E in MPa; slenderness L_eff/r is dimensionless.
let sy = 250.0_f64;
let e = 200_000.0;
let transition = johnson_transition(sy, e)?;
let johnson = johnson_stress(sy, e, 80.0)?;
let rankine = rankine_stress(sy, e, 80.0)?;
assert!(johnson > 0.0 && johnson < sy && rankine > 0.0 && rankine < sy);
assert!((johnson_stress(sy, e, transition)? - sy / 2.0).abs() < 1e-12);
writeln!(
    std::io::stdout(),
    "Transition slenderness = {transition}; Johnson = {johnson} MPa; Rankine-Gordon = {rankine} MPa"
)?;
Ok(())
```

## Inputs and units

All inputs must be finite. `johnson_transition` takes only `yield_stress` and `e`.

| Input | Unit | Valid range | Outside range |
|---|---|---|---|
| `yield_stress` | MPa | `> 0` | `InvalidInput`, name `yield_stress` |
| `e`, Young's modulus | MPa | `> 0` | `InvalidInput`, name `e` |
| `slenderness = L_eff/r` | dimensionless | `>= 0` | `InvalidInput`, name `slenderness` |

The stress output uses the input stress unit. Transition slenderness is dimensionless.

## Handle errors

Correct the argument named by `Error::InvalidInput { name, reason }`; NaN and infinity also fail. `Error::NotFinite` reports a nonfinite result or Johnson transition. Check units; use `f64` when `f32` cannot represent the calculation. The example propagates errors. Include a fallback arm when matching the non-exhaustive `Error` enum.

## Accuracy at and around the transition

The [validation report](../validation-report.json) gives these worst errors in units of `eps * scale`:

| Function | f64 | f32 |
|---|---|---|
| `johnson_transition` | 0.8435 | 0.2435 |
| `johnson_stress` | 1.438 | 1.033 |
| `rankine_stress` | 0.8833 | 0.9279 |

The [spec](../../spec/johnson.yaml) tests slenderness at, below and above the Johnson transition. These are observed fixture errors, not decimal digits or a uniform guarantee. Each fixture has its own bound.

## Pitfalls at zero slenderness and large values

Both stress functions accept zero slenderness and return the yield stress; Euler stress requires positive slenderness. At the Johnson transition the stress is half the yield stress, and the parabola meets the Euler curve with equal slope. Johnson checks transition overflow even when the requested slenderness lies on the Euler branch; this can limit `f32`. Do not mix Pa and MPa or pass a length as slenderness. Neither relation includes design-code factors.

## Related

Use [Euler stress and its inverse](euler-column-buckling.md) for the purely elastic relation. Use [the secant formula](secant-column-stress.md) for an eccentric pinned column and its inverse at first yield. [API and formulas](../../src/johnson.rs) · [Function index](../../README.md#find-a-function).
