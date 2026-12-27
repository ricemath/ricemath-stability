# ricemathstability

**Languages:** [Rust](https://github.com/ricemath/ricemath-stability/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-stability/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-stability/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-stability/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-stability/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-stability/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-stability/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-stability/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-stability/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-stability/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-stability/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-stability/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-stability/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-stability/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-stability/blob/main/docs/excel-xll.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-stability/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-stability/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-stability/blob/main/docs/pages/under-construction.md#vb)

ricemath-stability is a library of small calculations for slim parts that can bend, twist or buckle. Buckling means that a part under push suddenly bends away, even when the material is still strong. This R package gives you the numbers that engineers need for columns, beams, frames and thin plates.

## Install

You need R, a C compiler (for example gcc) and Rust with cargo. Run these shell commands in order, from the first to the last, in a fresh clone. The package is built from the folder `r/`, and it needs no variable of its own: `r/src/Makevars` finds the C header by a path relative to the repository root, so run `R CMD INSTALL r` from the root of the clone.

```sh
git clone https://github.com/ricemath/ricemath-stability.git
cd ricemath-stability
cargo build --release --manifest-path capi/Cargo.toml
R CMD INSTALL r
export RICEMATH_STABILITY_LIB="$PWD/target/release/libricemath_stability_capi.so"
```

The first build makes the C library. `R CMD INSTALL r` installs the R package. The last line tells R where the C library is.

Then load the package. It calls the C library of this project, so set `RICEMATH_STABILITY_LIB` to the path of that library, or call `stability_load(path)`:

```r
library(ricemathstability)
stability_load(Sys.getenv("RICEMATH_STABILITY_LIB"))
```

## Quick start

This call gives the critical load of a pinned column. The units are N and mm.

```r
library(ricemathstability)
euler_load(200000, 8, 4)
```

Output:

```text
[1] 986960.4
```

Each function also has an `_f32` form, for example `euler_load_f32`. It calculates in 32-bit floats.
A function with two results returns a list: `k` and `m` for the plate and foundation functions.
A bad input raises a condition of the class `ricemath_stability_error`. It has the fields `status`, `field` and `reason`.

## Functions

### `amplification_end_moments`

- **In plain words:** Tells you by how much a compression force makes the bending of a column grow, when moments act at the two ends.
- **Call:** `amplification_end_moments(p, beta)`. The `_f32` form `amplification_end_moments_f32` has the same arguments.

### `amplification_point_load`

- **In plain words:** Tells you by how much a compression force makes the bending of a column grow, when one sideways load acts at mid-span.
- **Call:** `amplification_point_load(p)`. The `_f32` form `amplification_point_load_f32` has the same arguments.

### `amplification_uniform_load`

- **In plain words:** Tells you by how much a compression force makes the bending of a column grow, when the sideways load is spread along the column.
- **Call:** `amplification_uniform_load(p)`. The `_f32` form `amplification_uniform_load_f32` has the same arguments.

### `euler_load`

- **In plain words:** Tells you the force at which a long, thin, straight column starts to bend sideways. You need it when you check that a column is not too slim for its load.
- **Call:** `euler_load(e, i, l_eff)`. The `_f32` form `euler_load_f32` has the same arguments.

### `euler_slenderness`

- **In plain words:** Tells you how slim a column may be before a given stress makes it bend sideways. It is the reverse of `euler_stress`.
- **Call:** `euler_slenderness(e, stress)`. The `_f32` form `euler_slenderness_f32` has the same arguments.

### `euler_stress`

- **In plain words:** Tells you the stress at which a column of a given slenderness starts to bend sideways. Use it when you know the slenderness and not the section.
- **Call:** `euler_stress(e, slenderness)`. The `_f32` form `euler_stress_f32` has the same arguments.

### `flexural_torsional_load`

- **In plain words:** Tells you the buckling force of a column that bends and twists together, when the section has no line of symmetry.
- **Call:** `flexural_torsional_load(px, py, pz, x0, y0, r0)`. The `_f32` form `flexural_torsional_load_f32` has the same arguments.

### `flexural_torsional_symmetric`

- **In plain words:** Tells you the buckling force of a column that bends and twists together, when the section has one line of symmetry.
- **Call:** `flexural_torsional_symmetric(py, pz, h)`. The `_f32` form `flexural_torsional_symmetric_f32` has the same arguments.

### `johnson_stress`

- **In plain words:** Tells you the failure stress of a column of a given slenderness, for short and long columns with one rule. Use it when a column may yield before it bends.
- **Call:** `johnson_stress(yield_stress, e, slenderness)`. The `_f32` form `johnson_stress_f32` has the same arguments.

### `johnson_transition`

- **In plain words:** Tells you the slenderness where two column rules meet. Below it the column fails by yielding. Above it the column bends sideways.
- **Call:** `johnson_transition(yield_stress, e)`. The `_f32` form `johnson_transition_f32` has the same arguments.

### `k_braced`

- **In plain words:** Tells you how long a column behaves, as a share of its real length, when the frame cannot sway. Use the answer with `euler_load`.
- **Call:** `k_braced(ga, gb)`. The `_f32` form `k_braced_f32` has the same arguments.

### `k_sway`

- **In plain words:** Tells you how long a column behaves, as a share of its real length, when the frame can sway. The answer is more than 1.
- **Call:** `k_sway(ga, gb)`. The `_f32` form `k_sway_f32` has the same arguments.

### `ltb_length`

- **In plain words:** Tells you how long a beam may span between side supports before a given moment makes it fall sideways. It is the reverse of `ltb_moment` with both factors at 1.
- **Call:** `ltb_length(e, g, iy, j, cw, m)`. The `_f32` form `ltb_length_f32` has the same arguments.

### `ltb_moment`

- **In plain words:** Tells you the bending moment at which a deep, narrow beam twists and falls sideways. You need it when a beam has no side support along its span.
- **Call:** `ltb_moment(e, g, iy, j, cw, l, k, kw)`. The `_f32` form `ltb_moment_f32` has the same arguments.

### `plate_critical_stress`

- **In plain words:** Tells you the stress at which a flat plate starts to buckle, when you know its coefficient, material, thickness and width.
- **Call:** `plate_critical_stress(k, e, nu, t, b)`. The `_f32` form `plate_critical_stress_f32` has the same arguments.

### `plate_k_biaxial`

- **In plain words:** Tells you the buckling coefficient of a flat plate that is pushed along its length and also pushed or pulled across its width.
- **Call:** `plate_k_biaxial(alpha, phi)`. The `_f32` form `plate_k_biaxial_f32` has the same arguments.

### `plate_k_compression`

- **In plain words:** Tells you the buckling coefficient of a flat rectangular plate that is pushed along its length. Use it before `plate_critical_stress`.
- **Call:** `plate_k_compression(alpha)`. The `_f32` form `plate_k_compression_f32` has the same arguments.

### `rankine_stress`

- **In plain words:** Tells you the failure stress of a column by a second rule. This rule blends yielding and sideways bending in one smooth curve.
- **Call:** `rankine_stress(yield_stress, e, slenderness)`. The `_f32` form `rankine_stress_f32` has the same arguments.

### `secant_max_stress`

- **In plain words:** Tells you the largest stress in a column when the load does not push exactly on the centre line. Use it to see how much a small offset adds to the stress.
- **Call:** `secant_max_stress(sigma, e, slenderness, ecc)`. The `_f32` form `secant_max_stress_f32` has the same arguments.

### `secant_yield_stress`

- **In plain words:** Tells you the average stress at which an offset column first starts to yield (the material starts to deform for good). It is the reverse of `secant_max_stress`.
- **Call:** `secant_yield_stress(yield_stress, e, slenderness, ecc)`. The `_f32` form `secant_yield_stress_f32` has the same arguments.

### `torsional_load`

- **In plain words:** Tells you the force at which a thin open section, such as an angle or a channel, starts to twist along its length.
- **Call:** `torsional_load(e, g, j, cw, l_z, r0)`. The `_f32` form `torsional_load_f32` has the same arguments.

Not in this language: batch_force_scalar, batch_kernel, euler_load_batch, euler_slenderness_batch, euler_stress_batch

## Measured inputs

The [guide on numbers with an uncertainty](https://github.com/ricemath/ricemath-stability/blob/main/docs/guide/numbers-with-an-uncertainty.md) shows the plain call and the uncertain call side by side. The plain call does not change.

An uncertain number is an S3 object. The package finds it by its class and the accessor methods `nominal(x)` and `std_dev(x)`, which the class supplies. Arguments may be plain numbers or uncertain objects in any position. The result of each output is `value + sum of g[i] * (x[i] - nominal(x[i]))`, computed with the operators of the caller's class, where `g` is the gradient from the C `_propagate` function. If the class has a method `covariance(x, y)`, the package passes the correlation to `_propagate`. Plain calls do not change: a call with plain numbers takes the same path as before.

The plain call and the uncertain call side by side (`lin` is a small class of the caller):

```r
library(ricemathstability)
lin <- function(nominal, std_dev) structure(list(nominal = nominal, std_dev = std_dev), class = "lin")
nominal.lin <- function(x) x$nominal
std_dev.lin <- function(x) x$std_dev
Ops.lin <- function(e1, e2) {
  if (.Generic == "-") return(lin(e1$nominal - e2, e1$std_dev))
  if (.Generic == "+") return(if (is.numeric(e1)) lin(e1 + e2$nominal, e2$std_dev) else lin(e1$nominal + e2$nominal, e1$std_dev))
  lin(e1 * e2$nominal, abs(e1) * e2$std_dev)
}

plain <- euler_load(200000, 8, 4)
measured <- euler_load(lin(200000, 20), 8, 4)
print(plain)
print(c(measured$nominal, measured$std_dev))
```

Output:

```text
[1] 986960.4
[1] 986960.44011     98.69604
```

`measured$nominal` has the same bits as `plain`. An input near a limit or a corner gives a warning of the class `ricemath_stability_near_limit` that names the input. An output with a jump is `NA` in a paired result, and the `unavailable` element gives the reason. A bad `std_dev` or nominal value raises `ricemath_stability_error`, which names `std_dev` or the input. A vector or list that holds uncertain values is also an error.

## Release notes

Newest first. The [full change log](https://github.com/ricemath/ricemath-stability/blob/main/CHANGELOG.md) has all details.

- 0.1.2 (2026-12-24): the functions accept uncertain S3 objects mixed with plain numbers. No change for plain numbers.
- 0.1.1 (2026-12-11): first version of the R package.

## Help

If you find a mistake or have a question, open an issue on the [issues page](https://github.com/ricemath/ricemath-stability/issues).


---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-stability/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-stability/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
