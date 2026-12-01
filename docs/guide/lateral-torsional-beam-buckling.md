# Compute lateral-torsional beam buckling moment and span

Compute the elastic critical moment for lateral-torsional buckling (LTB) of a doubly symmetric beam under uniform moment with `ltb_moment`. Use `ltb_length` to find the span between lateral supports for a given moment. The model follows Timoshenko and Gere. The result is an elastic moment, not a design strength.

## Compute the critical moment and the span

This block returns `Result<(), Box<dyn core::error::Error>>`; `?` propagates errors.

```rust
use ricemath_stability::{ltb_length, ltb_moment};
use std::io::Write;
// N and mm: E, G in N/mm², Iy and J in mm⁴, Cw in mm⁶, span in mm.
let (e, g, iy, j, cw) = (200_000.0_f64, 77_000.0, 2.0e6, 1.0e5, 5.0e9);
// k and kw are dimensionless end factors; 1 means free to rotate and warp.
let m = ltb_moment(e, g, iy, j, cw, 4000.0, 1.0, 1.0)?;
let span = ltb_length(e, g, iy, j, cw, m)?; // m in N·mm.
assert!(m > 0.0 && (span - 4000.0).abs() < 1e-6 * 4000.0);
writeln!(std::io::stdout(), "M_cr = {m} N·mm; span = {span} mm")?;
Ok(())
```

## Inputs and units

| Input | Unit | Valid range | Outside range |
|---|---|---|---|
| `e`, `g` | F/L² | finite and `> 0` | `InvalidInput` |
| `iy`, `j` | L⁴ | finite and `> 0` | `InvalidInput` |
| `cw` | L⁶ | finite and `>= 0` (0: narrow section) | `InvalidInput` |
| `l`, `m` | L, F·L | finite and `> 0` | `InvalidInput` |
| `k`, `kw` | dimensionless | finite and `> 0` | `InvalidInput` |

`ltb_length` inverts `ltb_moment` for `k = kw = 1`. See the [spec](../../spec/ltb.yaml).

## Handle errors

Correct the input named by `Error::InvalidInput { name, reason }`. Checks run in argument order. `Error::NotFinite` means the result is not finite in the selected type; use `f64` if `f32` overflows. A match on the non-exhaustive `Error` needs a fallback arm.

## Accuracy for the beam functions

The [validation report](../validation-report.json) gives these worst errors in units of `eps * scale`:

| Function | f64 | f32 |
|---|---|---|
| `ltb_moment` | 1.616 | 1.624 |
| `ltb_length` | 1.638 | 1.248 |

These are observed fixture errors, not decimal digits or a uniform guarantee.

## Pitfalls

The functions assume uniform moment on a doubly symmetric section. Supply the span between lateral supports, not the full beam length. Use one consistent unit system.

## Related

[Torsional buckling](torsional-column-buckling.md) · [API and assumptions](../../src/ltb.rs) · [Function index](../../README.md#find-a-function).
