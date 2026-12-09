# MATLAB and Octave

## Status

The `ricemath.stability` functions call the static C library through one MEX
gateway. They are not published, including on File Exchange. The package gives
elastic mechanics values, with consistent units and angles in radians. See the
[function index](../README.md#find-a-function) for input domains and the
[C API](c-api.md) for status codes and error details.

The initial binding covers the 21 calculations listed below and `version`.
Later C exports are not yet bound; the fixture replay reports those gaps.

## Build with Octave

Use Octave 8 or later, `mkoctfile`, Cargo and Python 3. Run these commands from
the repository root. These are the gate's static-library and MEX build commands
(on Linux), with two Cargo jobs:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-stability-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_stability_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_stability_mex.mex
```

In Octave, from the same directory:

```octave
addpath(fullfile(pwd, 'matlab', 'src'), fullfile(pwd, 'matlab', 'generated'), ...
        fullfile(pwd, 'target', 'matlab'), fullfile(pwd, 'matlab', 'pkg'));
ricemath.stability.euler_load(200000, 1e6, 3000)
out_dir = tempname();
archive = build_pkg(out_dir, which('ricemath_stability_mex'));
pkg('install', '-local', archive);
pkg('load', 'ricemath-stability');
```

`build_pkg(out_dir, mex_file)` returns
`out_dir/ricemath-stability-0.1.1.tar.gz`. It stages everything under `out_dir`
and removes its staging directory on return, including on failure. Use a scratch
directory outside the checkout. The archive includes the helper and gateway
source from `matlab/src`, the generated namespace, the built MEX, `DESCRIPTION`,
an `INDEX` made from the generator's `--list`, and both licence files. `COPYING`
contains the MIT licence for Octave's package installer. No download is needed.

The archive contains a prebuilt MEX and is specific to its host architecture and
Octave ABI. Rebuild it on the destination platform. The builder is an Octave
packaging tool; MATLAB users add the source and generated paths directly.
After installation, start a fresh Octave session and use `pkg load
ricemath-stability` to select the installed copy. `pkg uninstall -local
ricemath-stability` removes it. The package test redirects both the prefix and
package list to a temporary folder in an isolated Octave process and removes
that folder with `onCleanup`.

## Build with MATLAB

Build the static C library as above. On Linux, in MATLAB from the repository root:

```octave
mex('-I./capi/include', '-I./matlab/src', '-I./matlab/generated', ...
    'matlab/src/mex_core.c', 'target/release/libricemath_stability_capi.a', ...
    '-ldl', '-lpthread', '-lm', '-outdir', 'target/matlab', ...
    '-output', 'ricemath_stability_mex');
addpath(fullfile(pwd, 'matlab', 'src'), fullfile(pwd, 'matlab', 'generated'), ...
        fullfile(pwd, 'target', 'matlab'));
```

Use a MATLAB-supported C compiler and the platform's library/linker options
on other systems. The gate does not run MATLAB: no MATLAB licence is available.
Under owner decision D54, `checkcode` and execution in licensed MATLAB are owner
steps. Octave's `%!test` blocks are run by Octave, not by MATLAB.

## API

Use `result = ricemath.stability.function(arguments)` for the throwing form, or
`[result, err] = ricemath.stability.function(arguments)` for the returned-error
form. On success `err` is `[]`. On a C error, `result` is `[]`, including for an
array with one failing element; partial values are not returned. `version()`
returns the C version string and has only one output.

Inputs are full real `double` or `single` arrays, with singleton expansion.
All-double inputs select the C double function. Any single input selects the
`_f32` C function and casts every input to single. Results retain that precision
and the expanded shape. Each scalar calculation returns a numeric array;
plate coefficient calls return a scalar struct whose `out_k` and `out_m` fields
are arrays of that shape. `out_m` is floating point, including in single precision.

The table lists each C double export; append `_f32` to select its C float peer.
MATLAB/Octave uses the same public name for both precisions.

| C export | MATLAB/Octave call (arguments in order) | Result fields |
|---|---|---|
| `rm_stability_amplification_end_moments` | `ricemath.stability.amplification_end_moments(p, beta)` | Numeric result |
| `rm_stability_amplification_point_load` | `ricemath.stability.amplification_point_load(p)` | Numeric result |
| `rm_stability_amplification_uniform_load` | `ricemath.stability.amplification_uniform_load(p)` | Numeric result |
| `rm_stability_euler_load` | `ricemath.stability.euler_load(e, i, l_eff)` | Numeric result |
| `rm_stability_euler_slenderness` | `ricemath.stability.euler_slenderness(e, stress)` | Numeric result |
| `rm_stability_euler_stress` | `ricemath.stability.euler_stress(e, slenderness)` | Numeric result |
| `rm_stability_flexural_torsional_load` | `ricemath.stability.flexural_torsional_load(px, py, pz, x0, y0, r0)` | Numeric result |
| `rm_stability_flexural_torsional_symmetric` | `ricemath.stability.flexural_torsional_symmetric(py, pz, h)` | Numeric result |
| `rm_stability_johnson_stress` | `ricemath.stability.johnson_stress(yield_stress, e, slenderness)` | Numeric result |
| `rm_stability_johnson_transition` | `ricemath.stability.johnson_transition(yield_stress, e)` | Numeric result |
| `rm_stability_k_braced` | `ricemath.stability.k_braced(ga, gb)` | Numeric result |
| `rm_stability_k_sway` | `ricemath.stability.k_sway(ga, gb)` | Numeric result |
| `rm_stability_ltb_length` | `ricemath.stability.ltb_length(e, g, iy, j, cw, m)` | Numeric result |
| `rm_stability_ltb_moment` | `ricemath.stability.ltb_moment(e, g, iy, j, cw, l, k, kw)` | Numeric result |
| `rm_stability_plate_critical_stress` | `ricemath.stability.plate_critical_stress(k, e, nu, t, b)` | Numeric result |
| `rm_stability_plate_k_biaxial` | `ricemath.stability.plate_k_biaxial(alpha, phi)` | `out_k`, `out_m` |
| `rm_stability_plate_k_compression` | `ricemath.stability.plate_k_compression(alpha)` | `out_k`, `out_m` |
| `rm_stability_rankine_stress` | `ricemath.stability.rankine_stress(yield_stress, e, slenderness)` | Numeric result |
| `rm_stability_secant_max_stress` | `ricemath.stability.secant_max_stress(sigma, e, slenderness, ecc)` | Numeric result |
| `rm_stability_secant_yield_stress` | `ricemath.stability.secant_yield_stress(yield_stress, e, slenderness, ecc)` | Numeric result |
| `rm_stability_torsional_load` | `ricemath.stability.torsional_load(e, g, j, cw, l_z, r0)` | Numeric result |
| `rm_stability_version` | `ricemath.stability.version()` | Version string |

Errors thrown by the calculation form have identifiers
`ricemath:stability:invalid_input`, `ricemath:stability:not_finite`,
`ricemath:stability:not_converged`, `ricemath:stability:null_pointer`,
`ricemath:stability:panic` or `ricemath:stability:unknown_error`.
The returned `err` struct includes `status` (the complete C code), `kind_name`
and `message`. It includes nonempty `field` and `reason` strings and the optional
`expected`, `found`, `index`, `expected_value` and `found_value` numeric fields
only when marked by the C detail mask. A root-search failure's `found` is the
step count. Error text is the Rust core's Display text for the three core kinds.
See [C error details](c-api.md#error-details) for the mask and argument positions.

Input type and shape validation occurs before the C call. Invalid types throw
`ricemath:stability:invalid_input` even in the two-output form; incompatible
shapes raise an array-expansion error. These validation errors do not produce
an `err` struct. Calls keep no shared last-error state.

## Bits

The gateway calls the Rust core through C without reimplementing a formula.
Double results have the native f64 bits; single results have the native f32 bits.
Selecting single rounds all inputs first. The core uses `libm` for transcendental
operations. The replay checks result bits (including signed zero), status codes
and core input field names against native Rust fixture results in both precisions.
The error tests also check the returned fields and messages against the throwing
form. This is equality with the native core in the selected precision, not
between single and double computations.

## Lint and tests

Run the declared gate from the repository root:

```sh
nice -n 10 tools/gate.sh
```

It checks generated files with `python3 -I tools/matlab/gen_mex.py --check`, runs
`mh_style matlab/`, `mh_lint matlab/` and `mh_metric --ci matlab/` when installed,
and checks the gateway with the C lint tools. Generated wrappers are excluded
from miss_hit by their generated configuration. Exception syntax is
`%| pragma Justify(mh_metric, "<metric>", "<reason>");` for metrics and
`% mh:ignore_style -- <reason>` for style, on the smallest relevant item.
No new exception is needed for this row.

The Octave step builds the MEX, produces native reference results, and runs all
`matlab/tests/test_*.m` files through `matlab/tests/run_tests.m`:

```sh
nice -n 10 cargo run --offline --locked -j 2 --quiet -p ricemath-stability-wasm --example fixture_results > target/matlab/fixture_results.tsv
RICEMATH_STABILITY_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"
```

`test_docs.m` compares the script and captured output with the blocks below,
reports a differing output line, and checks every function in `--list`.
`test_pkg.m` builds, installs, loads, calls and uninstalls the package without
repository binding paths in the child process. The Octave tests must finish in
under one minute. Missing optional tools are reported as `SKIPPED` by the gate;
a successful gate ends with `GATE GREEN`.

## Example

[`matlab/examples/example.m`](../matlab/examples/example.m) uses N and mm,
prints five calls from four modules with `%.12g`, and returns one error with
the two-output form. With the paths above, run
`eval(fileread('matlab/examples/example.m'))` from the repository root.

```matlab
% EXAMPLE Elastic mechanics in N and mm through the C library.
% Copyright (c) 2026 Kevin J. Rice
load_value = ricemath.stability.euler_load(200000, 1e6, 3000);
fprintf('euler_load: %.12g\n', load_value);
stress = ricemath.stability.secant_yield_stress(250, 200000, 100, 0.2);
fprintf('secant_yield_stress: %.12g\n', stress);
plate = ricemath.stability.plate_k_compression(2.4);
fprintf('plate_k_compression: k=%.12g m=%.12g\n', plate.out_k, plate.out_m);
factor = ricemath.stability.k_sway(1, 1);
fprintf('k_sway: %.12g\n', factor);
load_single = ricemath.stability.euler_load(single(200000), single(1e6), single(3000));
fprintf('euler_load_single: %.12g\n', load_single);
[result, err] = ricemath.stability.euler_load(-1, 1, 1);
fprintf('error: status=%.12g kind=%s field=%s\n', err.status, err.kind_name, err.field);
```

<!-- expected output of matlab/examples/example.m -->
```text
euler_load: 219324.542246
secant_yield_stress: 138.94493504
plate_k_compression: k=4.13444444444 m=2
k_sway: 1.31727510263
euler_load_single: 219324.578125
error: status=257 kind=invalid_input field=e
```
