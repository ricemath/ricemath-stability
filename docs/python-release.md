# Releasing the Python package `pyrmathstability`

The workflow `.github/workflows/wheels.yml` builds the wheels and publishes them to PyPI when a tag
`py-v<version>` is pushed. It uses PyPI trusted publishing: no token and no secret.

## One-time setup: the trusted publisher

Before the first release, add a trusted publisher on PyPI for the project `pyrmathstability` with these fields:

| Field | Value |
|---|---|
| PyPI project | `pyrmathstability` |
| Owner | `ricemath` |
| Repository | `ricemath-stability` |
| Workflow | `wheels.yml` |
| Environment | `pypi` |

## Release steps

1. Bump `version` in `python/pyproject.toml`.
2. Merge the change to the main branch.
3. Push the tag `py-v<version>` on the main branch, for example `py-v0.1.0`.
4. The workflow builds the wheels, checks that the `version` of `python/pyproject.toml` equals the tag
   without `py-v`, and publishes the `pyrmathstability-*` files in `dist` to PyPI.

A tag that does not match the version stops the `publish` job before anything is uploaded.
The Rust tags `v*` do not start this workflow.
