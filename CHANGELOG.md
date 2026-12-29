# Release notes

## Unreleased

- Gate: when `gprbuild` is missing, the Ada build, AUnit and uncertain steps of `tools/gate.sh` fail and name `gprbuild` (the package gprbuild must be installed) instead of printing SKIPPED and staying green. `tests/ada_uncertain.rs` checks this with a PATH that has no gprbuild. No result, tolerance or test changes.
- Pages: new pages for Kotlin, PHP, Swift and Visual Basic (packages in preparation); the Languages line links to them; `tools/gate.sh` has a step for each language; `tools/check_pages.py` accepts a page marked `<!-- package: in preparation -->` without functions.
- C library: the shared library now names itself (`lib<name>.so` on Linux, `@rpath/lib<name>.dylib` on macOS), so a program that links with it starts on another machine, not only on the build machine.
- CI: the `emulated` job of `release-ci.yml` sets `CROSS_CONFIG` to `.github/cross.toml` for every step, so each `cross test` step has the settings file (s390x and powerpc64le use the `native` runner). The QEMU handler step (tonistiigi/binfmt) comes before the first `cross test`. `tools/check_cross_settings.py` (run by `tools/gate.sh`) fails when a `cross test` step has no settings, the binfmt step is late, or a matrix target has no table or a missing `native` runner. This run had no network, so the workflow was not started; the next platform run is the proof.
- Tests: the `f64` to `f32` rounding test in `src/float.rs` checks a NaN input only as a NaN; the sign and payload of a NaN from a conversion are not fixed (RISC-V gives `0x7fc00000`, x86-64 gives `0xffc00000` for `0xfff0000000000001`). Other inputs still compare bits. A new test checks that a NaN gives a NaN and that `-0.0` keeps its sign. No result or test is changed.
- Package test: `tools/gate.sh` and `release-ci.yml` (jobs native, musl, emulated) run `cargo test` in the unpacked crate package; `Cargo.toml` `include` leaves out the repository tests (ada, cobol, fortran, excel_xll, matlab coverage, `repo_plain_api_docs`, `repo_doc_links`, Python and R feature tests), which still run in the gate; the C string compare builds for i8 and u8 targets. No change in `src/`, tolerances or reference values.
- Gate: `tools/gate.sh` puts `$HOME/.local/opt/gnatcheck/gate-bin` first on PATH when it exists, so `Ada: gnatcheck` runs where the tool is installed (the SKIPPED line stays when it is not found). `ada/gnatcheck.rules` uses the rule name `Metrics_Cyclomatic_Complexity:20` (the old name was unknown to gnatcheck); the rule file is passed by absolute path. `Amplification_End_Moments` (beam-column, uncertain overload) is split into two private helpers to meet the limit of 20. When gprbuild is found, a missing AUnit is an error that names AUnit; `/usr/share/gpr` is added to `GPR_PROJECT_PATH` for the AUnit build. No result, tolerance or public name changes.
- Rust API (for release 0.2.0; the package version does not change): `uncertain::{Measured, Warning, WarningKind, Uncertain, Unavailable, Field}` are now the shared types of `ricemath-core` (`ricemath_core::measured`), so a measured value goes between the ricemath libraries with no conversion. `uncertain::Fraction` is exported, so `Measured::from_fraction` is usable. `Measured::new` now returns the shared `num_core::measured::UncertainError`; the local `UncertainError` has `From` for it, with the same texts. `WarningKind` has one more variant, `OutsideCalibration`. The `_u` and `_propagate` functions, all results, warnings and error texts, and the C, wasm and Python interfaces do not change. The library depends on the checked copy `vendor/generated/num-core/` through `[patch.crates-io]`; `tools/check_core_snapshot.py` checks it in the gate.
- CI: the `gate` workflow runs on push only for `main`, `dev-*` and `release/**` branches and on tags, and on pull requests; task branches are gated on the developer's computer before merge, and a new push cancels the older gate run of the same ref except for tags and release branches.
- Gate: a failed `Ada: gnatcheck` step prints the file, line, column and rule text of each finding from `gnatcheck.out` (in the Ada object folder) and deletes an old `gnatcheck.out` before it runs; when no finding is found, it prints the gnatcheck output and the path it looked for.
- Fortran, MATLAB and Octave: every function of the C library has a wrapper, and every function with a `_propagate` form has an uncertain form. Fortran: `fortran/gen_fortran.py` writes `ricemath_stability_uncertain.f90`. MATLAB: `tools/matlab/gen_mex.py` binds all functions (19 more). New coverage tests `tests/fortran_uncertain_coverage.rs` and `tests/matlab_coverage.rs` are in the gate.
- Tests: `cargo test` passes on a computer with only Rust. A test that needs `cc`, `c++`, `bash`, `gfortran`, `gprbuild` or `cobc` prints a SKIP line when the program is missing (`tests/tool_present/mod.rs`); with `RICEMATH_REPO_TESTS=1`, which `tools/gate.sh` exports before the first `cargo test`, a missing program is an error.
- C#: `Measured` overloads with the same name for every in-scope `Stability` method, returning `UncertainResult` (`Value`, `StdDev`, `Gradient`, `Warnings`, `IsAvailable`), the lower-level `Stability.Propagate`, and the new error kinds `Jump` and `Unavailable`. Plain calls do not change. The overloads are generated by `tools/gen_csharp_uncertain.py`; the tests replay `tests/data/uncertain_reference.tsv` and check the example of `csharp/README.md`.
- Ada: uncertain forms for `Stepped_Column_Factor`, `Secant_Max_Stress`, `Secant_Yield_Stress`, `Secant_Max_Stress_Unequal` and `Secant_Yield_Stress_Unequal`, and a coverage test in the gate (`tests/ada_uncertain_coverage.rs`) that fails when a function with a `_u` or `_propagate` form in the C header has no uncertainty form in `ada/` and no reason in its short list (empty today). The user page `docs/ada.md` shows a plain call and a call with an uncertainty for each new function. Plain calls do not change.
- Excel: a coverage test in the gate (`tests/excel_xll_uncertain_coverage.rs`) fails when a function with a `_u` or `_propagate` form in the C header has no `_U` worksheet function in `excel-xll/` and no reason in its short list (empty today). The user page `docs/excel-xll.md` gives a plain call and a call with uncertainty for each `_U` function.
- R: the gate builds and installs the package from `r/` into a temporary library and runs all testthat tests (`r/check.sh`); a missing `Rscript` or `testthat` is an error.
- R: every function also accepts S3 uncertain objects (found by `nominal(x)` and `std_dev(x)` methods, with an optional `covariance(x, y)`) mixed with plain numbers, with caller operators, a classed `ricemath_stability_near_limit` warning and an `unavailable` element on paired results. The new page `r/README.md` shows both calls. Plain calls do not change.
- Python: the workflow `wheels.yml` builds a source package that needs no built C library (the pyo3 module file keeps the C exports; `tools/gen_keep.py` writes the list) and wheels for free-threaded Python 3.14t (feature `free-threaded`). Their artifacts are named `extra-...`, so `publish` does not take them.
- COBOL: the user page `cobol/README.md`, the example `cobol/example/column.cob`, and the gate runs the error test and the replay of all fixtures (`bash cobol/run.sh replay`). The test dispatch passes `COMP-1` inputs of long names correctly.
- C release: archives for Windows on ARM64 and for x86-64-v3 and x86-64-v4 on Linux and Windows. The normal archives stay baseline.
- COBOL: calls with the ending `-U` (for example `RM-EULER-LOAD-U`) take a value and a standard deviation for each input and call the C `_propagate` functions. A note field and the call `RM-STABILITY-NOTE-TEXT` give the text `near_limit: <input>` or `unavailable: <reason>`. Plain calls do not change. The `f32` forms are not in COBOL yet. Example: `cobol/example/uncertain.cob`.
- Java: `Measured` overloads with the same name for every in-scope `Stability` method, returning `UncertainResult` (value, std_dev, gradient, `near_limit` warnings). New tests check plain `double` and `float` calls and replay `tests/data/uncertain_reference.tsv`. Plain calls do not change.
- Python: every function with a C `_propagate` form also accepts objects with `nominal` and `std_dev` attributes, with caller arithmetic, `NearLimitWarning` and an `unavailable` mapping on paired results. Plain calls do not change.

- Fortran: the module `ricemath_stability_uncertain` adds `type(measured)`, `type(measured_result)`, an optional correlation matrix and `rm_stability_note_image` under the plain names of `rm_stability_euler_load`, `rm_stability_euler_stress` and `rm_stability_euler_slenderness`. The other Fortran functions follow. Plain calls do not change.

- Ada: `Measured` inputs, a result with std_dev, gradient and note, and `Image` of the note for `Euler_Load`, `Euler_Stress` and `Euler_Slenderness`. The other Ada functions follow. Plain calls do not change.

- Ada: the machine epsilon is now `Real'Model_Epsilon` (it was `Real'Epsilon`, which is 8 times too large for `Float` and 4 times for `Long_Float`). Stop rules and tolerances that use it get tighter, so a few results near a tolerance can change in the last digits.

- Rust: measured inputs and uncertainty propagation for the five Euler functions, including separate foundation load and mode availability. Secant and alignment uncertainty forms remain pending.

- C library: optional `_propagate` and `_propagate_f32` exports with correlations, full gradients and seam notes, declared in `ricemath_stability_uncertain.h`.
- C library: optional measured calls `rm_stability_<name>_u` and `_f32_u` for every scoped function, with measured inputs and outputs in the plain order. See "Numbers with an uncertainty" in `docs/c-api.md`.
- C library: a static and a shared library with a header file. It has every function for `f32` and `f64`. Build it from a checkout; it is not in a package registry. See `docs/c-api.md`.
- Perl, MATLAB and Octave, and Excel: wrappers around the C library. Build them from a checkout; they are not in a package registry.
- Go: a Go package in `go/`. Build it from a checkout, as `docs/go.md` shows. `go get` does not work yet.

## 0.1.2 (Rust and Python 2026-12-14)

- JavaScript and TypeScript (npm) 0.1.2: 2026-12-17
- Go 0.1.2: 2026-12-17
- Perl (CPAN) 0.1.2: 2026-12-17
- C library archives 0.1.2: 2026-12-17
- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- Rust: new batch functions `euler_load_batch`, `euler_stress_batch` and `euler_slenderness_batch` take slices and write a slice of results. Each lane has the same bits, or the same error, as the plain function. `batch_kernel` gives the name of the kernel and `batch_force_scalar` is a test hook. Slices of different lengths give the error `BatchError`. New feature `simd`, off by default: with it, the batch functions use AVX2 or NEON when the processor has it, with the same results.
- Python: `pyrmathstability` 0.1.2 has the new pages.
- No change to the other functions or their results.

## 0.1.1 (Rust 2026-12-08, Python 2026-12-11, JavaScript 2026-12-12)

- Rust: `ricemath-stability` 0.1.1 on crates.io (2026-12-08). It has the same functions as 0.1.0.
- Python: first release, `pyrmathstability` 0.1.1 on PyPI (2026-12-11). It has every function for `f64` and `f32`.
- JavaScript and TypeScript: first release, `@ricemath/stability` 0.1.1 on npm (2026-12-12). It uses a WebAssembly module and has every function for `f64` and `f32`.

## 0.1.0 (2026-12-08)

First release of the Rust crate `ricemath-stability` on crates.io. Every function works for `f32` and `f64`:

- Euler column buckling: `euler_load`, `euler_stress`, `euler_slenderness`.
- Columns with an offset load: `secant_max_stress`, `secant_yield_stress`.
- Column stress by yield and slenderness: `johnson_transition`, `johnson_stress`, `rankine_stress`.
- Frame effective length: `k_braced`, `k_sway`.
- Twisting: `torsional_load`, `flexural_torsional_symmetric`, `flexural_torsional_load`.
- Beam sideways buckling: `ltb_moment`, `ltb_length`.
- Plate buckling: `plate_k_compression`, `plate_k_biaxial`, `plate_critical_stress`.
- Beam-columns: `amplification_uniform_load`, `amplification_point_load`, `amplification_end_moments`.
- A validation report, `docs/validation-report.json`, gives the number of test rows and the largest error of each function, for `f64` and `f32`.
