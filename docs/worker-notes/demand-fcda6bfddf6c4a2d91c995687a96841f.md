# demand-fcda6bfddf6c4a2d91c995687a96841f

Fix post-check lint findings in python/tests/test_pyo3_wheel.py:
- EXE001: chmod was denied. Removing the shebang raised INP001, so the shebang is back; the file still needs mode 100755 like the other tests.
- Two E501 lines (103 and 102 > 100) shortened.
- pyright reportArgumentType: guard native.__file__ against None before pathlib.Path.
Then run ruff, pyright and the gate.
