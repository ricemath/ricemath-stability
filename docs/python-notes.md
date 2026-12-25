# pyrmathstability: notes for Python users

## Number types

Every argument is a number: `float` or `int`.
The functions without a suffix calculate in 64-bit `float`.
The functions with the suffix `_f32`, for example `euler_load_f32`, calculate in 32-bit `float`.
Every scalar result is a Python `float`.
An `_f32` result is the 32-bit value, widened exactly to a Python `float`.

```python
import pyrmathstability as rm

print(rm.euler_load(200_000, 1_000_000, 3000))
print(rm.euler_load_f32(200_000.0, 1.0e6, 3000.0))
```

The first line prints `219324.54224643015`.
The second line prints `219324.578125`.

## No sequences or buffers

Each function takes scalar numbers only.
A `list`, a `str` or another object raises `TypeError`.
The package has no function that takes or returns a sequence, an `array` or a buffer.
To calculate many values, call the function in a loop.

```python
import pyrmathstability as rm

loads = [rm.euler_load(200_000.0, 1.0e6, length) for length in (2000.0, 3000.0, 4000.0)]
print(len(loads))
```

## NaN and infinity

An input that is not finite raises `InvalidInputError`.
This is true for `nan` and for `inf`.
In an `_f32` function, a value that is too large for 32 bits becomes infinity, so it raises the same error.

```python
import math

import pyrmathstability as rm

try:
    rm.euler_load(math.nan, 1.0e6, 3000.0)
except rm.InvalidInputError as error:
    print(error.name)
```

## Exceptions

A failed calculation raises a subclass of `StabilityError`.
Each class matches a C status kind of the C library.

| Class | C kind and status | Also a |
| --- | --- | --- |
| `InvalidInputError` | `invalid_input` (1) | `ValueError` |
| `NotFiniteError` | `not_finite` (2) | `ArithmeticError` |
| `NotConvergedError` | `not_converged` (3) | `ArithmeticError` |
| `NullPointerError` | `null_pointer` (4) | none |
| `PanicError` | `panic` (5) | none |
| `UnknownError` | `unknown_error` (6) or an unknown kind | none |

The pyo3 module raises the same classes as the ctypes layer.
The Rust error `InvalidInput` becomes `InvalidInputError`.
The Rust error `NotFinite` becomes `NotFiniteError`.
The Rust error `NotConverged` becomes `NotConvergedError`, and its `found` field holds the step count.
Every other Rust error becomes `UnknownError`.

An exception has the fields `status`, `kind`, `kind_name`, `position`, `name` and `reason`.
`position` is the zero-based position of the bad argument, or `None`.
`LibraryNotFoundError` is an `OSError`.
It means that the ctypes layer found no C library.

```python
import pyrmathstability as rm

try:
    rm.euler_load(200_000.0, 1.0e6, -1.0)
except rm.StabilityError as error:
    print(error.kind_name, error.name, error.position, error.status)
```

The output is `invalid_input l_eff 2 769`.

## Keyword arguments

You can give each argument by position or by keyword.
The keyword names are the names in the stubs, for example `e`, `i` and `l_eff`.
Functions have no default values: you must give every argument.
A missing, extra or unknown argument raises `TypeError`.

```python
import pyrmathstability as rm

print(rm.euler_load(e=200_000.0, i=1.0e6, l_eff=3000.0))
```

## Result records

Some functions return a record and not a `float`.
`PlateResult` has the fields `k` and `m`.
`FoundationResult` has the fields `load` and `mode`.
`StabilityFunctions` has the fields `s` and `c`.
A record is immutable: if you set a field, Python raises `FrozenInstanceError`.

```python
import pyrmathstability as rm

result = rm.plate_k_compression(1.0)
print(result.k, result.m)
```

The output is `4.0 1.0`.

## Threads and the GIL

You can call the functions from any Python thread.
The pyo3 module releases the GIL while the Rust core calculates.
`ctypes` releases the GIL during each call of the C library.
The C library has no state.
The test `python/tests/test_threads.py` compares calls from eight threads with serial calls.

## pyo3 module or ctypes layer

The package uses the compiled module `pyrmathstability._native_pyo3` when it imports.
If it does not import, the package uses the ctypes layer over the C library.
`pyrmathstability.BACKEND` is `"pyo3"` or `"ctypes"`.
Both paths give the same result bits and the same exception classes.
A wheel holds both parts, so `BACKEND` is `"pyo3"` after a normal install.

```python
import pyrmathstability as rm

print(rm.BACKEND in ("pyo3", "ctypes"))
```

`pyrmathstability.__version__` is the version of the module or of the C library that the package loaded.

## Source package and free-threaded Python

The source package is built by `maturin sdist` and holds the Rust sources of the root crate, of `capi/` and of `python/pyo3/`, but no built C library: `python/pyo3/src/keep.rs` (made by `tools/gen_keep.py`) points to every exported C function, so the linker keeps them in the module file, and the ctypes layer loads the C library from that file as its last step.
Free-threaded Python 3.14t needs a build without the `abi3` feature, made with `--no-default-features --features free-threaded`; the module then declares `gil_used = false`.
The two builds are checked by `tools/python/sdist_install_check.sh` and by the jobs `sdist` and `freethreaded` of `wheels.yml`, and their artifacts are named `extra-...` so that the job `publish` does not take them.

## Differences from the Rust API

- Python names are the Rust function names with the `_f32` suffix for 32-bit values.
- A Rust `Result` becomes a return value or an exception.
- A function that returns a pair of values in Rust returns a record in Python.
- The units are the same: use one consistent unit system, and angles in radians.
- The package gives the same result bits as the Rust core.

See [the C library notes](c-api.md) and [the Python reference](python.md) for the full API.
