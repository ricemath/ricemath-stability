# pyrmathstability wheels

## Wheels that the workflow builds

The workflow `.github/workflows/wheels.yml` builds one wheel for each row of this table.
Each wheel is a `cp311-abi3` wheel.
It works with Python 3.11 and later.

| Operating system | CPU | Wheel platform tag | Python tag |
| --- | --- | --- | --- |
| Linux (glibc) | x86_64 | `manylinux_2_28_x86_64` | abi3 (`cp311-abi3`) |
| Linux (glibc) | aarch64 | `manylinux_2_28_aarch64` | abi3 (`cp311-abi3`) |
| macOS | x86_64 | `macosx_11_0_x86_64` | abi3 (`cp311-abi3`) |
| macOS | arm64 | `macosx_11_0_arm64` | abi3 (`cp311-abi3`) |
| Windows | amd64 | `win_amd64` | abi3 (`cp311-abi3`) |

The workflow builds no musllinux wheel.
The workflow builds no source distribution.

## Minimum system versions

- Linux: the workflow sets `manylinux` to `2_28`, so the wheel needs glibc 2.28 or later.
- macOS: the workflow sets `MACOSX_DEPLOYMENT_TARGET` to `11.0`, so the wheel needs macOS 11.0 or later.
- Windows: the workflow sets no minimum version.

## What is inside a wheel

A wheel for the version 0.1.0 holds these parts:

- `pyrmathstability/_native_pyo3.abi3.so`: the compiled pyo3 module (the file name in the Linux wheel).
- `pyrmathstability/_lib/`: the C library of the repository (`libricemath_stability_capi.so` on Linux).
- The ctypes layer: `_native.py`, `_functions.py`, `_errors.py` and `_types.py`.
- `pyrmathstability/__init__.py`.
- `pyrmathstability/__init__.pyi`: the type stubs.
- `pyrmathstability/py.typed`: the marker for typed packages.
- The licence files `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE`, and the metadata, in the `dist-info` folder.

The C library is `libricemath_stability_capi.dylib` on macOS and `ricemath_stability_capi.dll` on Windows.
The package uses the compiled module when it imports.
It uses the ctypes layer and the C library only when the compiled module does not import.

## Runtime dependencies

The wheel has no runtime dependency.
The `dependencies` list of `python/pyproject.toml` is empty.

## How the workflow checks a wheel

For each platform, the workflow installs the built wheel in a new virtual environment.
Then it runs `test_replay.py` and `test_pyo3_wheel.py` against the installed wheel.
The wheels are uploaded as workflow artifacts with the name `wheels-<platform>`.

## How a release is made

The workflow `wheels.yml` runs when a tag that starts with `v` is pushed.
It also runs when a person starts it by hand (`workflow_dispatch`).
The workflow has the permission `contents: read` and uses no secret.
The wheel version comes from the `version` field of `python/pyproject.toml`.

Read [the install guide](python-install.md) to build a wheel from source.
