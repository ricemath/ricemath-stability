# AGENTS.md: rules for every agent and person working in this repository

`CLAUDE.md` points here. Read `PLAN.md` first (scope, design points D1 to D12, rows).

## 1. Sources (provenance)

1. Read only the sources in `PROVENANCE.md` (today: mpmath, numpy and scipy for the oracle; no text
   source was read for the methods). To add a source: check its licence, then add a row to
   `PROVENANCE.md` first.
2. **Source denylist. Do not read, download, run or copy:** Numerical Recipes (any edition, book code or
   text), GSL and any other GPL or LGPL code. Owner decision of 2026-12-25. Use only public academic papers, government publications, and open source works whose licence fits MIT OR Apache-2.0. Do not read or use a paid standard (ISO, IEC, ASTM and others), a draft or a copy of one, or code with a licence that conflicts with MIT or Apache-2.0. Trace each formula and number to a source that was read; a number from memory is not a source. A free paper gives us the formula, not the right to copy its text, tables or figures.
3. No upstream code is ported. Write the Rust code new from the mathematics in the spec and the stub doc.
   The plan names the book of Timoshenko and Gere as the source; it was not read (`read: none`). No
   code of PyNite, OpenSees or another structural program was read or copied, and a row does not write
   their code from memory. mpmath, numpy and scipy are reference value sources only: their values were
   computed, their source was not read.
4. **No design code content (owner decision D13).** No factor, clause number, table, curve or
   recommended value of AISC, ACI, Eurocode, ASCE 7, ISO or another design standard goes into the code,
   the docs, the specs or the fixtures. The crate gives the elastic values of pure mechanics. A design
   strength (resistance factors, buckling curves, imperfection factors) belongs to a later, separate
   design-code crate.
5. Dependencies of the library: `libm` only (owner decision 2026-11-28). No other dependency, no
   dev-dependency and no other ricemath crate without the owner's approval. Tests may call `libm`.
   Owner exception 2026-12-25: the library may also depend on the shared number crate (alias `num_core`): the checked copy in `vendor/generated/num-core/`, written only by the factory import step, with `[patch.crates-io]` until version 0.1.3 is published, then its registry version. No other dependency.
6. Code and comments name no build box, no person other than the copyright holder and the authors of
   cited sources, and no development branch.

## 2. Fixture rule

1. Fixtures (`tests/fixtures/`) are made by `tools/oracle/gen_fixtures.py` from the definitions in
   `tools/oracle/formulas.py` and `tools/oracle/mirror.py`. Never type a fixture value.
2. Rows may not change `tests/fixtures/`, `tools/` or `tests/common/`. If a fixture looks wrong, or a
   tolerance cannot be met with a correct method, report it in the commit message as `PLAN.md` ("Fixture
   rule for the rows") says. Do not "fix" the fixture to make a test pass.
3. `tests/fixtures/MANIFEST` holds the sha256 of each fixture file and of the generator sources.
   `tools/check_fixtures.py` (standard library, in the gate) finds a hand edit.
4. A validation route must not call the code under test. Routes O and S (mpmath at 60 digits) and route X
   (scipy and numpy in float64) share no code with the crate. Route P is in the test files.
5. The fixture header names the generator, its version, the Python, mpmath, numpy and scipy versions, the
   date and the precision. The bound of each row is in the row; the rules are in the header and in the
   doc of `common::replay`, not in a function test.
6. The generator needs mpmath, numpy and scipy. The gate does not run it and needs none of them.

## 3. One file set per row

1. A function row edits only its own module file (`src/<module>.rs`), creates its own test file
   (`tests/<module>.rs`) and edits its own spec file (`spec/<module>.yaml`). It adds nothing to
   `src/lib.rs`, `src/float.rs`, `src/error.rs`, `src/solve.rs`, `src/euler.rs`, `src/secant.rs`,
   `tests/common/`, `tools/`, `README.md`, `PLAN.md` or `Cargo.toml`. It may call the crate-internal
   helpers of those files (`crate::error::{invalid, check_finite, check_positive, check_nonnegative,
   finite}`, `crate::solve::bisect`) and the public items of the seed modules.
2. The stub module doc gives the signatures and the method to write. Keep them exactly.
3. When the items of a spec exist, set `status: implemented` in it. `tools/check_specs.py` checks this.
4. A row adds at most 800 lines outside `tests/fixtures/` and at most 3 new files. No `unsafe`, no
   `allow` of a lint, no new `expect` of a lint, no `todo!()`, no `unimplemented!()`, no allocation in
   `src/`. Exception: the crate `capi/` (the C library) and the crate `wasm/` (the WebAssembly module) use `unsafe` only at the C boundary and the WebAssembly boundary, each time with a `// SAFETY:` comment; the core crate keeps `#![forbid(unsafe_code)]`.
5. A row puts each new file in a folder (`src/`, `tests/`, `spec/`, `docs/`, `examples/`). A new file in
   the repository root is not saved by the factory. Every root file of release 0.1 is in the seed.
6. A file that `tools/gate.sh` compares (for example `docs/validation-report.json`) is committed by the
   row that makes it.
7. Start with the failing test. A new test must fail without the code of its row.
8. Unit tests inside `src/` also run in the no_std mode: they use the `Float` trait or `libm`, not the
   float methods of `std`. Test files in `tests/` may use `std`.
9. A test file starts with a `//!` doc line, declares `mod common;` and calls `common::replay` (the
   helpers of `tests/common/` are all used through `replay`, so no `dead_code` exception is needed).
   A replay closure has the form `fn x<T: Float>(c: &Case) -> Result<Vec<T>, Error>`: it reads the
   inputs with `c.arg(i)` and gives the whole result vector (the row checks `values[index]`).

## 4. Lint standard v1

1. This crate follows lint standard v1 (`tools/lint/`): the lint tables of `Cargo.toml`,
   `.cargo/config.toml`, `tools/lint/clippy.toml`, `ruff.toml`, `check_lints.py` and the gate steps. New
   code passes it, and no row weakens `tools/lint/` or the lint tables.
2. An exception is `#[expect(lint, reason = "...")]` on the smallest item, never `#[allow]`, and it
   counts in `tools/lint/baseline.txt`. The baseline only shrinks. A function row adds no exception
   (rule 3.4): write the code so that the lints pass (for example no slice indexing in `src/`: use
   iterators, `zip`, `get` and `get_mut`).

## 5. Citation rule

1. A citation has a source, a locator and a `read` value: `direct` (the author of the spec read it), `via`
   (taken from another source, named in `via`) or `none` (no source text was read).
2. Never write an equation number, page, section, table, DOI or locator that you did not read. A missing
   locator is written `missing`. In the seed every citation is `read: none`: no paper or book was on the
   machine of the seed session.

## 5a. Source register

1. A new public function comes with its entry in `docs/bibliography/functions.toml` and its method
   section in `docs/methods/<module>.md` (form: `docs/bibliography/README.md`). `tools/bibliography.py
   --check` runs in the gate; `--write` makes the generated files.
2. A function whose only named source is a paid standard stays in the gap list with the reason "only a
   paid standard; closed by the owner's decision of 2026-12-25". Put a comment with the same words beside
   its code. Do not extend it. Write "the formula is published in ...", never that a paper makes a work
   public domain.

## 6. Quality rules

1. Rust API Guidelines, `rustfmt`, `clippy` with warnings as errors, standard names and layout.
2. The crate is `no_std` without the default feature `std`. It allocates nothing. All transcendental
   math goes through `libm` (through the `Float` trait), so results are bit-identical on every platform.
3. Every public item has a spec in `spec/` with the routes O, X and P, all three tested through
   `tests/common/` and the test file of the spec.
4. `tools/gate.sh` must end with the line `GATE GREEN` before you hand work in. It runs cargo `--offline
   --locked` and checks all required programs, Rust targets and language modules before it builds. A missing
   prerequisite prints `MISSING TOOL: name` and exits 1; no missing-tool check may skip.
5. Keep builds small and CPU-limited: `nice -n 10`, `-j 2` (the gate does this). Run no other project's
   tests.
6. Do not publish, push, or create remote repositories. The owner does the first publish.
7. The Go module `go/` ports the public API with the Go standard library only (no `require`, no `go.sum`); Go rows edit only `go/` (the document row also `docs/go.md` and `README.md`), may add up to 6 new files, keep the Go steps of `tools/gate.sh` green, write a lint exception only as `//nolint:<linter> // reason`, and write `T(x*y) + z` where a product feeds a sum.

8. The Perl dist `perl/` (Math::RiceMath::Stability) binds the C library with FFI::Platypus (its only runtime dependency; tests use Test2::V0); Perl rows edit only `perl/` (the document row also `docs/perl.md` and `README.md`), add at most 6 new files, keep the Perl steps of `tools/gate.sh` green, and write a lint exception only as `## no critic (Policy::Name) -- reason`.

9. The MATLAB/Octave functions (`ricemath.stability`) call the C library through one MEX gateway; `tools/matlab/gen_mex.py` writes `matlab/generated/` (never edit it by hand; a row that changes the C header reruns it); MATLAB rows edit only `matlab/` and that generator (the document row also `docs/matlab.md` and `README.md`), add at most 6 new files, keep the MATLAB steps of `tools/gate.sh` green, and write a lint exception only as `%| pragma Justify(mh_metric, "<metric>", "<reason>");` or `% mh:ignore_style -- <reason>`.

10. The XLL `excel-xll/` is C over the static library of `capi/` with its own Excel C API declarations (`excel-xll/src/xll_abi.h`); never add, read or copy a Microsoft SDK file; XLL rows edit only `excel-xll/` (the document row also `docs/excel-xll.md` and `README.md`), add at most 6 new files, keep the XLL steps of `tools/gate.sh` green, and write a lint exception only as `// NOLINT(<check>): <reason>` or `// cppcheck-suppress <id> ; <reason>`.

11. The Excel add-in `excel/` holds Office.js custom functions over the wasm wrapper (erasable TypeScript, no runtime dependency, namespace `STABILITY`); Excel rows edit only `excel/` (the document row also `docs/excel.md` and `README.md`), add at most 6 new files, keep every file prettier clean and the Excel steps of `tools/gate.sh` green, never run `npm install` in the gate, and write a lint exception only as `// eslint-disable-next-line <rule> -- <reason>`.

## 7. Where things are

| Path | Content |
|---|---|
| `PLAN.md` | Scope, design points, routes, rows, later work |
| `src/float.rs`, `src/error.rs`, `src/solve.rs` | The shared API: the float trait, the error type and input checks, the private bisection (seed; rows do not edit) |
| `src/euler.rs`, `src/secant.rs` | Euler buckling and the secant formula (seed; rows do not edit) |
| `src/<module>.rs` | One module per row; the stub doc names its row, signatures and method |
| `tests/common/` | Fixture reader and the replay helper (seed; rows do not edit) |
| `tests/fixtures/` | Generated reference values and their MANIFEST |
| `tools/oracle/` | The oracle formulas (mpmath), the float mirror (numpy) and the fixture generator |
| `tools/lint/` | Lint standard v1 files and `check_lints.py` |
| `spec/` | One spec per module |
| `docs/` | Generated reports (made by rows) |

## C library error details
The last argument of each fallible C function is caller-owned `detail`; null is allowed.
`rm_stability_error_kind`, `rm_stability_error_kind_name` and `rm_stability_version` omit it.
Use compact `Fault` errors and `finish` to write the complete detail once, after panic handling.
Write order: null checks, core call, outputs on success, detail, return code.
The code identifies the C argument position; `field` gives the core input name.
No error state is stored between calls; each call in progress uses its own struct.

## Ada library (`ada/`)
An Ada row may edit only `ada/`, its own test files and, if its text names it, `PLAN.md` or `docs/`.
Only the first Ada row edits `tools/gate.sh`. Build with `RICEMATH_ADA_OBJ=target/ada` so that the tree
stays clean. A lint exception is a `pragma Warnings (Off, "<text>", Reason => "<why>")` or a
`pragma Annotate (Gnatcheck, Exempt_On, "<rule>", "<why>")` on the smallest scope, with a reason of one
line. Never switch a warning off for a whole unit. A unit with float arithmetic has `SPARK_Mode => Off`
and a one-line reason.

The folders `kotlin`, `php`, `swift` and `vb` each have their package, their tests, their page and their own `gate.sh`. A task of one language changes only its folder and its generator in `tools/`.

## One file for each writer

Many tasks run side by side, and two tasks never write the same file. The folder NAME.d/ makes the file NAME.EXT:
`python3 -I tools/parts.py --write` joins `_frame.EXT` and the parts. Run it before you read a joined file or run a tool alone.
Never commit a joined file and never change a `_frame` file: write your own part. WRITER is the name of your module or language;
a later task for the same module uses the last part of its own task name. A part that says the same key as the frame replaces it.

| For | Your file |
|---|---|
| a source that was read | `PROVENANCE.d/WRITER.KEY.md` (one table row) and `docs/bibliography/works.d/WRITER.KEY.toml` |
| a remark on the sources | `PROVENANCE.d/WRITER.md` |
| the change log | `CHANGELOG.d/WRITER.md` (lines that start with `- `) |
| the register of the functions | `docs/bibliography/functions.d/WRITER.toml` |
| a function with no source | `docs/missing-citations.d/WRITER.txt` (`name<TAB>reason`; `-name` removes a line of another file) |
| lint exceptions | `tools/lint/baseline.d/WRITER.txt` (`PATH COUNT`; `-PATH` removes a line) |
| a gate step | `tools/gate.d/NN-WRITER.sh` |
| the rules of a language folder | `AGENTS.md` in that folder |

A Rust test that reads a joined file gets its text at run time from `python3 -I tools/parts.py --show NAME`
(`std::process::Command`, `current_dir` is `CARGO_MANIFEST_DIR`). It never uses `include_str!` or `read_to_string` on a joined file,
because `cargo test --offline` must also pass in a fresh clone where `tools/parts.py --write` never ran. A test that reads files outside
of the package gets a line `"!/tests/NAME.rs"` in `include` of Cargo.toml when it cannot pass in the package.

A function cites only works of its own WRITER, of `seed` or of the frame. When another module has the source already, write your
own file with the same KEY; the join keeps one. src/lib.rs, Cargo.toml, Cargo.lock, README.md, the pages in docs/ and this file have no part: only a
task whose text names the file changes it, and two such tasks never run at the same time. A task for a new module needs a task
before it that adds the empty module to src/lib.rs.
After a merge of the base that stops in a joined file or in a `_frame` file: take the side of the base (a joined file is not in
git), and put the lines that your branch added into your own part. In src/MODULE.rs of your module take the side of your branch.

## Number forms

Each public function with real numbers has the forms `name` (`f64`), `name_f32`, `name_u` (measured numbers) and `name_ratio` (integers of 32 and 64 bits and exact ratios). `tools/gen_number_forms.py --write MODULE` writes `name_f32` and `name_ratio` to `src/generated/` and the list to `docs/number-forms/MODULE.tsv`. Edit only the columns formula, example and reason of that list. Never edit a generated file. When you change a public function, run `--write` for its module, then `--join` when `docs/number-forms.tsv` exists.
In the files of tools/exact_scope.txt an exact number is a fraction of two integers, never rounded decimal text; `tools/check_exact_numbers.py` stops the gate on each other decimal literal. A task that adds a source file with new functions adds its path to tools/exact_scope.txt.
