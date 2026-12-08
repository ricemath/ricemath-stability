# Worker notes: STAB-PYPI-PUBLISH-JOB
- Plan: pin uses lines in .github/workflows/wheels.yml, trigger on py-v* tags only, add publish job with pypi environment and version check.
- Add docs/python-release.md with release steps and trusted publisher fields.
- Add a gate check in tools/gate.sh for the workflow (triggers, publish job, id-token, pins, url).
- Run tools/gate.sh and confirm GATE GREEN.
- Edited wheels.yml, gate.sh (wheels check), docs/python-release.md. Running gate now.
- 2026-12-08T17:40:57Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/python-release.md, docs/worker-notes/demand-32de7edfcf7c47489abf3125fe46c626.md, tools/gate.sh.
- 2026-12-08T17:41:57Z launcher: no commit for 60 s; 180 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/python-release.md, docs/worker-notes/demand-32de7edfcf7c47489abf3125fe46c626.md, tools/gate.sh.
- 2026-12-08T17:42:58Z launcher: no commit for 60 s; 241 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/python-release.md, docs/worker-notes/demand-32de7edfcf7c47489abf3125fe46c626.md, tools/gate.sh.
- 2026-12-08T17:43:58Z launcher: no commit for 60 s; 301 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/python-release.md, docs/worker-notes/demand-32de7edfcf7c47489abf3125fe46c626.md, tools/gate.sh.
