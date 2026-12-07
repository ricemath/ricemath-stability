# Release checklist 0.1.0 (for the owner)

Nothing is published. `Cargo.toml` has `publish = false`. Only the owner does these steps.

## Steps

1. Remove the line `publish = false` (and its comment) from `Cargo.toml`, and commit the change (without
   `--allow-dirty`, cargo refuses to package a tree with uncommitted changes).
2. Run `tools/gate.sh`. Its last line must be `GATE GREEN`.
3. Run `cargo package --offline --locked --list` and read the list (see "Package files").
4. Run `cargo publish --dry-run`.
5. Run `cargo publish`.
6. Tag the published commit `v0.1.0` (`git tag v0.1.0`).

After the publish, change the "not yet published" heading of `CHANGELOG.md` and the status texts of
`README.md` and `PLAN.md`.

## Package files

**The output of `cargo package --offline --locked --list --allow-dirty` is NOT recorded here.** The
session that wrote this file was not permitted to run the command. Run it before step 1 or at step 3.

The list below is NOT cargo output. It is the files tracked by git (`git ls-files`) plus this file.
`Cargo.toml` has no `include` or `exclude`, so the package is expected to hold about these files, plus
files that cargo makes itself. Expected, not verified: `tests/fixtures/` and `tools/` are in the package.

Also check whether you want these in the package: `CLAUDE.md`, `AGENTS.md`, `PLAN.md` and
`docs/worker-notes/`. To leave files out, add `exclude` to `Cargo.toml` before step 1, and keep what
the tests read (`tests/fixtures/`, `docs/validation-report.json`) if the packaged tests must run.

- `.cargo/config.toml`
- `.gitignore`
- `AGENTS.md`
- `CHANGELOG.md`
- `CITATION.cff`
- `CLAUDE.md`
- `Cargo.lock`
- `Cargo.toml`
- `LICENSE-APACHE`
- `LICENSE-MIT`
- `NOTICE`
- `PLAN.md`
- `PROVENANCE.md`
- `README.md`
- `deny.toml`
- `docs/release-checklist-0.1.md`
- `docs/validation-report.json`
- `docs/worker-notes/demand-474ea222b57b4b988d92f804bf18aaa4.md`
- `rust-toolchain.toml`
- `spec/alignment.yaml`
- `spec/beamcolumn.yaml`
- `spec/euler.yaml`
- `spec/johnson.yaml`
- `spec/ltb.yaml`
- `spec/plate.yaml`
- `spec/secant.yaml`
- `spec/torsional.yaml`
- `src/alignment.rs`
- `src/beamcolumn.rs`
- `src/error.rs`
- `src/euler.rs`
- `src/float.rs`
- `src/johnson.rs`
- `src/lib.rs`
- `src/ltb.rs`
- `src/plate.rs`
- `src/secant.rs`
- `src/solve.rs`
- `src/torsional.rs`
- `tests/alignment.rs`
- `tests/beamcolumn.rs`
- `tests/common/mod.rs`
- `tests/euler.rs`
- `tests/fixtures/MANIFEST`
- `tests/fixtures/cases.tsv`
- `tests/fixtures/cases_f32.tsv`
- `tests/johnson.rs`
- `tests/ltb.rs`
- `tests/plate.rs`
- `tests/replay_guard.rs`
- `tests/secant.rs`
- `tests/torsional.rs`
- `tests/validation_report.rs`
- `tools/check_fixtures.py`
- `tools/check_specs.py`
- `tools/gate.sh`
- `tools/lint/baseline.txt`
- `tools/lint/check_lints.py`
- `tools/lint/clang-tidy.yaml`
- `tools/lint/clippy.toml`
- `tools/lint/ruff-baseline.toml`
- `tools/lint/ruff.toml`
- `tools/lint/tsconfig.lint.json`
- `tools/oracle/README.md`
- `tools/oracle/formulas.py`
- `tools/oracle/gen_fixtures.py`
- `tools/oracle/mirror.py`

## crates.io package

The `include` key of `Cargo.toml` limits the crates.io package to the crate and its release files.
The gate step `crates.io package: file list and size` checks the list of `cargo package --list` and
the size of a gzip archive of it. Its output line on this repository:

    crates.io package: 102 files, archive 192153 bytes

Extra paths of the `include` list (held in `EXTRA` of the gate step), and the test that reads each:

- `docs/metadata.toml`: `tests/doc_examples.rs` (`include_str!("../docs/metadata.toml")`).
- `docs/guide/**`: `tests/doc_examples.rs`, `guide_pages_match_runnable_examples` and
  `readme_and_guide_links_resolve` (they read each guide page).
- `docs/validation-report.json`: `tests/validation_report.rs` (it compares the report), and the link
  test (each guide page links it).
- `PLAN.md`, `docs/c-api.md`, `docs/excel-xll.md`, `docs/go.md`, `docs/matlab.md`, `docs/perl.md`,
  `docs/python.md`, `docs/wasm.md`: `tests/doc_examples.rs`, `readme_and_guide_links_resolve` (a
  relative link of `README.md` names each file, and the test requires that the file exists).
- `spec/alignment.yaml`, `spec/beamcolumn.yaml`, `spec/euler.yaml`, `spec/johnson.yaml`,
  `spec/ltb.yaml`, `spec/plate.yaml`, `spec/secant.yaml`, `spec/torsional.yaml`: the same link test (a
  guide page or `README.md` links each file, and `README.md` links the folder `spec`).

Owner steps for trusted publishing, after the first publish by hand:

1. crates.io: the crate settings of `ricemath-stability`, Trusted Publishing: add repository
   `ricemath/ricemath-stability-rust`, workflow `release.yml`, environment `crates-io`.
2. GitHub: add the environment `crates-io` with required reviewers.
3. A later version: push the tag `v<version>`; `.github/workflows/release.yml` checks and publishes
   it. The workflow publishes nothing for a version that is on crates.io. It has never run.

Proof of the packed files (run once, not a gate step):

- `cargo package --allow-dirty --offline`: exit 0, last line
  ``Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.19s``.
- `cargo test --offline` in a copy of `package/ricemath-stability-0.1.0/` of the cargo target folder in
  a new temporary folder outside the repository: exit 0, last line of the standard output
  `all doctests ran in 0.77s; merged doctests compilation took 0.69s`. The first run failed in
  `readme_and_guide_links_resolve` until the link targets above were in the list. The temporary folder
  is removed.

## Open points (`PLAN.md`, "Not measured or not done in the seed")

- The float mirror uses the C library of the host for `sin`, `cos`, `tan`, the crate uses `libm`; the
  factor 4 of the fixture bounds covers the difference.
- No comparison with worked examples of the books (not read).
- The MSRV (1.85) is declared and kept by clippy's `incompatible_msrv` lint; no 1.85 toolchain build.
- No CI workflow file: adding one is an owner step.
- Speed is not measured.

Closed since the seed: the first point (stub methods checked only by a throwaway version), because each
row wrote and tested its own code.

## Owner decisions (`PLAN.md`, adjustments to the plan row STRUCT-4)

The owner can change each one. `PLAN.md` has the full text.

1. Owner gate D13: no factor, curve, table, clause or recommended value of a design code. No recommended
   `G` for a pinned or fixed end; `G = 0` and an infinite `G` are not inputs.
2. Johnson and Rankine-Gordon are kept as formulas of mechanics texts; no column curve of a code.
3. Lateral-torsional buckling: doubly symmetric sections under uniform moment, with `k` and `kw`. Moment
   gradient factors, load height and monosymmetric sections are later.
4. Plate buckling: all edges simply supported. Other edges, shear and post-buckling are later.
5. Beam-columns: the exact elastic amplification of a pinned member; no `1 / (1 - P / Pe)` or `Cm`
   design-code forms.
6. The books of Timoshenko and Gere and of Timoshenko and Woinowsky-Krieger were not read
   (`read: none`).
