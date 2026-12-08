# pyrmathstability

`pyrmathstability` calculates elastic stability values for structural members in Python.
It gives column buckling loads and stresses, beam buckling moments and plate buckling stress.
It is for engineers and scientists.
It uses the Euler, secant, Johnson and Rankine-Gordon formulas in one consistent unit system.
The results are mechanics values, not design strengths, and contain no design-code factors.

## Install

```sh
pip install pyrmathstability
```

The package supports Python 3.11 or later.
Each wheel uses the stable ABI (`abi3`), so one wheel serves all these Python versions.
Wheels are built for these platforms:

- Linux x86_64 and Linux aarch64 (manylinux 2.28)
- macOS x86_64 and macOS arm64 (macOS 11.0 or later)
- Windows amd64

A wheel has no runtime dependency.
It contains the compiled module and the C library that the package calls.

Read the [install guide](https://github.com/ricemath/ricemath-stability/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-stability/blob/main/docs/python-wheels.md) and the [notes for Python users](https://github.com/ricemath/ricemath-stability/blob/main/docs/python-notes.md).

## Example

This example calculates the critical load of a pinned column.
Then it uses a braced alignment-chart factor to calculate the load for an effective length.
The units are N and mm: modulus in N/mm², second moment in mm⁴, length in mm.

```python
import pyrmathstability as rm

e = 200_000.0
i = 1.0e6
length = 3000.0
pinned = rm.euler_load(e, i, length)
k = rm.k_braced(1.0, 1.0)
braced = rm.euler_load(e, i, k * length)
print(f"pinned load: {pinned:.6g} N")
print(f"braced K: {k:.6g}")
print(f"braced load: {braced:.6g} N")
```

Output:

```text
pinned load: 219325 N
braced K: 0.774265
braced load: 365854 N
```

Use one consistent unit system. Angles are in radians.
Section properties and effective lengths are inputs that you supply.

## What you can calculate

Each function also has an `_f32` form, for example `euler_load_f32`.
The `_f32` form calculates in 32-bit floats.

- Euler column: `euler_load`, `euler_stress`, `euler_slenderness`, `euler_load_foundation`.
- Eccentric column (secant formula): `secant_max_stress`, `secant_yield_stress`,
  `secant_max_stress_unequal`, `secant_yield_stress_unequal`.
- Inelastic column: `johnson_transition`, `johnson_stress`, `rankine_stress`,
  `tangent_modulus`, `tangent_modulus_stress`.
- Effective length factor: `k_braced`, `k_sway`, `g_for_k_braced`, `g_for_k_sway`,
  `stepped_column_factor`.
- Torsional buckling: `torsional_load`, `flexural_torsional_symmetric`, `flexural_torsional_load`.
- Lateral-torsional beam buckling: `ltb_moment`, `ltb_length`, `ltb_moment_monosymmetric`.
- Plate buckling: `plate_k_compression`, `plate_k_biaxial`, `plate_k_compression_clamped`,
  `plate_k_compression_free_edge`, `plate_critical_stress`.
- Beam-column moment amplification: `amplification_uniform_load`, `amplification_point_load`,
  `amplification_end_moments`, `amplification_fixed_uniform_end`, `amplification_fixed_uniform_mid`,
  `amplification_fixed_point_load`.
- Beam-column deflection amplification: `deflection_amplification_uniform_load`,
  `deflection_amplification_point_load`, `deflection_amplification_fixed_uniform_load`,
  `deflection_amplification_fixed_point_load`.
- Frame members: `stability_functions` (the stability functions `s` and `c`).

Most functions return a `float`. Some functions return a record:
`plate_k_compression`, `plate_k_biaxial` and `plate_k_compression_clamped` return `PlateResult` (`k`, `m`);
`euler_load_foundation` returns `FoundationResult` (`load`, `mode`);
`stability_functions` returns `StabilityFunctions` (`s`, `c`).

## Errors and number types

Arguments are numbers (`float` or `int`). You can give them by position or by keyword.
Every scalar result is a Python `float`.
Functions without a suffix calculate in C `double` (64 bits).
Functions with the `_f32` suffix round the inputs to C `float` (32 bits).
They return the 32-bit result as an exact Python `float`.

A failed calculation raises a subclass of `StabilityError`:

- `InvalidInputError`: an input is not finite or is out of its domain. It is also a `ValueError`.
- `NotFiniteError`: the result is not finite. It is also an `ArithmeticError`.
- `NotConvergedError`: a root search failed. It is also an `ArithmeticError`. `found` holds the step count.
- `NullPointerError`: a required C output pointer is null.
- `PanicError`: the C boundary caught a panic.
- `UnknownError`: the error is not recognized.

`StabilityError` has the fields `status`, `kind`, `kind_name`, `position`, `name` and `reason`.
`LibraryNotFoundError` is an `OSError`. It tells you that the shared library is absent.
A wrong argument binding raises `TypeError` before the call.

## Accuracy

The [validation report](https://github.com/ricemath/ricemath-stability/blob/main/docs/validation-report.json)
records 656 `f64` rows and 655 `f32` rows, with 72 and 76 error rows.
The tests compare the results with mpmath at 60 digits and with numpy and scipy.
Each fixture sets its own bound `abs(result - oracle) <= k * eps * scale`.
Near critical loads, conditioning can magnify error.
The report is evidence for the tested cases, not a uniform accuracy guarantee.
The Python package gives the same result bits as the Rust core.
The [Python documentation](https://github.com/ricemath/ricemath-stability/blob/main/docs/python.md)
gives the full API.

## Rust core

The package calls the Rust crate
[`ricemath-stability`](https://crates.io/crates/ricemath-stability).
No Python formula changes a result.

## Licence

`MIT OR Apache-2.0`.
