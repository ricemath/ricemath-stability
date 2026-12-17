Plan: fortran/ fpm package; module generated from the C header by fortran/gen_fortran.py (also the test dispatch).
Tests replay tests/fixtures and tests/data through the binding; add gate steps and user page.
- 1: read header, gate, check_pages, fixtures. Writing generator next.
- 2026-12-17T14:27:49Z launcher: no commit for 60 s; 152 s elapsed. Files changed so far: docs/worker-notes/demand-f2fea848f2604e459fcaebb3ec22d6ba.md, fortran/.gitignore, fortran/dispatch.f90.in, fortran/example/column.f90, fortran/fpm.toml, fortran/gen_fortran.py, fortran/module.f90.in, fortran/run.sh, fortran/src/ricemath_stability.f90, fortran/test/dispatch.f90, fortran/test/errors.f90, fortran/test/replay.f90.
- 2: README, language links, gate steps written; check_pages, check_lints, gen --check, gfortran -fsyntax-only pass.
- 3 (last): fortran/run.sh, fpm and tools/gate.sh were refused (permission). No Fortran test or gate step has run.
