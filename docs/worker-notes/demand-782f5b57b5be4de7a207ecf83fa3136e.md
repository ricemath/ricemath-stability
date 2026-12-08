# Worker notes: STAB-PYTHON-README-FOR-PYPI (fix attempt)

Plan: fix the ruff EXE001 finding in python/tests/test_readme.py.
Why: the file had a shebang but is not executable; pytest runs it, so the shebang is removed.
Then run ruff, the readme test and tools/gate.sh.

- Removed the shebang line. Next: ruff and gate.
