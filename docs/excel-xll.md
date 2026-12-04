# Excel XLL

## Status

The XLL supports **64-bit Excel for Windows only**. It is not signed and is not
published. It calls the Rust mechanics library through the static C library,
using `double` (f64). Results are elastic mechanics values in a consistent unit
system, not design strengths. There are no design-code factors.

## Which route

The Office.js add-in route, where available, serves Excel on the web, Mac and
Windows. This checkout has no Office.js add-in or `docs/excel.md`.
The XLL runs in Windows desktop Excel, needs no web server, and avoids web
round trips for large sheets. It is intended to be faster on large sheets;
this repository has no performance benchmark comparing the routes.
Both routes use the names `STABILITY.<ID>`, so load only one route at a time.

## Functions

Enter a worksheet formula such as `=STABILITY.EULER_LOAD(200000,1000000,3000)`.
Use the separator for your Excel locale. Arguments are listed in call order.
F means force, L means length, S means stress (F/L²), and 1 means dimensionless.
For example, N and mm give stress in N/mm² and moment in N·mm. Angles, where
applicable, are in radians. The C column names the f64 function in
[the C library](c-api.md); C output pointers and `detail` are not Excel arguments.

| Excel name | Arguments with units | C function | Result (units) |
|---|---|---|---|
| `STABILITY.EULER_LOAD` | e (S), i (L⁴), l_eff (L) | `rm_stability_euler_load` | Load (F) |
| `STABILITY.EULER_STRESS` | e (S), slenderness (1) | `rm_stability_euler_stress` | Stress (S) |
| `STABILITY.EULER_SLENDERNESS` | e (S), stress (S) | `rm_stability_euler_slenderness` | Slenderness (1) |
| `STABILITY.SECANT_MAX_STRESS` | sigma (S), e (S), slenderness (1), ecc (1) | `rm_stability_secant_max_stress` | Maximum stress (S) |
| `STABILITY.SECANT_YIELD_STRESS` | yield_stress (S), e (S), slenderness (1), ecc (1) | `rm_stability_secant_yield_stress` | Mean stress at first yield (S) |
| `STABILITY.K_BRACED` | ga (1), gb (1) | `rm_stability_k_braced` | Effective length factor (1) |
| `STABILITY.K_SWAY` | ga (1), gb (1) | `rm_stability_k_sway` | Effective length factor (1) |
| `STABILITY.AMPLIFICATION_UNIFORM_LOAD` | p (1) | `rm_stability_amplification_uniform_load` | Moment amplification (1) |
| `STABILITY.AMPLIFICATION_POINT_LOAD` | p (1) | `rm_stability_amplification_point_load` | Moment amplification (1) |
| `STABILITY.AMPLIFICATION_END_MOMENTS` | p (1), beta (1) | `rm_stability_amplification_end_moments` | Moment amplification (1) |
| `STABILITY.JOHNSON_TRANSITION` | yield_stress (S), e (S) | `rm_stability_johnson_transition` | Transition slenderness (1) |
| `STABILITY.JOHNSON_STRESS` | yield_stress (S), e (S), slenderness (1) | `rm_stability_johnson_stress` | Stress (S) |
| `STABILITY.RANKINE_STRESS` | yield_stress (S), e (S), slenderness (1) | `rm_stability_rankine_stress` | Stress (S) |
| `STABILITY.LTB_MOMENT` | e (S), g (S), iy (L⁴), j (L⁴), cw (L⁶), l (L), k (1), kw (1) | `rm_stability_ltb_moment` | Moment (F·L) |
| `STABILITY.LTB_LENGTH` | e (S), g (S), iy (L⁴), j (L⁴), cw (L⁶), m (F·L) | `rm_stability_ltb_length` | Span (L) |
| `STABILITY.PLATE_K_COMPRESSION` | alpha (1) | `rm_stability_plate_k_compression` | Horizontal pair [k, m] (1, 1) |
| `STABILITY.PLATE_K_BIAXIAL` | alpha (1), phi (1) | `rm_stability_plate_k_biaxial` | Horizontal pair [k, m] (1, 1) |
| `STABILITY.PLATE_CRITICAL_STRESS` | k (1), e (S), nu (1), t (L), b (L) | `rm_stability_plate_critical_stress` | Stress (S) |
| `STABILITY.TORSIONAL_LOAD` | e (S), g (S), j (L⁴), cw (L⁶), l_z (L), r0 (L) | `rm_stability_torsional_load` | Load (F) |
| `STABILITY.FLEXURAL_TORSIONAL_SYMMETRIC` | py (F), pz (F), h (1) | `rm_stability_flexural_torsional_symmetric` | Smaller coupled load (F) |
| `STABILITY.FLEXURAL_TORSIONAL_LOAD` | px (F), py (F), pz (F), x0 (L), y0 (L), r0 (L) | `rm_stability_flexural_torsional_load` | Smallest coupled load (F) |

There are no enum-valued UDF arguments. All inputs are numbers. `ecc` is the
secant eccentricity ratio, `ga, gb` are end stiffness ratios, `p = P/P_e`, and
`beta = M_A/M_B` with `abs(M_B)` the larger magnitude. For plates,
`alpha = a/b`, `phi = sigma_y/sigma_x`, and `m` is the half-wave count.
See the [function index and domains](../README.md#find-a-function) for the
mechanical assumptions and input limits. The two plate coefficient functions
return a 1-row, 2-column array; leave the adjacent cell available for spilling,
or use a two-cell array formula in Excel versions without dynamic arrays.

The adapter's ABI enums (not worksheet arguments) are pinned in
[`xll_abi.h`](../excel-xll/src/xll_abi.h):

| Enum | Number |
|---|---|
| xltypeNum | 1 |
| xltypeStr | 2 |
| xltypeErr | 16 |
| xltypeMulti | 64 |
| xltypeMissing | 128 |
| xlbitDLLFree | 16384 |
| xlerrValue | 15 |
| xlerrNum | 36 |
| xlretSuccess | 0 |
| xlSpecial, xlFree | 16384 |
| xlCoerce | 16386 |
| xlGetName | 16393 |
| xlfRegister | 149 |

## Errors

Invalid or nonfinite numeric inputs and a nonfinite result return `#NUM!`
(`xlerrNum = 36`). Other C-library failures, including failure to converge,
return `#VALUE!` (`xlerrValue = 15`). Excel performs argument coercion before
calling these numeric UDFs and may report its own type errors. The XLL does
not expose the C error-detail struct as a worksheet result.

## Build

From the repository root, with mingw-w64 (`x86_64-w64-mingw32-gcc`), the Rust
`x86_64-pc-windows-gnu` target and Wine installed, run the project gate:

```sh
nice -n 10 bash tools/gate.sh
```

The gate builds the C static library with:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release \
  --target x86_64-pc-windows-gnu -p ricemath-stability-capi
```

It obtains native link libraries from `cargo rustc --print native-static-libs`,
then uses MinGW to link `excel-xll/src/xll.c` and the static library into
`target/xll/ricemath_stability.xll`. It also builds `target/xll/harness.exe`.
The XLL needs no separately installed Rust C-library DLL. The gate has no
signing step or certificate placeholder. Its last line on success is
`GATE GREEN`; read any `SKIPPED` messages, since a missing compiler or Rust
target skips XLL builds and checks, and missing Wine skips execution.

## Install and unblock — owner steps

The owner performs these steps in Windows; the build does not install the add-in.

1. Copy `ricemath_stability.xll` to a trusted folder you control.
2. The add-in is **never code-signed** (owner decision D55). For a downloaded
   file, right-click the XLL, select **Properties**, tick **Unblock** if shown,
   and select **Apply**, then **OK**. Do this before adding it to Excel.
3. In 64-bit Excel for Windows, open **File > Options > Add-ins**. Select
   **Excel Add-ins** in **Manage**, select **Go**, then **Browse**. Choose the
   XLL and enable its checkbox.
4. Windows SmartScreen or Excel may warn about an unsigned add-in. Check the
   file's origin before proceeding. Local security policy may block it; the
   Unblock checkbox does not override an administrator's policy.
5. Enter the example formula above. To stop loading the add-in, clear its
   checkbox in the same Add-ins dialog.

## The declarations

[`excel-xll/src/xll_abi.h`](../excel-xll/src/xll_abi.h) contains the project's
own interface declarations for the public Excel C API reference layout.
They are own text, not copied Microsoft SDK code. No Microsoft SDK file is
in this tree, and the build does not fetch one. The declarations are covered
by the repository's MIT OR Apache-2.0 licence; no Microsoft SDK licence is
required for a bundled SDK file because none is bundled. This guide adds no
external reference citation or claim of a source-text review.

Compile-time size checks pin 64-bit pointers, 2-byte UTF-16 `XCHAR`, a type
field at byte offset 24 and a 32-byte `XLOPER12`. The union reserves 24 bytes
and has 8-byte alignment. These checks and the host harness constrain this
Windows ABI; they do not establish compatibility with 32-bit Excel.

## Lint and tests

The gate uses GCC C11 with `-O2` and these flags (warnings are errors):

```text
-Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow
-Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2
-Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer
```

Includes are `-Icapi/include -Iexcel-xll/src`. It runs clang-tidy with
`excel-xll/.clang-tidy`, warnings as errors, the MinGW target and system
headers; cppcheck uses `--platform=win64`, C11 and
`--enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr`.
Missing optional analyzers print `SKIPPED`. Exceptions use
`// NOLINT(<check>): <reason>` or `// cppcheck-suppress <id> ; <reason>`;
the repository lint baseline must not grow.

The harness supplies Excel's host callback without needing Excel. It checks
registration, scalar and array results, errors and lifecycle callbacks, and
replays the registered f64 fixture rows through exported UDFs. It reports
unregistered functions and skipped f32 rows explicitly. The gate generates
the replay input with the existing fixture-results example and runs:

```sh
WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all \
  WINEDLLOVERRIDES="mscoree,mshtml=" \
  wine target/xll/harness.exe target/xll/ricemath_stability.xll \
  target/xll/fixture_results.tsv tests/fixtures
```

Run this from the repository root: `docs/excel-xll.md` is read relative to that
folder. The Wine prefix stays in `target/xll/wine`; the DLL overrides disable
Wine's .NET and HTML components. The harness includes
[`docs.c`](../excel-xll/tests/docs.c), checks that every registered Excel id
has one function-table row, and compares the following block with results
from the loaded XLL. Missing documentation or an altered example fails the
harness; the first differing example line is printed with expected and found
text. The harness also prints replay diagnostics and its final failure count.

## Example

The example prints results from Euler, alignment and beam-column modules,
then an invalid Euler modulus. Numeric results use 12 significant digits.
With N and mm, the Euler result is in N; the other two are dimensionless.
Only the four example lines are compared with this block.

<!-- expected output of the XLL harness example -->
```text
STABILITY.EULER_LOAD(200000,1000000,3000): 219324.542246
STABILITY.K_SWAY(1,1): 1.31727510263
STABILITY.AMPLIFICATION_UNIFORM_LOAD(0.5): 2.02994462912
STABILITY.EULER_LOAD(-1,1000000,3000): #NUM!
```
