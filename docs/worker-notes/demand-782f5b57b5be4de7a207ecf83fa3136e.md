# Worker notes: STAB-PYTHON-README-FOR-PYPI

Plan: rewrite python/README.md for PyPI (8 sections, absolute links), set urls in python/pyproject.toml,
move docs/python.md Install near the top and drop "not published"/owner lines, add python/tests/test_readme.py.
Why: the PyPI page shows python/README.md; it must be for Python users.
- read docs/python.md, pyproject.toml, wheels.yml, gate.sh pytest step; next: write the files.
- 2026-12-08T20:10:12Z launcher: no commit for 60 s; 151 s elapsed. Files changed so far: README.md, docs/python.md, docs/worker-notes/commit-msg.txt, docs/worker-notes/demand-782f5b57b5be4de7a207ecf83fa3136e.md, python/README.md, python/pyproject.toml, python/tests/test_readme.py, tests/doc_examples.rs, tests/readme_for_users.rs, tools/oracle/README.md.
- 2026-12-08T20:11:13Z launcher: no commit for 60 s; 212 s elapsed. Files changed so far: README.md, docs/python.md, docs/worker-notes/commit-msg.txt, docs/worker-notes/demand-782f5b57b5be4de7a207ecf83fa3136e.md, python/README.md, python/pyproject.toml, python/tests/test_readme.py, tests/doc_examples.rs, tests/readme_for_users.rs, tools/oracle/README.md.
- 2026-12-08T20:12:14Z launcher: no commit for 60 s; 273 s elapsed. Files changed so far: README.md, docs/python.md, docs/worker-notes/commit-msg.txt, docs/worker-notes/demand-782f5b57b5be4de7a207ecf83fa3136e.md, python/README.md, python/pyproject.toml, python/tests/test_readme.py, tests/doc_examples.rs, tests/readme_for_users.rs, tools/oracle/README.md.
- gate run 1: only test_readme example output differed (my guessed numbers); copied the printed output; rerun gate.
- 2026-12-08T20:13:14Z launcher: no commit for 60 s; 333 s elapsed. Files changed so far: README.md, docs/python.md, docs/worker-notes/commit-msg.txt, docs/worker-notes/demand-782f5b57b5be4de7a207ecf83fa3136e.md, python/README.md, python/pyproject.toml, python/tests/test_readme.py, tests/doc_examples.rs, tests/readme_for_users.rs, tools/oracle/README.md.
- 2026-12-08T20:14:14Z launcher: no commit for 60 s; 393 s elapsed. Files changed so far: README.md, docs/python.md, docs/worker-notes/commit-msg.txt, docs/worker-notes/demand-782f5b57b5be4de7a207ecf83fa3136e.md, python/README.md, python/pyproject.toml, python/tests/test_readme.py, tests/doc_examples.rs, tests/readme_for_users.rs, tools/oracle/README.md.
