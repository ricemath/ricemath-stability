# Worked examples

These examples use consistent units and show elastic mechanics results.

## Check a pinned column load

A straight pinned column is 3000 mm long. Its elastic modulus is 200000 N/mm² and its second moment of area is 1000000 mm⁴.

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

load = rm.euler_load(200_000.0, 1.0e6, 3000.0)
print(f"critical load = {load:.1f} N")
```

```text
critical load = 219324.5 N
```

This load is the elastic value at which the ideal pinned column starts to buckle.

## Find a braced frame effective length

A braced column has equal end stiffness ratios of 1.0. The result is a dimensionless effective length factor.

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

Use this factor to convert the member length to its effective length for the stated frame model.

## Check a simply supported plate stress

A simply supported plate has width 400 mm and thickness 10 mm. Its elastic modulus is 200000 N/mm² and Poisson ratio is 0.3.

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

stress = rm.plate_critical_stress(4.0, 200_000.0, 0.3, 10.0, 400.0)
print(f"critical stress = {stress:.2f} N/mm²")
```

```text
critical stress = 451.90 N/mm²
```

This is the elastic stress at plate buckling for the stated edge support and geometry.
