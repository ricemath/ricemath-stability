# Worker notes: STAB-PYTHON-PYO3-PYRMSTABILITY-1

Plan: new Cargo package python/pyo3 (cdylib, pyo3 0.30.1 from the offline cache, abi3-py311 +
extension-module, own Cargo.lock, root lint tables copied), root workspace exclude, exception classes
in pyrmstability._native_pyo3 mirroring python/pyrmstability/_errors.py, Rust error -> status ->
class mapping, pytest tests, gate build step.
pytest_bdd is not installed (offline); tests are plain pytest in python/tests/test_bdd_pyo3_errors.py,
one test per scenario of python/tests/features/pyo3_errors.feature (the project rules waive pytest-bdd).
- 2026-12-07T19:52:02Z launcher: no commit for 60 s; 241 s elapsed. Files changed so far: Cargo.toml, docs/worker-notes/demand-7059b2b70daf42a8b2a9c758fcd8e0c8.md, python/pyo3/Cargo.toml, python/pyo3/src/lib.rs, python/tests/features/pyo3_errors.feature, python/tests/test_bdd_pyo3_errors.py, tools/gate.sh.
- 2026-12-07T19:53:02Z launcher: no commit for 60 s; 301 s elapsed. Files changed so far: Cargo.toml, docs/worker-notes/demand-7059b2b70daf42a8b2a9c758fcd8e0c8.md, python/pyo3/Cargo.toml, python/pyo3/src/lib.rs, python/tests/features/pyo3_errors.feature, python/tests/test_bdd_pyo3_errors.py, tools/gate.sh.
- 2026-12-07T19:54:03Z launcher: no commit for 60 s; 362 s elapsed. Files changed so far: Cargo.toml, docs/worker-notes/demand-7059b2b70daf42a8b2a9c758fcd8e0c8.md, python/pyo3/Cargo.toml, python/pyo3/src/lib.rs, python/tests/features/pyo3_errors.feature, python/tests/test_bdd_pyo3_errors.py, tools/gate.sh.
- 2026-12-07T19:56:04Z launcher: no commit for 60 s; 483 s elapsed. Files changed so far: Cargo.toml, docs/worker-notes/demand-7059b2b70daf42a8b2a9c758fcd8e0c8.md, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, python/pyo3/src/lib.rs, python/tests/features/pyo3_errors.feature, python/tests/test_bdd_pyo3_errors.py, tools/gate.sh.
- 2026-12-07T19:57:05Z launcher: no commit for 60 s; 544 s elapsed. Files changed so far: Cargo.toml, docs/worker-notes/demand-7059b2b70daf42a8b2a9c758fcd8e0c8.md, python/pyo3/Cargo.lock, python/pyo3/Cargo.toml, python/pyo3/src/lib.rs, python/tests/features/pyo3_errors.feature, python/tests/test_bdd_pyo3_errors.py, tools/gate.sh.
