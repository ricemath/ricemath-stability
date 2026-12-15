# Release notes

## Unreleased

- C library: a static and a shared library with a header file. It has every function for `f32` and `f64`. Build it from a checkout; it is not in a package registry. See `docs/c-api.md`.
- Perl, MATLAB and Octave, and Excel: wrappers around the C library. Build them from a checkout; they are not in a package registry.
- Go: a Go package in `go/`. Build it from a checkout, as `docs/go.md` shows. `go get` does not work yet.

## 0.1.2 (Rust and Python 2026-12-14)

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
