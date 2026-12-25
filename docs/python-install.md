# Install pyrmathstability

## Install from PyPI

Run this command:

```sh
pip install pyrmathstability
```

The package needs Python 3.11 or later.
The package has no runtime dependency.
Each wheel uses the stable ABI of Python 3.11 (`abi3`).
The wheel tag is `cp311-abi3`.
One wheel serves all Python versions from 3.11.

## Use a virtual environment

On Linux and macOS:

```sh
python3 -m venv .venv
source .venv/bin/activate
pip install pyrmathstability
```

On Windows:

```bat
python -m venv .venv
.venv\Scripts\activate
pip install pyrmathstability
```

## Check the installation

This command imports the package and calls one function:

```sh
python -c "import pyrmathstability as rm; print(rm.euler_load(200000.0, 1.0e6, 3000.0))"
```

The command prints `219324.54224643015`.
You can also run this code:

```python
import pyrmathstability as rm

print(rm.BACKEND)
print(f"{rm.euler_load(200_000.0, 1.0e6, 3000.0):.6g} N")
```

`rm.BACKEND` is `"pyo3"` when the package uses the compiled module.
The output of the second line is `219325 N`.

## When no wheel matches your platform

Wheels exist for these platforms:

- Linux x86_64 and Linux aarch64
- macOS x86_64 and macOS arm64
- Windows amd64

See [the wheel notes](python-wheels.md) for the tags.
For other platforms, no wheel exists.
Build a wheel from the source of the repository.

### Build from source

1. Install Rust with `rustup`.
   The file `rust-toolchain.toml` selects the `stable` channel.
   The pyo3 module needs Rust 1.85 or later.
2. Install Python 3.11 or later and maturin (`pip install maturin`).
3. Get the repository: `https://github.com/ricemath/ricemath-stability`.
4. Run these commands in the root of the repository:

```sh
cargo build --offline --locked --release -p ricemath-stability-capi
mkdir -p python/pyrmathstability/_lib
cp target/release/libricemath_stability_capi.so python/pyrmathstability/_lib/
for f in LICENSE-MIT LICENSE-APACHE NOTICE; do cp "$f" python/; done
(cd python && maturin build --release --offline --out ../target/wheels)
```

These commands are the build commands of `tools/gate.sh`.
The `--offline` option needs the Cargo packages in the local cache.
Remove `--offline` to let Cargo download them.
On macOS, copy `libricemath_stability_capi.dylib` instead of the `.so` file.
On Windows, copy `ricemath_stability_capi.dll`.

Then install the wheel:

```sh
pip install target/wheels/pyrmathstability-*.whl
```

### Use a self-built C library

The package loads the C library with `ctypes` when the compiled module does not import.
Set the environment variable `RICEMATH_STABILITY_LIB` to the path of your C library.
Set it before you import the package.

```sh
RICEMATH_STABILITY_LIB="$PWD/target/release/libricemath_stability_capi.so" python3 -c "import pyrmathstability"
```

The package searches in this order:

1. The path in `RICEMATH_STABILITY_LIB`.
2. The `_lib/` folder of the installed package.
3. The folder `target/release/` of the repository.

If the variable is set, the package does not search the other places.

### Error when no library is found

If the package finds no library, it raises `LibraryNotFoundError`.
`LibraryNotFoundError` is a subclass of `OSError`.
The message has this form:

```text
Library not found: RICEMATH_STABILITY_LIB=None; wheel=<path>; default=<path>; module=<path>
```

Build the C library and set `RICEMATH_STABILITY_LIB` to its path.

## Uninstall

```sh
pip uninstall pyrmathstability
```

Read [the notes for Python users](python-notes.md) for the points that are special to Python.
