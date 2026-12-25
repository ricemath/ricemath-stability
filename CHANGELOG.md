# Release notes

## Unreleased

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
- New plain-language pages in `docs/pages/` explain each function, its inputs, its result and when it gives an error.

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
