# Numbers with an uncertainty

**Languages:** [Rust](https://github.com/ricemath/ricemath-stability/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-stability/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-stability/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-stability/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-stability/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-stability/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-stability/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-stability/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-stability/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-stability/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-stability/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-stability/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-stability/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-stability/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-stability/blob/main/docs/excel-xll.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-stability/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-stability/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-stability/blob/main/docs/pages/under-construction.md#vb)

Use this page when your inputs are measured numbers and you want to know how far the result can be wrong. Each input gets a value and a `std_dev`. The call gives back the result and its `std_dev`.

You do not need this page to use the library. Every function works with plain numbers, as the [README](../../README.md) shows.

## Without uncertainty nothing changes

The plain call keeps its signature, its types, its error messages and its result bits. It is not slower. It takes no new argument, and you install nothing more. A program that only uses plain calls does not need to know about uncertainty.

## When to use it

Use it when you know how well you measured each input. Typical cases are a modulus from a test report, a length from a tape, or a second moment of area from a section table. The result then comes with a `std_dev` that you can report with it.

## What std_dev means

`std_dev` is the standard deviation of one input: a small spread around the value you give. It has the unit of its input. For a temperature it is a difference. A `std_dev` of 0 means that the input is exact. If all inputs are exact, the result has a `std_dev` of 0.

The library gives the variance of the result as the sum over i and j of g[i] g[j] u[i] u[j] r[i][j]. Here g are the partial derivatives, u are the standard deviations, and r is the correlation matrix. Without a correlation matrix, the inputs count as independent.

A `std_dev` that is negative, infinite or NaN is an error that names `std_dev`. The value of the uncertain result has the same bits as the plain result.

## One example: Euler load of a column

The most used function is `euler_load`. The uncertain call takes one measured number (value, `std_dev`) for each input, in the order of the plain call.

**Rust**, plain call:

```rust
use ricemath_stability::euler_load;

let load = euler_load(200_000.0, 8.0, 4.0)?;
println!("{load}");
```

<!-- output: rust plain -->
```text
986960.4401089358
```

**Rust**, uncertain call. The `Measured`, `Warning`, `WarningKind`, `Uncertain`, `Unavailable` and `Field` types are shared by the ricemath libraries (they come from `ricemath_core::measured`, and `ricemath_stability::uncertain` exports them again), so a measured value goes from one ricemath library to another with no conversion. `Measured::new` gives the shared error type; the error of this library has `From` for it.

**Rust**, uncertain call:

```rust
use ricemath_stability::{euler::euler_load_u, uncertain::Measured};

let load = euler_load_u(
    Measured::new(200_000.0, 20.0)?,
    Measured::new(8.0, 0.0008)?,
    Measured::new(4.0, 0.0004)?,
)?;
println!("{} +/- {}", load.value, load.std_dev);
```

<!-- output: rust uncertain -->
```text
986960.4401089358 +/- 241.75494745796098
```

**Python**, plain call and uncertain call (`Measured` is a small type of your own, or a type from an uncertainty package, with `nominal` and `std_dev`):

```python
plain = rm.euler_load(200_000.0, 8.0, 4.0)
measured = rm.euler_load(Measured(200_000.0, 20.0), 8.0, 4.0)
print(plain)
print(measured.nominal, measured.std_dev)
```

```text
986960.4401089358
986960.4401089358 98.69604401089359
```

**Java**, plain call and uncertain call:

```java
double plain = Stability.eulerLoad(200000.0, 8.0, 4.0);
UncertainResult uncertain = Stability.eulerLoad(
    new Measured(200000.0, 20.0), new Measured(8.0, 0.0008), new Measured(4.0, 0.0004));
System.out.println(uncertain.value() + " +- " + uncertain.stdDev());
```

**C#**, plain call and uncertain call:

```csharp
double plain = Stability.EulerLoad(200000.0, 8.0, 4.0);
UncertainResult uncertain = Stability.EulerLoad(
    new Measured(200000.0, 20.0), new Measured(8.0, 0.0008), new Measured(4.0, 0.0004));
Console.WriteLine(uncertain.Value + " +/- " + uncertain.StdDev);
```

**Go**, **R**, **Ada**, **Fortran**, **COBOL**, **C**, **Excel**: the same change. Give a value and a `std_dev` for each input, in the order of the plain function. Go uses the suffix `U` (`EulerLoadU`), Excel and COBOL use the suffix `_U` or `_u`. See the page of your language for the exact call.

**JavaScript, Perl and MATLAB:** the inputs count as independent. These languages take no correlation matrix.

## Warnings

A warning `near_limit` means that the value plus or minus 2 standard deviations of an input leaves the range of that input. You still get the full result, and the warning names the input. A warning is not a failure. A value that is itself outside the range is an error, as in the plain call.

In Rust the warning is in the field `warning` of the result, and printing the result shows it:

```rust
let load = euler_load_u(
    Measured::new(200_000.0, 20.0)?,
    Measured::new(8.0, 0.0008)?,
    Measured::new(4.0, 2.0)?,
)?;
println!("{load}");
```

<!-- output: rust warning -->
```text
986960.4401089358 +/- 986960.4499785402 (warning: near_limit: l_eff)
```

In Python the warning is `NearLimitWarning`. In Java, `warnings()` holds the text `near_limit` and the input. In C#, `Warnings` holds `near_limit: ` and the name of the input, and `ToString` shows it. In the other languages, the result holds the same text in its own way.

Near a corner, where the formula changes but the result stays nearly the same on both sides, the larger `std_dev` is given, together with the warning.

## An output that is unavailable

Near a jump, where the result is different on the two sides of a seam, a `std_dev` would be wrong. The library does not give it. That output is unavailable, and the reason tells you why. The other outputs of the same call are normal. A function with only one output gives an error instead.

What to do: move the nominal value away from the seam, or make the `std_dev` of the input smaller, and call again.

## Correlated inputs

When two inputs are linked (for example two lengths from the same tape), give the correlation matrix. It has one row and one column for each input and a 1 on the diagonal. Without it, the inputs count as independent, and the result can be too small or too large for linked inputs. The propagate calls (`euler_load_propagate` in Rust) take this matrix and give the full gradient.

## The method is first order

The library uses the slope of the function at the nominal point. This is exact for a straight line and good when the `std_dev` is small against the scale of the function. For a large `std_dev` the true spread can differ. A warning near a limit tells you where this matters most.

## Related

[Function reference](../pages/functions.md) · [Guide index](index.md) · [README](../../README.md).

## Release notes

New page: numbers with an uncertainty.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-stability/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-stability/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
