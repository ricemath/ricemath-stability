# ricemath-stability

**Languages:** [Rust](https://github.com/ricemath/ricemath-stability/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-stability/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-stability/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-stability/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-stability/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-stability/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-stability/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-stability/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-stability/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-stability/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-stability/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-stability/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-stability/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-stability/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-stability/blob/main/docs/excel-xll.md) | [PHP](https://github.com/ricemath/ricemath-stability/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-stability/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-stability/blob/main/vb/README.md)

ricemath-stability is a library of small calculations for slim parts that can bend, twist or buckle. Buckling means that a part under push suddenly bends away, even when the material is still strong. A thin ruler that you push on its ends does this. Engineers who design columns, beams, steel frames and thin plates need these numbers. So do students and people who write tools for them. You give the library sizes, material values and loads, and it gives back a force, a stress or a length. For example, you give the stiffness of a steel column and its length, and `euler_load` tells you the force at which the column starts to bend sideways. The library has no design rules and no safety factors: it gives the pure physical values. A result is a calculation and not professional advice, and a qualified person checks it before use.

This Rust crate has these properties:

- It covers column buckling loads and stresses, beam buckling moments and plate buckling stress.
- It uses the Euler, secant, Johnson and Rankine-Gordon formulas in one consistent unit system.
- The results are mechanics values, not design strengths. They contain no design-code factors.
- `no_std`: the crate works without the standard library.
- No allocation: the library allocates nothing.
- No unsafe code in the default build. The optional feature `simd` uses unsafe code for the processor instructions, in `src/simd/` only.
- `f32` and `f64`: every function accepts both types.
- All transcendental operations (for example `sin` and `exp`) go through `libm`.

## Install

Run this command in your project:

```sh
cargo add ricemath-stability
```

Or add this line to the `[dependencies]` section of your `Cargo.toml`:

```toml
ricemath-stability = "0.1"
```

The `simd` feature is off by default. To turn it on, use:

```toml
ricemath-stability = { version = "0.1", features = ["simd"] }
```

On ARM64 it runs the Euler batch functions with NEON. The AVX2 path for x86-64 was removed: it was
slower than the plain loop in every measured row (see `docs/benchmarks.md`), so x86-64 uses the scalar kernel.
Other processors use the scalar kernel. Each result has the same bits as the scalar function.
Use `batch_kernel()` to see which kernel runs. See [measured timings](docs/benchmarks.md).

For `no_std`, use `ricemath-stability = { version = "0.1", default-features = false }`.

- Rust versions: Rust 1.85 or later.
- Platforms: any platform that Rust supports. The crate has no system dependency. It also builds for bare-metal and WebAssembly targets.
- Import line: `use ricemath_stability::euler_load;`. Every function is at the crate root.

You can use the same functions from other languages. See the Languages line at the top of this page.

- Python: `pip install pyrmathstability` (PyPI). See [docs/python.md](https://github.com/ricemath/ricemath-stability/blob/main/docs/python.md).
- JavaScript and TypeScript: `npm install @ricemath/stability` (npm, Node 22 or later). See [docs/wasm.md](https://github.com/ricemath/ricemath-stability/blob/main/docs/wasm.md).
- Ada: a native Ada 2022 port in `ada/`. See [docs/ada.md](https://github.com/ricemath/ricemath-stability/blob/main/docs/ada.md) for the install command and source build steps.
- Go: `go get ricemath.com/stability@v0.1.2` installs the package. To build from a checkout instead, see [docs/go.md](https://github.com/ricemath/ricemath-stability/blob/main/docs/go.md) shows.
- Perl: `cpanm Math::RiceMath::Stability` installs the module from CPAN. It needs the C library. See [docs/perl.md](https://github.com/ricemath/ricemath-stability/blob/main/docs/perl.md).
- C, MATLAB and Octave, and Excel: build them from a checkout. See [docs/c-api.md](https://github.com/ricemath/ricemath-stability/blob/main/docs/c-api.md), [docs/matlab.md](https://github.com/ricemath/ricemath-stability/blob/main/docs/matlab.md) and [docs/excel-xll.md](https://github.com/ricemath/ricemath-stability/blob/main/docs/excel-xll.md).
- [Excel add-in](docs/excel.md)
- [Worked examples](docs/pages/examples.md)

## Quick start

This program calculates the critical load of a pinned column. The column is 3000 mm long. Its modulus is 200 000 N/mm² and its second moment of area is 1 000 000 mm⁴.

```rust
use ricemath_stability::{Error, euler_load};

fn main() -> Result<(), Error> {
    let load = euler_load(200_000.0_f64, 1.0e6, 3000.0)?;
    println!("load = {load:.1} N");
    Ok(())
}
```

```text
load = 219324.5 N
```

This program gives an input that is not valid (a length below 0). The function returns an error, not a wrong number.

```rust
use ricemath_stability::euler_load;

fn main() {
    match euler_load(200_000.0_f64, 1.0e6, -3000.0) {
        Ok(load) => println!("load = {load:.1} N"),
        Err(error) => println!("error: {error}"),
    }
}
```

```text
error: invalid input l_eff: must be finite and greater than 0
```

Use one consistent unit system. With N and mm, stress is N/mm² (MPa), load is N and moment is N·mm.
Angles are in radians. Section properties and effective lengths are inputs that you supply.

## Functions

The table is an index. Each name links to its section. In the table, F is force and L is length. The mark “1” shows a dimensionless quantity.

- [`euler_load`](#euler_load): returns critical load (F); inputs `e` (F/L²), `i` (L⁴), `l_eff` (L).
- [`euler_stress`](#euler_stress): returns critical stress (F/L²); inputs `e` (F/L²), `slenderness` (1).
- [`euler_slenderness`](#euler_slenderness): returns slenderness (1); inputs `e`, `stress` (F/L²).
- [`secant_max_stress`](#secant_max_stress): returns largest compressive stress (F/L²); inputs `sigma`, `e` (F/L²), `slenderness`, `ecc` (1).
- [`secant_yield_stress`](#secant_yield_stress): returns average stress at first yield (F/L²); inputs `yield_stress`, `e` (F/L²), `slenderness`, `ecc` (1).
- [`johnson_transition`](#johnson_transition): returns transition slenderness (1); inputs `yield_stress`, `e` (F/L²).
- [`johnson_stress`](#johnson_stress): returns compressive stress (F/L²); inputs `yield_stress`, `e` (F/L²), `slenderness` (1).
- [`rankine_stress`](#rankine_stress): returns compressive stress (F/L²); inputs `yield_stress`, `e` (F/L²), `slenderness` (1).
- [`k_braced`](#k_braced): returns effective length factor K (1); inputs `ga`, `gb` (1).
- [`k_sway`](#k_sway): returns effective length factor K (1); inputs `ga`, `gb` (1).
- [`torsional_load`](#torsional_load): returns torsional buckling load (F); inputs `e`, `g` (F/L²), `j` (L⁴), `cw` (L⁶), `l_z`, `r0` (L).
- [`flexural_torsional_symmetric`](#flexural_torsional_symmetric): returns smaller coupled buckling load (F); inputs `py`, `pz` (F), `h` (1).
- [`flexural_torsional_load`](#flexural_torsional_load): returns smallest coupled buckling load (F); inputs `px`, `py`, `pz` (F), `x0`, `y0`, `r0` (L).
- [`ltb_moment`](#ltb_moment): returns critical moment (F·L); inputs `e`, `g` (F/L²), `iy`, `j` (L⁴), `cw` (L⁶), `l` (L), `k`, `kw` (1).
- [`ltb_length`](#ltb_length): returns span between lateral supports (L); inputs `e`, `g` (F/L²), `iy`, `j` (L⁴), `cw` (L⁶), `m` (F·L).
- [`plate_k_compression`](#plate_k_compression): returns `[k, m]` (both 1); inputs `alpha = a/b` (1).
- [`plate_k_biaxial`](#plate_k_biaxial): returns `[k, m]` (both 1); inputs `alpha = a/b`, `phi = sigma_y/sigma_x` (1).
- [`plate_critical_stress`](#plate_critical_stress): returns critical stress (F/L²); inputs `k` (1), `e` (F/L²), `nu` (1), `t`, `b` (L).
- [`amplification_uniform_load`](#amplification_uniform_load): returns moment amplification (1); inputs `p = P/P_e` (1).
- [`amplification_point_load`](#amplification_point_load): returns moment amplification (1); inputs `p = P/P_e` (1).
- [`amplification_end_moments`](#amplification_end_moments): returns moment amplification (1); inputs `p = P/P_e`, `beta = M_A/M_B` (1).

Each how-to page below gives one task from start to end. The [guide index](https://github.com/ricemath/ricemath-stability/blob/main/docs/guide/index.md) maps questions to pages.

- [Compute Euler column buckling load, stress and slenderness](https://github.com/ricemath/ricemath-stability/blob/main/docs/guide/euler-column-buckling.md).
- [Compute eccentric column stress with the secant formula](https://github.com/ricemath/ricemath-stability/blob/main/docs/guide/secant-column-stress.md).
- [Compute Johnson and Rankine-Gordon column stress](https://github.com/ricemath/ricemath-stability/blob/main/docs/guide/johnson-rankine-column-stress.md).
- [Compute braced and sway effective length factors](https://github.com/ricemath/ricemath-stability/blob/main/docs/guide/alignment-chart-effective-length.md).
- [Compute torsional and flexural-torsional buckling loads](https://github.com/ricemath/ricemath-stability/blob/main/docs/guide/torsional-column-buckling.md).
- [Compute lateral-torsional beam buckling moment and span](https://github.com/ricemath/ricemath-stability/blob/main/docs/guide/lateral-torsional-beam-buckling.md).
- [Compute simply supported plate buckling stress](https://github.com/ricemath/ricemath-stability/blob/main/docs/guide/simply-supported-plate-buckling.md).
- [Compute pinned beam-column moment amplification](https://github.com/ricemath/ricemath-stability/blob/main/docs/guide/beam-column-moment-amplification.md).

Every function has the form `fn name<T: Float>(...) -> Result<T, Error>`, with `T` equal to `f32` or `f64`. A function that gives two numbers returns `Result<[T; 2], Error>`. All arguments of one call have the same type `T`. In the tables of inputs, "unit" shows the kind of unit. With N and mm, a stress is in N/mm².
`Float` is a sealed numeric trait: you can use it, and you cannot implement it. `Error` is the error type. The section [Errors](#errors) describes it.

### `euler_load`

- **In plain words:** Tells you the force at which a long, thin, straight column starts to bend sideways. You need it when you check that a column is not too slim for its load.
- **Call:**

```rust,ignore
pub fn euler_load<T: Float>(e: T, i: T, l_eff: T) -> Result<T, Error>
```

- **Inputs:**

  - `e` (`T`): Elastic modulus of the material. Unit: stress (N/mm²). Limits: finite, above 0.
  - `i` (`T`): Second moment of area of the cross-section. Unit: length⁴ (mm⁴). Limits: finite, above 0.
  - `l_eff` (`T`): Effective length of the column. Unit: length (mm). Limits: finite, above 0.

- **Result:** `T`, a force (N). It is the critical load.
- **Errors:** `Error::InvalidInput` when `e`, `i` or `l_eff` is not finite or is 0 or less. Correct that input. `Error::NotFinite` when the result is too large for the type. Use smaller values or the `f64` type.
- **Example:**

```rust
use ricemath_stability::{Error, euler_load};

fn main() -> Result<(), Error> {
    let load = euler_load(200_000.0_f64, 1.0e6, 3000.0)?;
    println!("critical load = {load:.1} N");
    Ok(())
}
```

```text
critical load = 219324.5 N
```

- **Method:** Euler's elastic buckling formula: pi squared times stiffness over effective length squared.

### `euler_stress`

- **In plain words:** Tells you the stress at which a column of a given slenderness starts to bend sideways. Use it when you know the slenderness and not the section.
- **Call:**

```rust,ignore
pub fn euler_stress<T: Float>(e: T, slenderness: T) -> Result<T, Error>
```

- **Inputs:**

  - `e` (`T`): Elastic modulus. Unit: stress (N/mm²). Limits: finite, above 0.
  - `slenderness` (`T`): Effective length divided by radius of gyration. Unit: none. Limits: finite, above 0.

- **Result:** `T`, a stress in the unit of `e`. It is the critical stress.
- **Errors:** `Error::InvalidInput` when `e` or `slenderness` is not finite or is 0 or less. Correct that input. `Error::NotFinite` when the result is too large. Use `f64`.
- **Example:**

```rust
use ricemath_stability::{Error, euler_stress};

fn main() -> Result<(), Error> {
    let stress = euler_stress(200_000.0_f64, 100.0)?;
    println!("critical stress = {stress:.2} N/mm²");
    Ok(())
}
```

```text
critical stress = 197.39 N/mm²
```

- **Method:** Euler stress: pi squared times `e` over slenderness squared.

### `euler_slenderness`

- **In plain words:** Tells you how slim a column may be before a given stress makes it bend sideways. It is the reverse of `euler_stress`.
- **Call:**

```rust,ignore
pub fn euler_slenderness<T: Float>(e: T, stress: T) -> Result<T, Error>
```

- **Inputs:**

  - `e` (`T`): Elastic modulus. Unit: stress (N/mm²). Limits: finite, above 0.
  - `stress` (`T`): Target stress, same unit as `e`. Unit: stress (N/mm²). Limits: finite, above 0.

- **Result:** `T`, the slenderness (no unit).
- **Errors:** `Error::InvalidInput` when `e` or `stress` is not finite or is 0 or less. Correct that input. `Error::NotFinite` when the result is too large. Use `f64`.
- **Example:**

```rust
use ricemath_stability::{Error, euler_slenderness};

fn main() -> Result<(), Error> {
    let slenderness = euler_slenderness(200_000.0_f64, 50.0)?;
    println!("slenderness = {slenderness:.2}");
    Ok(())
}
```

```text
slenderness = 198.69
```

- **Method:** Solves the Euler stress formula for the slenderness.

### `euler_load_batch`

- **In plain words:** Runs `euler_load` on each lane of three slices. Each lane has the same bits as the single call. Use it for many inputs at once.
- **Call:**

```rust,ignore
pub fn euler_load_batch<T: Float>(
    e: &[T],
    i: &[T],
    l_eff: &[T],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError>
```

- **Errors:** `BatchError::LengthMismatch` when a slice length differs from the others. Nothing is written then. Give slices of one length.

### `euler_stress_batch`

- **In plain words:** Runs `euler_stress` on each lane of two slices. Each lane has the same bits as the single call. Use it for many inputs at once.
- **Call:**

```rust,ignore
pub fn euler_stress_batch<T: Float>(
    e: &[T],
    slenderness: &[T],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError>
```

- **Errors:** `BatchError::LengthMismatch` when a slice length differs from the others. Nothing is written then. Give slices of one length.

### `euler_slenderness_batch`

- **In plain words:** Runs `euler_slenderness` on each lane of two slices. Each lane has the same bits as the single call. Use it for many inputs at once.
- **Call:**

```rust,ignore
pub fn euler_slenderness_batch<T: Float>(
    e: &[T],
    stress: &[T],
    out: &mut [Result<T, Error>],
) -> Result<(), BatchError>
```

- **Errors:** `BatchError::LengthMismatch` when a slice length differs from the others. Nothing is written then. Give slices of one length.

### `batch_kernel`

- **In plain words:** Tells you the name of the code that runs the batch functions: `scalar` or `avx2`.
- **Call:**

```rust,ignore
pub fn batch_kernel() -> &'static str
```

- **Errors:** None.

### `batch_force_scalar`

- **In plain words:** Forces the scalar batch code for tests when `on` is true. When it is false, the processor selects the code. Without `simd`, this has no effect.
- **Call:**

```rust,ignore
pub fn batch_force_scalar(on: bool)
```

- **Errors:** None.

### `secant_max_stress`

- **In plain words:** Tells you the largest stress in a column when the load does not push exactly on the centre line. Use it to see how much a small offset adds to the stress.
- **Call:**

```rust,ignore
pub fn secant_max_stress<T: Float>(
    sigma: T,
    e: T,
    slenderness: T,
    ecc: T,
) -> Result<T, Error>
```

- **Inputs:**

  - `sigma` (`T`): Average stress, force over area. Unit: stress (N/mm²). Limits: finite, 0 or more, below the Euler stress of the column.
  - `e` (`T`): Elastic modulus. Unit: stress (N/mm²). Limits: finite, above 0.
  - `slenderness` (`T`): Effective length over radius of gyration. Unit: none. Limits: finite, above 0.
  - `ecc` (`T`): Offset ratio: offset times distance to the edge, over radius of gyration squared. Unit: none. Limits: finite, 0 or more.

- **Result:** `T`, the largest stress, in the unit of `sigma`.
- **Errors:** `Error::InvalidInput` when `sigma` is below 0 or is at or above the Euler stress, when `e` or `slenderness` is 0 or less, when `ecc` is below 0, or when an input is not finite. Correct that input. This holds also when `ecc` is 0. `Error::NotFinite` when the result is too large.
- **Example:**

```rust
use ricemath_stability::{Error, secant_max_stress};

fn main() -> Result<(), Error> {
    let stress = secant_max_stress(100.0_f64, 200_000.0, 100.0, 0.2)?;
    println!("largest stress = {stress:.2} N/mm²");
    Ok(())
}
```

```text
largest stress = 145.72 N/mm²
```

- **Method:** The secant formula of a column with pinned ends and an offset load.

### `secant_yield_stress`

- **In plain words:** Tells you the average stress at which an offset column first starts to yield (the material starts to deform for good). It is the reverse of `secant_max_stress`.
- **Call:**

```rust,ignore
pub fn secant_yield_stress<T: Float>(
    yield_stress: T,
    e: T,
    slenderness: T,
    ecc: T,
) -> Result<T, Error>
```

- **Inputs:**

  - `yield_stress` (`T`): Yield stress of the material. Unit: stress (N/mm²). Limits: finite, above 0.
  - `e` (`T`): Elastic modulus, same unit. Unit: stress (N/mm²). Limits: finite, above 0.
  - `slenderness` (`T`): Effective length over radius of gyration. Unit: none. Limits: finite, above 0.
  - `ecc` (`T`): Offset ratio, as for `secant_max_stress`. Unit: none. Limits: finite, above 0 (0 is not allowed).

- **Result:** `T`, the average stress at first yield, in the unit of `yield_stress`.
- **Errors:** `Error::InvalidInput` when an input is not finite or is 0 or less. Correct that input. `Error::NotConverged { steps }` when the root search finds no answer. Check that the inputs are realistic. `Error::NotFinite` when the result is too large.
- **Example:**

```rust
use ricemath_stability::{Error, secant_yield_stress};

fn main() -> Result<(), Error> {
    let stress = secant_yield_stress(250.0_f64, 200_000.0, 100.0, 0.2)?;
    println!("stress at first yield = {stress:.2} N/mm²");
    Ok(())
}
```

```text
stress at first yield = 138.94 N/mm²
```

- **Method:** Searches by bisection for the stress at which the largest stress equals the yield stress.

### `johnson_transition`

- **In plain words:** Tells you the slenderness where two column rules meet. Below it the column fails by yielding. Above it the column bends sideways.
- **Call:**

```rust,ignore
pub fn johnson_transition<T: Float>(
    yield_stress: T,
    e: T,
) -> Result<T, Error>
```

- **Inputs:**

  - `yield_stress` (`T`): Yield stress. Unit: stress (N/mm²). Limits: finite, above 0.
  - `e` (`T`): Elastic modulus, same unit. Unit: stress (N/mm²). Limits: finite, above 0.

- **Result:** `T`, the transition slenderness (no unit).
- **Errors:** `Error::InvalidInput` when `yield_stress` or `e` is not finite or is 0 or less. Correct that input. `Error::NotFinite` when the result is too large.
- **Example:**

```rust
use ricemath_stability::{Error, johnson_transition};

fn main() -> Result<(), Error> {
    let transition = johnson_transition(250.0_f64, 200_000.0)?;
    println!("transition slenderness = {transition:.2}");
    Ok(())
}
```

```text
transition slenderness = 125.66
```

- **Method:** Makes the parabola and the Euler curve meet with the same slope, and gives the slenderness at that point.

### `johnson_stress`

- **In plain words:** Tells you the failure stress of a column of a given slenderness, for short and long columns with one rule. Use it when a column may yield before it bends.
- **Call:**

```rust,ignore
pub fn johnson_stress<T: Float>(
    yield_stress: T,
    e: T,
    slenderness: T,
) -> Result<T, Error>
```

- **Inputs:**

  - `yield_stress` (`T`): Yield stress. Unit: stress (N/mm²). Limits: finite, above 0.
  - `e` (`T`): Elastic modulus, same unit. Unit: stress (N/mm²). Limits: finite, above 0.
  - `slenderness` (`T`): Effective length over radius of gyration. Unit: none. Limits: finite, 0 or more.

- **Result:** `T`, the stress, in the unit of `yield_stress`. A slenderness of 0 gives the yield stress.
- **Errors:** `Error::InvalidInput` when `yield_stress` or `e` is 0 or less, when `slenderness` is below 0, or when an input is not finite. Correct that input. `Error::NotFinite` when the result is too large.
- **Example:**

```rust
use ricemath_stability::{Error, johnson_stress};

fn main() -> Result<(), Error> {
    let stress = johnson_stress(250.0_f64, 200_000.0, 60.0)?;
    println!("failure stress = {stress:.2} N/mm²");
    Ok(())
}
```

```text
failure stress = 221.50 N/mm²
```

- **Method:** J. B. Johnson's parabola below the transition slenderness, and the Euler stress above it.

### `rankine_stress`

- **In plain words:** Tells you the failure stress of a column by a second rule. This rule blends yielding and sideways bending in one smooth curve.
- **Call:**

```rust,ignore
pub fn rankine_stress<T: Float>(
    yield_stress: T,
    e: T,
    slenderness: T,
) -> Result<T, Error>
```

- **Inputs:**

  - `yield_stress` (`T`): Yield stress. Unit: stress (N/mm²). Limits: finite, above 0.
  - `e` (`T`): Elastic modulus, same unit. Unit: stress (N/mm²). Limits: finite, above 0.
  - `slenderness` (`T`): Effective length over radius of gyration. Unit: none. Limits: finite, 0 or more.

- **Result:** `T`, the stress, in the unit of `yield_stress`. A slenderness of 0 gives the yield stress.
- **Errors:** `Error::InvalidInput` when `yield_stress` or `e` is 0 or less, when `slenderness` is below 0, or when an input is not finite. Correct that input. `Error::NotFinite` when the result is too large.
- **Example:**

```rust
use ricemath_stability::{Error, rankine_stress};

fn main() -> Result<(), Error> {
    let stress = rankine_stress(250.0_f64, 200_000.0, 100.0)?;
    println!("failure stress = {stress:.2} N/mm²");
    Ok(())
}
```

```text
failure stress = 110.30 N/mm²
```

- **Method:** The Rankine-Gordon formula: the reverse of the sum of the reverse yield stress and the reverse Euler stress.

### `k_braced`

- **In plain words:** Tells you how long a column behaves, as a share of its real length, when the frame cannot sway. Use the answer with `euler_load`.
- **Call:**

```rust,ignore
pub fn k_braced<T: Float>(ga: T, gb: T) -> Result<T, Error>
```

- **Inputs:**

  - `ga` (`T`): Stiffness ratio at one end: the sum of column stiffness over the sum of beam stiffness. Unit: none. Limits: finite, above 0; tested from 0.000001 to 1000000.
  - `gb` (`T`): Same ratio at the other end. Unit: none. Limits: finite, above 0.

- **Result:** `T`, the effective length factor K (no unit).
- **Errors:** `Error::InvalidInput` when `ga` or `gb` is not finite or is 0 or less. Correct that input. `Error::NotConverged { steps }` when the root search finds no answer. `Error::NotFinite` when the result is not finite.
- **Example:**

```rust
use ricemath_stability::{Error, k_braced};

fn main() -> Result<(), Error> {
    let k = k_braced(1.0_f64, 1.0)?;
    println!("K = {k:.4}");
    Ok(())
}
```

```text
K = 0.7743
```

- **Method:** Solves the alignment chart equation of Julian and Lawrence for a frame that cannot sway, by a root search. `G` is `sum(E I / L)` of the columns divided by that of the beams at each end.

### `k_sway`

- **In plain words:** Tells you how long a column behaves, as a share of its real length, when the frame can sway. The answer is more than 1.
- **Call:**

```rust,ignore
pub fn k_sway<T: Float>(ga: T, gb: T) -> Result<T, Error>
```

- **Inputs:**

  - `ga` (`T`): Stiffness ratio at one end. Unit: none. Limits: finite, above 0; tested from 0.000001 to 1000000.
  - `gb` (`T`): Same ratio at the other end. Unit: none. Limits: finite, above 0.

- **Result:** `T`, the effective length factor K (no unit), above 1.
- **Errors:** `Error::InvalidInput` when `ga` or `gb` is not finite or is 0 or less. Correct that input. `Error::NotConverged { steps }` when the root search finds no answer. `Error::NotFinite` when the result is not finite.
- **Example:**

```rust
use ricemath_stability::{Error, k_sway};

fn main() -> Result<(), Error> {
    let k = k_sway(1.0_f64, 1.0)?;
    println!("K = {k:.4}");
    Ok(())
}
```

```text
K = 1.3173
```

- **Method:** Solves the alignment chart equation of Julian and Lawrence for a frame that can sway, by a root search.

### `torsional_load`

- **In plain words:** Tells you the force at which a thin open section, such as an angle or a channel, starts to twist along its length.
- **Call:**

```rust,ignore
pub fn torsional_load<T: Float>(
    e: T,
    g: T,
    j: T,
    cw: T,
    l_z: T,
    r0: T,
) -> Result<T, Error>
```

- **Inputs:**

  - `e` (`T`): Elastic modulus. Unit: stress (N/mm²). Limits: finite, above 0.
  - `g` (`T`): Shear modulus. Unit: stress (N/mm²). Limits: finite, above 0.
  - `j` (`T`): Torsion constant. Unit: length⁴ (mm⁴). Limits: finite, above 0.
  - `cw` (`T`): Warping constant. Unit: length⁶ (mm⁶). Limits: finite, 0 or more.
  - `l_z` (`T`): Effective length for twisting. Unit: length (mm). Limits: finite, above 0.
  - `r0` (`T`): Polar radius of gyration about the shear centre. Unit: length (mm). Limits: finite, above 0.

- **Result:** `T`, the force at which twisting starts (N).
- **Errors:** `Error::InvalidInput` when `cw` is below 0, when any other input is 0 or less, or when an input is not finite. Correct that input. `Error::NotFinite` when the result is too large.
- **Example:**

```rust
use ricemath_stability::{Error, torsional_load};

fn main() -> Result<(), Error> {
    let load = torsional_load(
        200_000.0_f64,
        77_000.0,
        2.0e5,
        5.0e9,
        3000.0,
        60.0,
    )?;
    println!("torsional load = {load:.1} N");
    Ok(())
}
```

```text
torsional load = 4582395.2 N
```

- **Method:** Adds the St. Venant twist stiffness of the section and its warping stiffness, then divides by the polar radius squared.

### `flexural_torsional_symmetric`

- **In plain words:** Tells you the buckling force of a column that bends and twists together, when the section has one line of symmetry.
- **Call:**

```rust,ignore
pub fn flexural_torsional_symmetric<T: Float>(
    py: T,
    pz: T,
    h: T,
) -> Result<T, Error>
```

- **Inputs:**

  - `py` (`T`): Euler force for bending. Unit: force (N). Limits: finite, above 0.
  - `pz` (`T`): Force for pure twisting. Unit: force (N). Limits: finite, above 0.
  - `h` (`T`): Shape factor, `1 - y0²/r0²`. Unit: none. Limits: above 0, at most 1.

- **Result:** `T`, the smaller force at which bending and twisting buckle together (N).
- **Errors:** `Error::InvalidInput` when `py`, `pz` or `h` is 0 or less, when `h` is above 1, or when an input is not finite. Correct that input. `Error::NotFinite` when the result is too large.
- **Example:**

```rust
use ricemath_stability::{Error, flexural_torsional_symmetric};

fn main() -> Result<(), Error> {
    let load = flexural_torsional_symmetric(1.0e6_f64, 1.5e6, 0.8)?;
    println!("coupled load = {load:.1} N");
    Ok(())
}
```

```text
coupled load = 809900.3 N
```

- **Method:** Solves a quadratic equation and takes the smaller root.

### `flexural_torsional_load`

- **In plain words:** Tells you the buckling force of a column that bends and twists together, when the section has no line of symmetry.
- **Call:**

```rust,ignore
pub fn flexural_torsional_load<T: Float>(
    px: T,
    py: T,
    pz: T,
    x0: T,
    y0: T,
    r0: T,
) -> Result<T, Error>
```

- **Inputs:**

  - `px` (`T`): Euler force about the first axis. Unit: force (N). Limits: finite, above 0.
  - `py` (`T`): Euler force about the second axis. Unit: force (N). Limits: finite, above 0.
  - `pz` (`T`): Force for pure twisting. Unit: force (N). Limits: finite, above 0.
  - `x0` (`T`): Shear centre offset in the first direction, from the centroid. Unit: length (mm). Limits: finite; it can be negative.
  - `y0` (`T`): Shear centre offset in the second direction, from the centroid. Unit: length (mm). Limits: finite; it can be negative.
  - `r0` (`T`): Polar radius about the shear centre. Unit: length (mm). Limits: finite, above 0; `r0²` must be above `x0² + y0²`.

- **Result:** `T`, the smallest force at which bending and twisting buckle together (N).
- **Errors:** `Error::InvalidInput` when a force or `r0` is 0 or less, when an offset is not finite, or when the offsets are too large for `r0`. Correct that input. `Error::NotConverged { steps }` when the root search fails. `Error::NotFinite` when the result is too large.
- **Example:**

```rust
use ricemath_stability::{Error, flexural_torsional_load};

fn main() -> Result<(), Error> {
    let load = flexural_torsional_load(
        1.0e6_f64,
        1.2e6,
        1.5e6,
        20.0,
        30.0,
        80.0,
    )?;
    println!("coupled load = {load:.1} N");
    Ok(())
}
```

```text
coupled load = 860681.1 N
```

- **Method:** Finds the lowest root of the coupled cubic equation by a root search.

### `ltb_moment`

- **In plain words:** Tells you the bending moment at which a deep, narrow beam twists and falls sideways. You need it when a beam has no side support along its span.
- **Call:**

```rust,ignore
pub fn ltb_moment<T: Float>(
    e: T,
    g: T,
    iy: T,
    j: T,
    cw: T,
    l: T,
    k: T,
    kw: T,
) -> Result<T, Error>
```

- **Inputs:**

  - `e` (`T`): Elastic modulus. Unit: stress (N/mm²). Limits: finite, above 0.
  - `g` (`T`): Shear modulus. Unit: stress (N/mm²). Limits: finite, above 0.
  - `iy` (`T`): Second moment of area about the weak axis. Unit: length⁴ (mm⁴). Limits: finite, above 0.
  - `j` (`T`): Torsion constant. Unit: length⁴ (mm⁴). Limits: finite, above 0.
  - `cw` (`T`): Warping constant. Unit: length⁶ (mm⁶). Limits: finite, 0 or more.
  - `l` (`T`): Span between side supports. Unit: length (mm). Limits: finite, above 0.
  - `k` (`T`): Effective length factor for sideways bending. Unit: none. Limits: finite, above 0.
  - `kw` (`T`): Effective length factor for warping. Unit: none. Limits: finite, above 0.

- **Result:** `T`, the critical moment (N·mm).
- **Errors:** `Error::InvalidInput` when `cw` is below 0, when any other input is 0 or less, or when an input is not finite. Correct that input. `Error::NotFinite` when the result is too large.
- **Example:**

```rust
use ricemath_stability::{Error, ltb_moment};

fn main() -> Result<(), Error> {
    let moment = ltb_moment(
        200_000.0_f64,
        77_000.0,
        2.0e6,
        1.0e5,
        1.0e11,
        4000.0,
        1.0,
        1.0,
    )?;
    println!("critical moment = {moment:.1} N·mm");
    Ok(())
}
```

```text
critical moment = 70313106.5 N·mm
```

- **Method:** The elastic formula for a beam with equal end moments, with one term for twisting and one for warping.

### `ltb_length`

- **In plain words:** Tells you how long a beam may span between side supports before a given moment makes it fall sideways. It is the reverse of `ltb_moment` with both factors at 1.
- **Call:**

```rust,ignore
pub fn ltb_length<T: Float>(
    e: T,
    g: T,
    iy: T,
    j: T,
    cw: T,
    m: T,
) -> Result<T, Error>
```

- **Inputs:**

  - `e` (`T`): Elastic modulus. Unit: stress (N/mm²). Limits: finite, above 0.
  - `g` (`T`): Shear modulus. Unit: stress (N/mm²). Limits: finite, above 0.
  - `iy` (`T`): Second moment of area about the weak axis. Unit: length⁴ (mm⁴). Limits: finite, above 0.
  - `j` (`T`): Torsion constant. Unit: length⁴ (mm⁴). Limits: finite, above 0.
  - `cw` (`T`): Warping constant. Unit: length⁶ (mm⁶). Limits: finite, 0 or more.
  - `m` (`T`): Target moment. Unit: force times length (N·mm). Limits: finite, above 0.

- **Result:** `T`, the span (mm).
- **Errors:** `Error::InvalidInput` when `cw` is below 0, when any other input is 0 or less, or when an input is not finite. Correct that input. `Error::NotFinite` when the result is too large.
- **Example:**

```rust
use ricemath_stability::{Error, ltb_length};

fn main() -> Result<(), Error> {
    let span = ltb_length(
        200_000.0_f64,
        77_000.0,
        2.0e6,
        1.0e5,
        1.0e11,
        2.0e8,
    )?;
    println!("span = {span:.1} mm");
    Ok(())
}
```

```text
span = 2193.2 mm
```

- **Method:** Solves the critical moment formula for the span.

### `plate_k_compression`

- **In plain words:** Tells you the buckling coefficient of a flat rectangular plate that is pushed along its length. Use it before `plate_critical_stress`.
- **Call:**

```rust,ignore
pub fn plate_k_compression<T: Float>(alpha: T) -> Result<[T; 2], Error>
```

- **Inputs:**

  - `alpha` (`T`): Length over width of the plate, `a/b`. Unit: none. Limits: finite, above 0; tested from 0.1 to 1000000.

- **Result:** `[T; 2]`, two numbers (no unit). The first is the coefficient `k`. The second is the number of half waves `m` of the buckled shape, as a float. One half wave is one bulge of the buckled plate.
- **Errors:** `Error::InvalidInput` when `alpha` is not finite or is 0 or less. Correct `alpha`. `Error::NotFinite` when `k` is too large.
- **Example:**

```rust
use ricemath_stability::{Error, plate_k_compression};

fn main() -> Result<(), Error> {
    let [k, m] = plate_k_compression(2.5_f64)?;
    println!("k = {k:.4}, half waves = {m}");
    Ok(())
}
```

```text
k = 4.1344, half waves = 3
```

- **Method:** Takes the lowest coefficient over the whole numbers of half waves, for a plate with simply supported edges.

### `plate_k_biaxial`

- **In plain words:** Tells you the buckling coefficient of a flat plate that is pushed along its length and also pushed or pulled across its width.
- **Call:**

```rust,ignore
pub fn plate_k_biaxial<T: Float>(
    alpha: T,
    phi: T,
) -> Result<[T; 2], Error>
```

- **Inputs:**

  - `alpha` (`T`): Length over width, `a/b`. Unit: none. Limits: finite, above 0; tested from 0.1 to 1000000.
  - `phi` (`T`): Cross stress over length stress, `sigma_y/sigma_x`. A negative value means a pull. Unit: none. Limits: finite, at most 2.

- **Result:** `[T; 2]`, two numbers (no unit): the coefficient `k`, and the number of half waves `m` (as a float). The plate has one transverse half wave.
- **Errors:** `Error::InvalidInput` when `alpha` is 0 or less, when `phi` is above 2, or when an input is not finite. Correct that input. `Error::NotFinite` when `k` is too large.
- **Example:**

```rust
use ricemath_stability::{Error, plate_k_biaxial};

fn main() -> Result<(), Error> {
    let [k, m] = plate_k_biaxial(2.5_f64, 0.5)?;
    println!("k = {k:.4}, half waves = {m}");
    Ok(())
}
```

```text
k = 2.0388, half waves = 1
```

- **Method:** Takes the lowest coefficient over the whole numbers of half waves, with the cross stress added.

### `plate_critical_stress`

- **In plain words:** Tells you the stress at which a flat plate starts to buckle, when you know its coefficient, material, thickness and width.
- **Call:**

```rust,ignore
pub fn plate_critical_stress<T: Float>(
    k: T,
    e: T,
    nu: T,
    t: T,
    b: T,
) -> Result<T, Error>
```

- **Inputs:**

  - `k` (`T`): Buckling coefficient. Unit: none. Limits: finite, above 0.
  - `e` (`T`): Elastic modulus. Unit: stress (N/mm²). Limits: finite, above 0.
  - `nu` (`T`): Poisson's ratio of the material: how much it gets thinner when you stretch it. Unit: none. Limits: finite, above -1, at most 0.5.
  - `t` (`T`): Plate thickness. Unit: length (mm). Limits: finite, above 0.
  - `b` (`T`): Plate width, same unit as `t`. Unit: length (mm). Limits: finite, above 0.

- **Result:** `T`, the critical stress, in the unit of `e`.
- **Errors:** `Error::InvalidInput` when `k`, `e`, `t` or `b` is 0 or less, when `nu` is outside its range, or when an input is not finite. Correct that input. `Error::NotFinite` when the result is too large.
- **Example:**

```rust
use ricemath_stability::{Error, plate_critical_stress};

fn main() -> Result<(), Error> {
    let stress = plate_critical_stress(
        4.0_f64,
        200_000.0,
        0.3,
        10.0,
        400.0,
    )?;
    println!("critical stress = {stress:.2} N/mm²");
    Ok(())
}
```

```text
critical stress = 451.90 N/mm²
```

- **Method:** The classic plate buckling formula: `k` times a stiffness term times thickness over width, squared.

### `amplification_uniform_load`

- **In plain words:** Tells you by how much a compression force makes the bending of a column grow, when the sideways load is spread along the column.
- **Call:**

```rust,ignore
pub fn amplification_uniform_load<T: Float>(p: T) -> Result<T, Error>
```

- **Inputs:**

  - `p` (`T`): Compression force over the Euler force of the column, `P/P_e`. Unit: none. Limits: finite, 0 or more, below 1.

- **Result:** `T`, the factor by which the bending grows (no unit).
- **Errors:** `Error::InvalidInput` when `p` is below 0, is 1 or more, or is not finite. Correct `p`. `Error::NotFinite` when the result is too large.
- **Example:**

```rust
use ricemath_stability::{Error, amplification_uniform_load};

fn main() -> Result<(), Error> {
    let factor = amplification_uniform_load(0.3_f64)?;
    println!("amplification = {factor:.4}");
    Ok(())
}
```

```text
amplification = 1.4411
```

- **Method:** A closed formula from the beam-column equation for pinned ends.

### `amplification_point_load`

- **In plain words:** Tells you by how much a compression force makes the bending of a column grow, when one sideways load acts at mid-span.
- **Call:**

```rust,ignore
pub fn amplification_point_load<T: Float>(p: T) -> Result<T, Error>
```

- **Inputs:**

  - `p` (`T`): Compression force over the Euler force, `P/P_e`. Unit: none. Limits: finite, 0 or more, below 1.

- **Result:** `T`, the factor by which the bending grows (no unit).
- **Errors:** `Error::InvalidInput` when `p` is below 0, is 1 or more, or is not finite. Correct `p`. `Error::NotFinite` when the result is too large.
- **Example:**

```rust
use ricemath_stability::{Error, amplification_point_load};

fn main() -> Result<(), Error> {
    let factor = amplification_point_load(0.3_f64)?;
    println!("amplification = {factor:.4}");
    Ok(())
}
```

```text
amplification = 1.3511
```

- **Method:** A closed formula from the beam-column equation for pinned ends.

### `amplification_end_moments`

- **In plain words:** Tells you by how much a compression force makes the bending of a column grow, when moments act at the two ends.
- **Call:**

```rust,ignore
pub fn amplification_end_moments<T: Float>(
    p: T,
    beta: T,
) -> Result<T, Error>
```

- **Inputs:**

  - `p` (`T`): Compression force over the Euler force, `P/P_e`. Unit: none. Limits: finite, 0 or more, below 1.
  - `beta` (`T`): Ratio of the two end moments, `M_A/M_B`. `abs(M_B)` is the larger magnitude. Unit: none. Limits: finite, from -1 to 1.

- **Result:** `T`, the factor by which the bending grows (no unit).
- **Errors:** `Error::InvalidInput` when `p` is below 0, is 1 or more, or is not finite, or when `beta` is outside -1 to 1 or is not finite. Correct that input. `Error::NotFinite` when the result is too large.
- **Example:**

```rust
use ricemath_stability::{Error, amplification_end_moments};

fn main() -> Result<(), Error> {
    let factor = amplification_end_moments(0.3_f64, 0.5)?;
    println!("amplification = {factor:.4}");
    Ok(())
}
```

```text
amplification = 1.1964
```

- **Method:** A closed formula from the beam-column equation for pinned ends.

## Errors

Every function returns `Result<value, Error>`. The `Error` enum has three kinds. It is non-exhaustive, so your `match` needs a fallback arm.

- `Error::InvalidInput { name, reason }`: an input is not finite, or it is outside its domain. `name` is the argument and `reason` says what is wrong. The checks run in argument order.
- `Error::NotFinite`: the inputs are valid, but the result is not finite in the selected type.
- `Error::NotConverged { steps }`: a root search failed in the stated number of steps. This applies to the inverse secant, alignment and coupled cubic calculations.

Inputs must be finite. Moduli, effective lengths and positive section properties must be greater than zero. The exceptions and ratio domains follow.

- `cw` and forward secant `ecc` can be zero. Inverse secant `ecc` must be positive.
- Johnson and Rankine slenderness can be zero. Euler and secant slenderness must be positive.
- Forward secant `sigma` must be nonnegative and below the Euler stress, also when `ecc = 0`.
- Alignment `ga` and `gb` must be positive and finite. Fixed and pinned ends are limits.
- Coupling requires `0 < h <= 1`, or `r0² > x0² + y0²`. Shear centre offsets can have either sign.
- Plate `alpha` and `k` must be positive, `phi <= 2`, and `-1 < nu <= 0.5`.
- The beam-column load ratio requires `0 <= p < 1`. The end-moment ratio requires `-1 <= beta <= 1`.

## Number types

Each function `name` takes `f64`. `name_f32` takes `f32` and rounds each input one time before calculation. `name_u` takes measured numbers. `name_ratio` takes integers and exact ratios. A ratio result is exact when the function uses only addition, subtraction, multiplication, division, and whole powers without cases; other ratio forms give the plain `f64` result. An integer that `f64` cannot hold is an error, not a rounded input. See `docs/number-forms.tsv` for the list.

For example, `euler_load(200_000.0_f64, 8.0, 4.0)` gives `986960.4401089358`; `euler_load_f32(200_000.0_f32, 8.0, 4.0)` gives about `986960.44`. `euler_load_u` takes measured inputs and gives a measured result. `euler_load_ratio(200_000_i64, 8_i64, 4_i64)` gives the same `f64` result because Euler's formula contains pi.

`VERSION` is the package version, as a string.

## Numbers with an uncertainty

If your inputs are measured numbers, give each one a value and a standard deviation. The call gives back the result with its own standard deviation. The plain call stays as it is.

```text
plain:      euler_load(200_000.0, 8.0, 4.0)?
uncertain:  euler_load_u(Measured::new(200_000.0, 20.0)?, Measured::new(8.0, 0.0008)?, Measured::new(4.0, 0.0004)?)?
result:     986960.4401089358 +/- 241.75494745796098
```

The `Measured`, `Warning`, `WarningKind`, `Uncertain`, `Unavailable` and `Field` types are shared by the ricemath libraries (they come from `ricemath_core::measured`, and `ricemath_stability::uncertain` exports them again), so a measured value goes from one ricemath library to another with no conversion. `Measured::new` gives the shared error type; the error of this library has `From` for it.

The value is the same as in the plain call. Read the [guide on numbers with an uncertainty](docs/guide/numbers-with-an-uncertainty.md) for warnings, unavailable outputs and linked inputs.

## Accuracy

The [validation report](https://github.com/ricemath/ricemath-stability/blob/main/docs/validation-report.json) records 656 `f64` test rows and 655 `f32` test rows. These include 72 and 76 error rows (inputs that must give an error).

What was compared:

- Most rows compare the result with the Python library mpmath. It calculates with 60 digits.
- Other rows check the mathematics in an independent way with mpmath.
- 580 `f64` rows and 576 `f32` rows also compare with numpy and scipy.
- Other rows test properties, such as inverses, limits and symmetry.

Each test row sets its own bound: `abs(result - reference) <= k * eps * scale`. Here `eps` is the smallest relative step of the number type. The `worst` value of the report is in units of `eps * scale`. It is not a relative error and it is not a count of decimal digits.

The largest value of `worst` is 4709 for `f64` and 4991 for `f32`. Both come from `secant_max_stress`. The largest value of most other functions is far smaller (the value for `euler_load` is below 2). Near critical loads, the conditioning of the problem can magnify an error. The report is evidence for the tested cases. It is not a guarantee of accuracy for all inputs.

## Sources

The methods are the standard formulas of the mechanics of elastic stability: Euler's column, the secant formula, Johnson's parabola, the Rankine-Gordon formula, the alignment chart equations of Julian and Lawrence, the twist equations of an open section, the buckling of a simply supported plate, and the beam-column equation. The code was written from the mathematics. Each relation was also checked in an independent way with mpmath.

The books and papers that name these methods are Timoshenko and Gere, *Theory of Elastic Stability*; Timoshenko and Woinowsky-Krieger, *Theory of Plates and Shells*; Young and Budynas, *Roark's Formulas for Stress and Strain*; Euler; J. B. Johnson; and Julian and Lawrence. The tests compare with mpmath, numpy and scipy (BSD-3-Clause). The authors called these packages for values. They did not read their source. No upstream code was ported. No design standard was used.

[PROVENANCE.md](https://github.com/ricemath/ricemath-stability/blob/main/PROVENANCE.md) gives the details: a table of each source, its licence and whether the authors read it. See also the [NOTICE](https://github.com/ricemath/ricemath-stability/blob/main/NOTICE) file.

## Release notes

The newest release is first. The [full CHANGELOG.md](https://github.com/ricemath/ricemath-stability/blob/main/CHANGELOG.md) has all notes.

### 0.1.2 (2026-12-14)

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- New batch functions `euler_load_batch`, `euler_stress_batch` and `euler_slenderness_batch` take slices and write a slice of results. Each lane has the same bits, or the same error, as the plain function. `batch_kernel` gives the name of the kernel and `batch_force_scalar` is a test hook. Slices of different lengths give the error `BatchError`.
- New feature `simd`, off by default. With it, the batch functions use AVX2 or NEON when the processor has it. The results are the same.
- No change to the other functions or their results.

### 0.1.1 (2026-12-08)

- `ricemath-stability` 0.1.1 on crates.io. It has the same functions as 0.1.0.

### 0.1.0 (2026-12-08)

First release of the crate on crates.io. Every function works for `f32` and `f64`:

- Euler column buckling: `euler_load`, `euler_stress`, `euler_slenderness`.
- Columns with an offset load: `secant_max_stress`, `secant_yield_stress`.
- Column stress by yield and slenderness: `johnson_transition`, `johnson_stress`, `rankine_stress`.
- Frame effective length: `k_braced`, `k_sway`.
- Twisting: `torsional_load`, `flexural_torsional_symmetric`, `flexural_torsional_load`.
- Beam sideways buckling: `ltb_moment`, `ltb_length`.
- Plate buckling: `plate_k_compression`, `plate_k_biaxial`, `plate_critical_stress`.
- Beam-columns: `amplification_uniform_load`, `amplification_point_load`, `amplification_end_moments`.
- A validation report gives the number of test rows and the largest error of each function, for `f64` and `f32`.

## Help

Ask a question or report a problem on the [issues page](https://github.com/ricemath/ricemath-stability/issues).

Licence: MIT OR Apache-2.0, as declared in [Cargo.toml](https://github.com/ricemath/ricemath-stability/blob/main/Cargo.toml).

## Technical notes

The [bibliography](https://github.com/ricemath/ricemath-stability/blob/main/docs/pages/bibliography.md) names the source of each function.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-stability/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-stability/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
