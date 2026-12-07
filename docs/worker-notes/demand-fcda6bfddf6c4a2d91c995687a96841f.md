# demand-fcda6bfd notes
Plan: switch python/pyproject.toml to maturin (pyo3, module pyrmstability._native_pyo3, abi3), make replay run through pyo3 too, wheels.yml to maturin-action (pinned, no publish), gate wheel step builds+installs wheel in venv and replays, docs/python.md overhead note.
Tests: plain pytest in python/tests (no pytest-bdd in this project).
- edited pyproject (maturin), removed setup.py, rewrote gate wheel step; next: tests, workflow, docs
- wrote test_replay pyo3 replay, test_pyo3_wheel.py, wheels.yml; next: build wheel locally
- gate running in background; maturin missing from .github/workflows/gate-setup.sh (out of scope, reported)
