Plan: fetch python/pyo3 Cargo.lock in gate-setup.sh, install maturin (gate uses it), add prerequisites tests.
Done: setup edited; node --test gate-prerequisites.mjs passes (77 tests).
Open: ruff errors in python/ (COM812, INP001) are library files, out of scope. maturin version 1.9.6 chosen from pyproject range >=1.9,<2; local version not readable.
