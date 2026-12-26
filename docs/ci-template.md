# CI template

This repository holds its own full workflow files. No workflow calls a workflow of another repository.
The files use the ricemath-roots template at commit `15fc77b485c44db343662499f8178473234f911f`.
The source copies are in `docs/sources/ci-template/`.

## Values to change

Each file has one `env` block at the top. Change only these values for another library.

| Name | Value | Files |
| --- | --- | --- |
| `LIB_CRATE` | `ricemath-stability` | `release-ci.yml` |
| `LIB_CAPI_PACKAGE` | `ricemath-stability-capi` | all three |
| `LIB_CAPI_FILE` | `ricemath_stability_capi` | all three |
| `LIB_HEADER` | `ricemath_stability.h` | `c-release.yml` |
| `LIB_WASM_PACKAGE` | `ricemath-stability-wasm` | `release-ci.yml`, `wheels.yml` |
| `LIB_PYTHON_PACKAGE` | `pyrmathstability` | `release-ci.yml`, `wheels.yml` |
| `LIB_REPLAY_EXAMPLE` | `fixture_results` | `release-ci.yml`, `wheels.yml` |

The `publish` job of `wheels.yml` has fixed text, because PyPI and `tools/gate.sh` check it.
It keeps the `pyrmathstability` package name and URL.
The wheel checks use `test_replay.py` and `test_pyo3_wheel.py`.
They compare the installed wheel with `target/fixture_results.tsv`.
The wheel build also adds the C library and licence files.

## Package test

In the jobs `native`, `musl` (Alpine) and `emulated`, the crate is tested from the unpacked `.crate` file, as a user gets it: `cargo package --locked`, exactly one `.crate` file, then `cargo test --release` (`cross test --release --target` with `CROSS_CONFIG` = `.github/cross.toml` in `emulated`) in the unpacked folder. On Windows the folder goes through `cygpath -u`. `LIB_CORE_PATCH` points cargo at the vendored core, and the copy of the core into the unpacked folder is only for this test; delete both when the core crate is on crates.io. The other crates of the workspace keep their tests with `--workspace --exclude`.

## Layers a library may lack

- No C library: delete `c-release.yml` and the C steps of `release-ci.yml`.
- No wasm crate: remove `LIB_WASM_PACKAGE` and the replay steps that use it in `wheels.yml`.
- No Python package: delete `wheels.yml`.

## Fixed rules

- Pin each action to a full commit id.
- Do not use `-march=native` or `target-cpu=native`.
- Do not use `macos-13` or `macos-14`.
- Line ends stay LF: the `GIT_CONFIG_*` values in `env` set `core.autocrlf` and `core.eol` before the checkout.

## crates.io

`release.yml` publishes the crate by trusted publishing. It uses no stored token.
The job `check` runs the tests and a package check. The job `publish-crate` runs only for a pushed `v*` tag.

Values to change in the `env` block of `release.yml`:

- `LIB_CRATE_INDEX_PATH`: the crates.io index path of the crate, for example `ri/ce/ricemath-roots`.
- `LIB_TOOLCHAIN`: the pinned Rust toolchain.

Steps the owner does by hand:

1. Create the GitHub environment `crates-io` in the repository settings.
2. On crates.io, open the crate settings, then Trusted Publishing. Add this repository, the workflow file `release.yml` and the environment `crates-io`.
3. Push one `v*` tag. The publish runs without the token.
4. After that run works, delete the repository secret `CARGO_REGISTRY_TOKEN`.
