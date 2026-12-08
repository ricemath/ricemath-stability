# pyrmathstability

`pyrmathstability` is the Python package of the ricemath-stability Rust crate. It calls the
crate's C library through `ctypes`. Each platform wheel holds that library in
`pyrmathstability/_lib/`, so the package has no runtime dependency.

```sh
pip install pyrmathstability
```

```python
import pyrmathstability as rm

print(rm.euler_load(200e9, 8.0e-6, 3.0))
```

Results are elastic values of mechanics; use a consistent unit system and radians.
Set `RICEMATH_STABILITY_LIB` to the path of a different C library before import to use
that library. The API and a checked example are in `docs/python.md` of the repository:
<https://github.com/ricemath/ricemath-stability-rust>.

Licence: MIT OR Apache-2.0.
