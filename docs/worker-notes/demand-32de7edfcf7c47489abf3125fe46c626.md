# Worker notes: STAB-PYPI-PUBLISH-JOB
- Plan: pin uses lines in .github/workflows/wheels.yml, trigger on py-v* tags only, add publish job with pypi environment and version check.
- Add docs/python-release.md with release steps and trusted publisher fields.
- Add a gate check in tools/gate.sh for the workflow (triggers, publish job, id-token, pins, url).
- Run tools/gate.sh and confirm GATE GREEN.
- Edited wheels.yml, gate.sh (wheels check), docs/python-release.md. Running gate now.
