# Worked examples

These examples show how stability calculations answer common questions with one consistent unit system.

## Find a column's critical load

A pinned steel column is 3000 mm long. Its elastic modulus is 200000 N/mm² and its second moment of area is 1000000 mm⁴.

```rust
use ricemath_stability::{Error, euler_load};

fn main() -> Result<(), Error> {
    let load = euler_load(200_000.0_f64, 1.0e6, 3000.0)?;
    println!("critical load = {load:.1} N");
    Ok(())
}
```

```python
import pyrmathstability as rm

load = rm.euler_load(200000.0, 1000000.0, 3000.0)
print(f"critical load = {load:.1f} N")
```

```text
critical load = 219324.5 N
```

This value is the elastic load where the column starts to buckle sideways.

## Find a braced frame column's effective length factor

Both column ends connect to beams with stiffness ratios of 1.0. The braced frame model gives a dimensionless factor for the column's effective length.

```rust
use ricemath_stability::{Error, k_braced};

fn main() -> Result<(), Error> {
    let factor = k_braced(1.0_f64, 1.0)?;
    println!("K = {factor:.4}");
    Ok(())
}
```

```python
import pyrmathstability as rm

factor = rm.k_braced(1.0, 1.0)
print(f"K = {factor:.4f}")
```

```text
K = 0.7743
```

Multiply this factor by the column length before using it as effective length.

## Estimate a plate's critical compression stress

A simply supported plate has a 400 mm width and 10 mm thickness. Use elastic modulus 200000 N/mm², Poisson ratio 0.3 and coefficient 4.

```rust
use ricemath_stability::{Error, plate_critical_stress};

fn main() -> Result<(), Error> {
    let stress = plate_critical_stress(4.0_f64, 200_000.0, 0.3, 10.0, 400.0)?;
    println!("critical stress = {stress:.2} N/mm²");
    Ok(())
}
```

```python
import pyrmathstability as rm

stress = rm.plate_critical_stress(4.0, 200000.0, 0.3, 10.0, 400.0)
print(f"critical stress = {stress:.2f} N/mm²")
```

```text
critical stress = 451.90 N/mm²
```

Compare this elastic stress with the stress in the plate to judge when buckling begins.
