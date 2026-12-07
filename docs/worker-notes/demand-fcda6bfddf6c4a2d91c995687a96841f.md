# demand-fcda6bfd notes
Plan: switch python/pyproject.toml to maturin (pyo3, module pyrmstability._native_pyo3, abi3), make replay run through pyo3 too, wheels.yml to maturin-action (pinned, no publish), gate wheel step builds+installs wheel in venv and replays, docs/python.md overhead note.
Tests: plain pytest in python/tests (no pytest-bdd in this project).
- edited pyproject (maturin), removed setup.py, rewrote gate wheel step; next: tests, workflow, docs
- wrote test_replay pyo3 replay, test_pyo3_wheel.py, wheels.yml; next: build wheel locally
- gate running in background; maturin missing from .github/workflows/gate-setup.sh (out of scope, reported)
- 2026-12-07T21:09:35Z launcher: no commit for 60 s; 211 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/python.md, docs/worker-notes/demand-fcda6bfddf6c4a2d91c995687a96841f.md, python/.gitignore, python/pyproject.toml, python/setup.py, python/tests/test_pyo3_wheel.py, python/tests/test_replay.py, tools/gate.sh.
- 2026-12-07T21:10:36Z launcher: no commit for 60 s; 271 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/python.md, docs/worker-notes/demand-fcda6bfddf6c4a2d91c995687a96841f.md, python/.gitignore, python/pyproject.toml, python/setup.py, python/tests/test_pyo3_wheel.py, python/tests/test_replay.py, tools/gate.sh.
- 2026-12-07T21:11:36Z launcher: no commit for 60 s; 332 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/python.md, docs/worker-notes/demand-fcda6bfddf6c4a2d91c995687a96841f.md, python/.gitignore, python/pyproject.toml, python/setup.py, python/tests/test_pyo3_wheel.py, python/tests/test_replay.py, tools/gate.sh.
- 2026-12-07T21:12:37Z launcher: no commit for 60 s; 392 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/python.md, docs/worker-notes/demand-fcda6bfddf6c4a2d91c995687a96841f.md, python/.gitignore, python/pyproject.toml, python/setup.py, python/tests/test_pyo3_wheel.py, python/tests/test_replay.py, tools/gate.sh.
