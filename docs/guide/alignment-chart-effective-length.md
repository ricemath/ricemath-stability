# Compute braced and sway effective length factors

Compute dimensionless effective length factor K with the O. G. Julian and L. S. Lawrence alignment chart equations for a braced or sway frame column.
Use `k_braced` when lateral sway is prevented and `k_sway` when it is possible. Multiply `K` by member length before computing Euler load.
These are elastic solutions of the stated model, not design-code recommendations.

## Compute K and use the effective length

This block returns `Result<(), Box<dyn core::error::Error>>`; `?` propagates errors.

```rust
use ricemath_stability::{euler_load, k_braced, k_sway};
use std::io::Write;
// End ratios G are dimensionless; member length is in mm.
let braced = k_braced(1.0_f64, 1.0)?;
let sway = k_sway(1.0_f64, 1.0)?;
let length = 3000.0;
// E in MPa, I in mm⁴, K*L in mm gives load in N.
let load = euler_load(200_000.0, 1.0e6, braced * length)?;
assert!(braced > 0.5 && braced < 1.0 && sway > 1.0);
writeln!(
    std::io::stdout(),
    "K_braced = {braced}; K_sway = {sway}; braced P_cr = {load} N"
)?;
Ok(())
```

## Inputs and units

At each end, `G = sum(E I / L)` for columns divided by `sum(E I / L)` for beams.
Compute both sums in consistent units; the resulting ratio has no units.

| Input | Unit | Valid range | Outside range |
|---|---|---|---|
| `ga`, end A restraint ratio | dimensionless | finite and `> 0` | `InvalidInput`, name `ga` |
| `gb`, end B restraint ratio | dimensionless | finite and `> 0` | `InvalidInput`, name `gb` |

The [spec](../../spec/alignment.yaml) gives `0.5 < K < 1` for braced frames and `K > 1` for sway frames.
The Euler call above also requires finite positive modulus, second moment and effective length; see [Euler inputs](euler-column-buckling.md#inputs-and-units).

## Handle errors

Correct the ratio named by `Error::InvalidInput { name, reason }`. Checks run in argument order.
`Error::NotConverged { steps }` reports a failed search, including loss of the bracket or NaN after intermediate overflow.
`Error::NotFinite` means the computed factor is not finite. Check ratio magnitudes and use `f64` if `f32` overflows.
Do not use a failed result as `K`. The example propagates errors; a match on non-exhaustive `Error` needs a fallback arm.

## Accuracy for the alignment equations

The [validation report](../validation-report.json) gives these worst errors in units of `eps * scale`:

| Function | f64 | f32 |
|---|---|---|
| `k_braced` | 0.8126 | 0.6285 |
| `k_sway` | 1.000 | 0.8204 |

The spec tests ratios from 1e-6 (near fixed) to 1e6 (near pinned), including unequal end ratios.
These are tested ranges, not API limits or recommended end values. Report values are observed fixture errors, not decimal digits or a uniform guarantee.
Each fixture has its own bound; the functions solve pole-free equations by bisection.

## Pitfalls at fixed and pinned limits

Do not pass zero for a fixed end or infinity for a pinned end; these are limits approached by finite positive ratios.
Choose ratios from the frame stiffness model. Small and large test inputs are not physical prescriptions.
Use `K L`, not `K` alone, as effective length. Avoid overflowing the ratio products in `f32`.

## Related

Use [`euler_load`](euler-column-buckling.md) with the resulting effective length.
[API, both equations and assumptions](../../src/alignment.rs) · [Function index](../../README.md#find-a-function).
