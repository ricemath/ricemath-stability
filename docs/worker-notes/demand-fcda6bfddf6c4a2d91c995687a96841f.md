# demand-fcda6bfddf6c4a2d91c995687a96841f

Fix post-check lint findings in python/tests/test_pyo3_wheel.py:
- EXE001: chmod was denied, so the shebang is removed (pytest does not need it).
- pyright reportArgumentType: guard native.__file__ against None before pathlib.Path.
Then run ruff, pyright and the gate.
