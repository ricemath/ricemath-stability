# Worker notes: STAB-PYTHON-README-FOR-PYPI (fix attempt)

Plan: fix the ruff EXE001 finding in python/tests/test_readme.py.
Why: the file had a shebang but is not executable; pytest runs it, so the shebang is removed.
Then run ruff, the readme test and tools/gate.sh.

- Removed the shebang line. Next: ruff and gate.
- ruff check on the file: clean. Committed 3b5078d.
- pytest with system python3: collection fails, pyrmathstability is not installed in that interpreter (environment, not this change).
- tools/gate.sh call needed a permission prompt and was refused; not run. Last line: stop here.
