# Worker notes: STAB-PYTHON-PYO3-PYRMSTABILITY-1

Plan: new Cargo package python/pyo3 (cdylib, pyo3 0.30.1 from the offline cache, abi3-py311 +
extension-module, own Cargo.lock, root lint tables copied), root workspace exclude, exception classes
in pyrmstability._native_pyo3 mirroring python/pyrmstability/_errors.py, Rust error -> status ->
class mapping, pytest tests, gate build step.
pytest_bdd is not installed (offline); tests are plain pytest in python/tests/test_bdd_pyo3_errors.py,
one test per scenario of python/tests/features/pyo3_errors.feature (the project rules waive pytest-bdd).
