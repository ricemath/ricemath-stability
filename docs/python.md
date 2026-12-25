# Python

## Install

Install the platform wheel from PyPI:

```sh
pip install pyrmathstability
```

The wheel supports Python 3.11 or later. It uses the stable ABI `abi3`.
Wheels are built for Linux x86_64 and aarch64 (manylinux 2.28), macOS x86_64 and arm64
(macOS 11.0 or later), and Windows amd64. A wheel has no runtime dependency.

Then use `import pyrmathstability`. The wheel uses the compiled module
`pyrmathstability._native_pyo3` (pyo3), so `pyrmathstability.BACKEND` is `"pyo3"`.
The wheel also holds the ctypes layer and the C library in its `_lib/` folder.
The package uses them only when the compiled module does not import.

### Build from source

maturin builds the wheel from `python/pyproject.toml`. Install Cargo and maturin.
Build the C library first. Copy it and the licence files of the repository root into
`python/`, as `tools/gate.sh` does:

```sh
cargo build --offline --locked --release -p ricemath-stability-capi
mkdir -p python/pyrmathstability/_lib
cp target/release/libricemath_stability_capi.so python/pyrmathstability/_lib/
cp LICENSE-MIT LICENSE-APACHE NOTICE python/
(cd python && maturin build --release --offline --out ../target/wheels)
```

## Status

`python/pyrmathstability/` is a Python package over the shared C library. It is distributed
as platform wheels named `pyrmathstability`. The runtime uses only the Python standard library.
Results are elastic values of mechanics; use a consistent unit system and radians.
See the [function index](../README.md#find-a-function) and the
[C library documentation](c-api.md) for input domains and ABI details.

## Why ctypes

`ctypes` calls the existing shared library without a Python extension build or a
second implementation of the formulas. The package declares the C argument and
return types and copies each call's results and error details into Python objects.

## Call overhead: ctypes and pyo3

Both paths compute the same bits; only the cost of one call from Python differs. The ctypes
layer binds the arguments to the signature, converts each one to a C double, calls the C
library and reads an error record back. The pyo3 module converts the arguments in Rust and calls
the core library directly. One measurement (2026-12-07, x86_64 Linux, CPython 3.14, release
build, `timeit` best of 5 runs of 200 000 calls of `euler_load(2.0e11, 8.0e-6, 3.0)`):

| Path | Time per call |
| --- | --- |
| ctypes layer | about 6.6 µs |
| pyo3 module | about 0.20 µs |

The compiled module is about 30 times faster per call. The numbers are the call overhead, not
the time of the formula, and they change with the machine.

## Setup

Run from the repository root with Python 3.10 or later and Cargo installed:

```sh
cargo build --offline --locked -j 2 --release -p ricemath-stability-capi
PYTHONPATH=python python3 python/examples/example.py
```

The default library is under `target/release/`: `libricemath_stability_capi.so` on
Linux, `libricemath_stability_capi.dylib` on macOS, or
`ricemath_stability_capi.dll` on Windows. Set `PYTHONPATH` to the absolute path of
`python/` when running outside the repository. To select a different shared library,
set `RICEMATH_STABILITY_LIB` to its path before importing the package, for example:

```sh
PYTHONPATH=python RICEMATH_STABILITY_LIB="$PWD/target/release/libricemath_stability_capi.so" python3 python/examples/example.py
```

An explicit missing path raises `LibraryNotFoundError`; it does not fall back to
the default. Without `RICEMATH_STABILITY_LIB`, the package loads `_lib/` of an
installed wheel, then the default under `target/release/`. Loading happens on import.
`pyrmathstability.__version__` reports the loaded C library's version.
`pyrmathstability.BACKEND` is `"pyo3"` when the package uses the pyo3 module, else `"ctypes"`.

## API

Import with `import pyrmathstability as rm`. Arguments follow the C inputs in
order, accept positional or keyword calls, and omit output pointers and `detail`.
Every scalar result is a Python `float`. Names ending in `_f32` round inputs to C
`float` and return the f32 result as an exactly representable Python `float`.
Names without that suffix use C `double` for inputs and outputs.

The tables name every export in `__all__`. The immutable result records have
floating-point fields, including the mode and half-wave count.

| Python type | C outputs | Fields |
|---|---|---|
| `FoundationResult` | `out_k`, `out_m` | `load`, `mode` |
| `PlateResult` | `out_k`, `out_m` | `k`, `m` |
| `StabilityFunctions` | `out_k`, `out_m` | `s`, `c` |
| `UncertainFoundationResult` | `out_value` | `load`, `mode`, `unavailable` |
| `UncertainPlateResult` | `out_value` | `k`, `m`, `unavailable` |
| `UncertainStabilityFunctions` | `out_value` | `s`, `c`, `unavailable` |
| `NearLimitWarning` | `out_note` | warning class |

The generated C header uses `out_k` and `out_m` for all paired outputs; Python
gives them the result-specific field names above.

All calculation functions below raise a `StabilityError` subclass on a nonzero
C status. Incorrect Python argument binding raises `TypeError` before the call.

| Python exception | C kind | Meaning |
|---|---|---|
| `StabilityError` | Any nonzero status | Base for C failures |
| `InvalidInputError` | `invalid_input` (1) | Also a `ValueError` |
| `NotFiniteError` | `not_finite` (2) | Also an `ArithmeticError` |
| `NotConvergedError` | `not_converged` (3) | Also an `ArithmeticError` |
| `NullPointerError` | `null_pointer` (4) | Required C output pointer is null |
| `PanicError` | `panic` (5) | C boundary caught an unwinding panic |
| `UnknownError` | `unknown_error` (6), or unknown kind | Unrecognized error |
| `LibraryNotFoundError` | No C call | An `OSError` for an absent shared library |

`StabilityError` fields are `status` (the complete C code), `kind`, `kind_name`,
`position` (zero-based C argument position, or `None`), `name` (the core field
name), and `reason`. Text fields can be empty. The optional numeric attributes
`expected`, `found`, `index`, `expected_value`, and `found_value` exist only when
the corresponding C detail-mask bit is set. `NotConvergedError.found` holds the
step count. Values and strings are copied; they do not refer to a shared last error.

| Python function | C function | Result |
|---|---|---|
| `euler_load` | `rm_stability_euler_load` | `float` |
| `euler_load_f32` | `rm_stability_euler_load_f32` | `float` |
| `euler_stress` | `rm_stability_euler_stress` | `float` |
| `euler_stress_f32` | `rm_stability_euler_stress_f32` | `float` |
| `euler_slenderness` | `rm_stability_euler_slenderness` | `float` |
| `euler_slenderness_f32` | `rm_stability_euler_slenderness_f32` | `float` |
| `secant_max_stress` | `rm_stability_secant_max_stress` | `float` |
| `secant_max_stress_f32` | `rm_stability_secant_max_stress_f32` | `float` |
| `secant_yield_stress` | `rm_stability_secant_yield_stress` | `float` |
| `secant_yield_stress_f32` | `rm_stability_secant_yield_stress_f32` | `float` |
| `johnson_transition` | `rm_stability_johnson_transition` | `float` |
| `johnson_transition_f32` | `rm_stability_johnson_transition_f32` | `float` |
| `johnson_stress` | `rm_stability_johnson_stress` | `float` |
| `johnson_stress_f32` | `rm_stability_johnson_stress_f32` | `float` |
| `rankine_stress` | `rm_stability_rankine_stress` | `float` |
| `rankine_stress_f32` | `rm_stability_rankine_stress_f32` | `float` |
| `k_braced` | `rm_stability_k_braced` | `float` |
| `k_braced_f32` | `rm_stability_k_braced_f32` | `float` |
| `k_sway` | `rm_stability_k_sway` | `float` |
| `k_sway_f32` | `rm_stability_k_sway_f32` | `float` |
| `torsional_load` | `rm_stability_torsional_load` | `float` |
| `torsional_load_f32` | `rm_stability_torsional_load_f32` | `float` |
| `flexural_torsional_symmetric` | `rm_stability_flexural_torsional_symmetric` | `float` |
| `flexural_torsional_symmetric_f32` | `rm_stability_flexural_torsional_symmetric_f32` | `float` |
| `flexural_torsional_load` | `rm_stability_flexural_torsional_load` | `float` |
| `flexural_torsional_load_f32` | `rm_stability_flexural_torsional_load_f32` | `float` |
| `ltb_moment` | `rm_stability_ltb_moment` | `float` |
| `ltb_moment_f32` | `rm_stability_ltb_moment_f32` | `float` |
| `ltb_length` | `rm_stability_ltb_length` | `float` |
| `ltb_length_f32` | `rm_stability_ltb_length_f32` | `float` |
| `plate_k_compression` | `rm_stability_plate_k_compression` | `PlateResult` |
| `plate_k_compression_f32` | `rm_stability_plate_k_compression_f32` | `PlateResult` |
| `plate_k_biaxial` | `rm_stability_plate_k_biaxial` | `PlateResult` |
| `plate_k_biaxial_f32` | `rm_stability_plate_k_biaxial_f32` | `PlateResult` |
| `plate_critical_stress` | `rm_stability_plate_critical_stress` | `float` |
| `plate_critical_stress_f32` | `rm_stability_plate_critical_stress_f32` | `float` |
| `amplification_uniform_load` | `rm_stability_amplification_uniform_load` | `float` |
| `amplification_uniform_load_f32` | `rm_stability_amplification_uniform_load_f32` | `float` |
| `amplification_point_load` | `rm_stability_amplification_point_load` | `float` |
| `amplification_point_load_f32` | `rm_stability_amplification_point_load_f32` | `float` |
| `amplification_end_moments` | `rm_stability_amplification_end_moments` | `float` |
| `amplification_end_moments_f32` | `rm_stability_amplification_end_moments_f32` | `float` |
| `stepped_column_factor` | `rm_stability_stepped_column_factor` | `float` |
| `stepped_column_factor_f32` | `rm_stability_stepped_column_factor_f32` | `float` |
| `euler_load_foundation` | `rm_stability_euler_load_foundation` | `FoundationResult` |
| `euler_load_foundation_f32` | `rm_stability_euler_load_foundation_f32` | `FoundationResult` |
| `secant_max_stress_unequal` | `rm_stability_secant_max_stress_unequal` | `float` |
| `secant_max_stress_unequal_f32` | `rm_stability_secant_max_stress_unequal_f32` | `float` |
| `secant_yield_stress_unequal` | `rm_stability_secant_yield_stress_unequal` | `float` |
| `secant_yield_stress_unequal_f32` | `rm_stability_secant_yield_stress_unequal_f32` | `float` |
| `g_for_k_braced` | `rm_stability_g_for_k_braced` | `float` |
| `g_for_k_braced_f32` | `rm_stability_g_for_k_braced_f32` | `float` |
| `g_for_k_sway` | `rm_stability_g_for_k_sway` | `float` |
| `g_for_k_sway_f32` | `rm_stability_g_for_k_sway_f32` | `float` |
| `stability_functions` | `rm_stability_stability_functions` | `StabilityFunctions` |
| `stability_functions_f32` | `rm_stability_stability_functions_f32` | `StabilityFunctions` |
| `amplification_fixed_uniform_end` | `rm_stability_amplification_fixed_uniform_end` | `float` |
| `amplification_fixed_uniform_end_f32` | `rm_stability_amplification_fixed_uniform_end_f32` | `float` |
| `amplification_fixed_uniform_mid` | `rm_stability_amplification_fixed_uniform_mid` | `float` |
| `amplification_fixed_uniform_mid_f32` | `rm_stability_amplification_fixed_uniform_mid_f32` | `float` |
| `amplification_fixed_point_load` | `rm_stability_amplification_fixed_point_load` | `float` |
| `amplification_fixed_point_load_f32` | `rm_stability_amplification_fixed_point_load_f32` | `float` |
| `deflection_amplification_uniform_load` | `rm_stability_deflection_amplification_uniform_load` | `float` |
| `deflection_amplification_uniform_load_f32` | `rm_stability_deflection_amplification_uniform_load_f32` | `float` |
| `deflection_amplification_point_load` | `rm_stability_deflection_amplification_point_load` | `float` |
| `deflection_amplification_point_load_f32` | `rm_stability_deflection_amplification_point_load_f32` | `float` |
| `deflection_amplification_fixed_uniform_load` | `rm_stability_deflection_amplification_fixed_uniform_load` | `float` |
| `deflection_amplification_fixed_uniform_load_f32` | `rm_stability_deflection_amplification_fixed_uniform_load_f32` | `float` |
| `deflection_amplification_fixed_point_load` | `rm_stability_deflection_amplification_fixed_point_load` | `float` |
| `deflection_amplification_fixed_point_load_f32` | `rm_stability_deflection_amplification_fixed_point_load_f32` | `float` |
| `tangent_modulus` | `rm_stability_tangent_modulus` | `float` |
| `tangent_modulus_f32` | `rm_stability_tangent_modulus_f32` | `float` |
| `tangent_modulus_stress` | `rm_stability_tangent_modulus_stress` | `float` |
| `tangent_modulus_stress_f32` | `rm_stability_tangent_modulus_stress_f32` | `float` |
| `ltb_moment_monosymmetric` | `rm_stability_ltb_moment_monosymmetric` | `float` |
| `ltb_moment_monosymmetric_f32` | `rm_stability_ltb_moment_monosymmetric_f32` | `float` |
| `plate_k_compression_clamped` | `rm_stability_plate_k_compression_clamped` | `PlateResult` |
| `plate_k_compression_clamped_f32` | `rm_stability_plate_k_compression_clamped_f32` | `PlateResult` |
| `plate_k_compression_free_edge` | `rm_stability_plate_k_compression_free_edge` | `float` |
| `plate_k_compression_free_edge_f32` | `rm_stability_plate_k_compression_free_edge_f32` | `float` |

## Threads

Calls may run concurrently from any Python thread. The C library has no state,
and every wrapper call creates its own output storage and error-detail struct.
`ctypes.CDLL` releases the Python interpreter lock during each native call.
The thread test uses eight workers to run every native reference call four times,
including both precisions, paired results, and errors. It compares result bits
and exception classes, statuses, and names with serial calls within 20 seconds.

## Equal bits

The package delegates calculations to the same Rust core as C. No Python formula
or intermediate rounding changes a result. f32 results are widened exactly to
Python floats. Native fixture replay compares all result bits, including signed
zero, and checks C statuses and field names for errors. This establishes equality
with the native core in the selected precision, rather than equality between f32
and f64 calculations. The core routes transcendental operations through `libm`.

## Measured inputs

A measured number is any object with a real `nominal` and a real `std_dev` attribute,
for example a number type from an uncertainty package. Plain calls do not change: the
plain call is tried first, and only a call that fails for a measured argument takes this path.
Arguments may be plain numbers or measured objects in any position. The result of each output
is `value + sum of g[i] * (x[i] - x[i].nominal)`, computed with the arithmetic of the caller's
type, where `g` is the gradient from the C `_propagate` function. If a measured object has a
method `covariance(other)`, the binding passes the correlation to `_propagate`.

Plain call and measured call, side by side (`Measured` is a small type of the caller):

```python
import pyrmathstability as rm


class Measured:
    def __init__(self, nominal, std_dev):
        self.nominal, self.std_dev = nominal, std_dev

    def __sub__(self, other):
        return Measured(self.nominal - other, self.std_dev)

    def __rmul__(self, scale):
        return Measured(scale * self.nominal, abs(scale) * self.std_dev)

    def __radd__(self, other):
        return Measured(other + self.nominal, self.std_dev)


plain = rm.euler_load(200_000.0, 8.0, 4.0)
measured = rm.euler_load(Measured(200_000.0, 20.0), 8.0, 4.0)
print(plain)
print(measured.nominal, measured.std_dev)
```

```text
986960.4401089358
986960.4401089358 98.69604401089359
```

`measured.nominal` has the same bits as `plain`. An input near a limit or a corner emits
`NearLimitWarning` (a `UserWarning`) that names the input. An output with a jump is `None` in
a paired result of the classes `UncertainFoundationResult`, `UncertainPlateResult` and
`UncertainStabilityFunctions`, and the `unavailable` mapping gives the reason. A bad `std_dev`
or nominal value raises `StabilityError`, which names `std_dev` or the input. An array or
list that holds measured values raises `TypeError`.

## Example

[`python/examples/example.py`](../python/examples/example.py) prints the same
results and error details as the [C example](c-api.md#example), using `.15g` for
f64 values and `.6g` for the f32 value. Run it with the setup command above.
`python/tests/test_example.py` runs it in a subprocess and checks both documents;
the gate includes that test in its Python pytest step.

<!-- expected output of python/examples/example.py -->
```text
euler_load: 219324.54224643
secant_yield_stress: 132.296524278488
plate_k_compression: k=4.34027777777778 m=2
k_sway: 1.31727510262891
ltb_moment: 25622103.3897142
euler_load_f32: 219325
error: code=257 kind=1 name=invalid_input position=0 field=e
```
