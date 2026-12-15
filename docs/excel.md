# Excel add-in (Office.js)

The folder `excel/` holds an Excel add-in with custom functions. Each function calls the WebAssembly
module of `wasm/` (see `docs/wasm.md`) through the JavaScript wrapper. All 40 functions are in the
namespace `STABILITY`, for example `=STABILITY.EULER_LOAD(E, I, L)`. This is a different path from the
XLL add-in of `docs/excel-xll.md`.

## Status

Nothing is published: not to AppSource, not to npm. The add-in runs from a local build that the owner
sideloads. The XLL chain follows in later rows.

## Functions

All functions use double precision only. A function with several results returns one row, and Excel
spills it into the cells to the right. The columns are the Excel name, the arguments with their units
and ranges, and the Rust function of the crate root that the call reaches (the wasm module name).

| Excel name | Arguments | Rust function |
| --- | --- | --- |
| `STABILITY.EULER_LOAD` | `e`: Modulus of elasticity, a stress, finite and positive; `i`: Second moment of area about the axis of bending, length to the fourth power, positive; `lEff`: Effective length K L, a length, positive | `euler_load` |
| `STABILITY.STEPPED_COLUMN_FACTOR` | `e`: Modulus of elasticity, a stress, positive; `i1`: Second moment of area of segment 1 (fixed base), positive; `l1`: Length of segment 1, positive; `n1`: Reference compressive force in segment 1, positive; `i2`: Second moment of area of segment 2 (free top), positive; `l2`: Length of segment 2, positive; `n2`: Reference compressive force in segment 2, positive | `stepped_column_factor` |
| `STABILITY.EULER_LOAD_FOUNDATION` | `e`: Modulus of elasticity, a stress, positive; `i`: Second moment of area, length to the fourth power, positive; `l`: Column length, positive; `kF`: Foundation force per length per deflection, zero or positive | `euler_load_foundation` |
| `STABILITY.EULER_STRESS` | `e`: Elastic modulus, a stress, finite and positive; `slenderness`: Slenderness L_eff / r, dimensionless, finite and positive | `euler_stress` |
| `STABILITY.EULER_SLENDERNESS` | `e`: Elastic modulus, stress units, finite and positive; `stress`: Target stress, same units as e, finite and positive | `euler_slenderness` |
| `STABILITY.SECANT_MAX_STRESS` | `sigma`: Average stress P / A, finite and nonnegative, below Euler stress; `e`: Elastic modulus, same stress units as sigma, finite and positive; `slenderness`: L_eff / r, dimensionless, finite and positive; `ecc`: Eccentricity ratio e_load c / r^2, dimensionless, finite and nonnegative | `secant_max_stress` |
| `STABILITY.SECANT_YIELD_STRESS` | `yield_stress`: Yield stress, finite and positive; `e`: Elastic modulus, same stress units as yield_stress, finite and positive; `slenderness`: L_eff / r, dimensionless, finite and positive; `ecc`: Eccentricity ratio e_load c / r^2, dimensionless, finite and positive | `secant_yield_stress` |
| `STABILITY.SECANT_MAX_STRESS_UNEQUAL` | `sigma`: Average stress P / A, finite and nonnegative, below Euler stress; `e`: Elastic modulus, same stress units as sigma, finite and positive; `slenderness`: L_eff / r, dimensionless, finite and positive; `ecc_a`: Signed end A eccentricity ratio e_a c / r^2, dimensionless, finite with /ecc_a/ <= ecc_b; `ecc_b`: Signed end B eccentricity ratio e_b c / r^2, dimensionless, finite and nonnegative | `secant_max_stress_unequal` |
| `STABILITY.SECANT_YIELD_STRESS_UNEQUAL` | `yield_stress`: Yield stress, finite and positive; `e`: Elastic modulus, same stress units as yield_stress, finite and positive; `slenderness`: L_eff / r, dimensionless, finite and positive; `ecc_a`: Signed end A eccentricity ratio e_a c / r^2, dimensionless, finite with /ecc_a/ <= ecc_b; `ecc_b`: Signed end B eccentricity ratio e_b c / r^2, dimensionless, finite and nonnegative | `secant_yield_stress_unequal` |
| `STABILITY.K_BRACED` | `ga`: End A column-to-beam sum(E I / L) ratio, dimensionless, finite and positive; `gb`: End B column-to-beam sum(E I / L) ratio, dimensionless, finite and positive | `k_braced` |
| `STABILITY.K_SWAY` | `ga`: End A column-to-beam sum(E I / L) ratio, dimensionless, finite and positive; `gb`: End B column-to-beam sum(E I / L) ratio, dimensionless, finite and positive | `k_sway` |
| `STABILITY.G_FOR_K_BRACED` | `k`: Target effective length factor, dimensionless, finite in (1/2, 1), giving positive G; `gb`: Other end restraint ratio, dimensionless, finite and positive | `g_for_k_braced` |
| `STABILITY.G_FOR_K_SWAY` | `k`: Target effective length factor, dimensionless, finite above 1, giving positive G; `gb`: Other end restraint ratio, dimensionless, finite and positive | `g_for_k_sway` |
| `STABILITY.STABILITY_FUNCTIONS` | `p`: Load ratio P / P_e, dimensionless, finite in [0, 4) | `stability_functions` |
| `STABILITY.AMPLIFICATION_UNIFORM_LOAD` | `p`: Load ratio P / P_e, dimensionless, finite in [0, 1) | `amplification_uniform_load` |
| `STABILITY.AMPLIFICATION_POINT_LOAD` | `p`: Load ratio P / P_e, dimensionless, finite in [0, 1) | `amplification_point_load` |
| `STABILITY.AMPLIFICATION_END_MOMENTS` | `p`: Load ratio P / P_e, dimensionless, finite in [0, 1); `beta`: End moment ratio M_A / M_B with larger absolute M_B, dimensionless, finite in [-1, 1] | `amplification_end_moments` |
| `STABILITY.AMPLIFICATION_FIXED_UNIFORM_END` | `p`: Load ratio P / P_e using pinned Euler load, dimensionless, finite in [0, 4) | `amplification_fixed_uniform_end` |
| `STABILITY.AMPLIFICATION_FIXED_UNIFORM_MID` | `p`: Load ratio P / P_e using pinned Euler load, dimensionless, finite in [0, 4) | `amplification_fixed_uniform_mid` |
| `STABILITY.AMPLIFICATION_FIXED_POINT_LOAD` | `p`: Load ratio P / P_e using pinned Euler load, dimensionless, finite in [0, 4) | `amplification_fixed_point_load` |
| `STABILITY.DEFLECTION_AMPLIFICATION_UNIFORM_LOAD` | `p`: Load ratio P / P_e, dimensionless, finite in [0, 1) | `deflection_amplification_uniform_load` |
| `STABILITY.DEFLECTION_AMPLIFICATION_POINT_LOAD` | `p`: Load ratio P / P_e, dimensionless, finite in [0, 1) | `deflection_amplification_point_load` |
| `STABILITY.DEFLECTION_AMPLIFICATION_FIXED_UNIFORM_LOAD` | `p`: Load ratio P / P_e using pinned Euler load, dimensionless, finite in [0, 4) | `deflection_amplification_fixed_uniform_load` |
| `STABILITY.DEFLECTION_AMPLIFICATION_FIXED_POINT_LOAD` | `p`: Load ratio P / P_e using pinned Euler load, dimensionless, finite in [0, 4) | `deflection_amplification_fixed_point_load` |
| `STABILITY.JOHNSON_TRANSITION` | `yield_stress`: Yield stress, same stress units as e, finite and positive; `e`: Elastic modulus, stress units, finite and positive | `johnson_transition` |
| `STABILITY.JOHNSON_STRESS` | `yield_stress`: Yield stress, same stress units as e, finite and positive; `e`: Elastic modulus, stress units, finite and positive; `slenderness`: L_eff / r, dimensionless, finite and nonnegative | `johnson_stress` |
| `STABILITY.RANKINE_STRESS` | `yield_stress`: Yield stress, same stress units as e, finite and positive; `e`: Elastic modulus, stress units, finite and positive; `slenderness`: L_eff / r, dimensionless, finite and nonnegative | `rankine_stress` |
| `STABILITY.TANGENT_MODULUS` | `e`: Elastic modulus, stress units, finite and positive; `sigma_02`: Reference stress at 0.002 offset strain, same units as e, finite and positive; `n`: Ramberg-Osgood exponent, dimensionless, finite and greater than 1; `sigma`: Applied stress, same units as e, finite and nonnegative | `tangent_modulus` |
| `STABILITY.TANGENT_MODULUS_STRESS` | `e`: Elastic modulus, stress units, finite and positive; `sigma_02`: Reference stress at 0.002 offset strain, same units as e, finite and positive; `n`: Ramberg-Osgood exponent, dimensionless, finite and greater than 1; `slenderness`: L_eff / r, dimensionless, finite and positive | `tangent_modulus_stress` |
| `STABILITY.LTB_MOMENT` | `e`: Elastic modulus, stress units, finite and positive; `g`: Shear modulus, same stress units as e, finite and positive; `iy`: Lateral second moment of area, length^4, finite and positive; `j`: Torsion constant, length^4, finite and positive; `cw`: Warping constant, length^6, finite and nonnegative; `l`: Span between lateral supports, length units, finite and positive; `k`: Lateral bending effective length factor, dimensionless, finite and positive; `kw`: Warping effective length factor, dimensionless, finite and positive | `ltb_moment` |
| `STABILITY.LTB_LENGTH` | `e`: Elastic modulus, stress units, finite and positive; `g`: Shear modulus, same stress units as e, finite and positive; `iy`: Lateral second moment of area, length^4, finite and positive; `j`: Torsion constant, length^4, finite and positive; `cw`: Warping constant, length^6, finite and nonnegative; `m`: Target moment, force times length, finite and positive | `ltb_length` |
| `STABILITY.LTB_MOMENT_MONOSYMMETRIC` | `e`: Elastic modulus, stress units, finite and positive; `g`: Shear modulus, same stress units as e, finite and positive; `iy`: Lateral second moment of area, length^4, finite and positive; `j`: Torsion constant, length^4, finite and positive; `cw`: Warping constant, length^6, finite and nonnegative; `beta_x`: Signed monosymmetry parameter, length units, finite; `l`: Span between lateral supports, length units, finite and positive | `ltb_moment_monosymmetric` |
| `STABILITY.PLATE_K_COMPRESSION` | `alpha`: Length-to-width ratio a / b, dimensionless, finite and positive | `plate_k_compression` |
| `STABILITY.PLATE_K_BIAXIAL` | `alpha`: Length-to-width ratio a / b, dimensionless, finite and positive; `phi`: Transverse-to-longitudinal stress ratio, dimensionless, finite and at most 2 | `plate_k_biaxial` |
| `STABILITY.PLATE_CRITICAL_STRESS` | `k`: Buckling coefficient, dimensionless, finite and positive; `e`: Elastic modulus, stress units, finite and positive; `nu`: Poisson ratio, dimensionless, finite in (-1, 1/2]; `t`: Plate thickness, length units, finite and positive; `b`: Plate width, same length units as t, finite and positive | `plate_critical_stress` |
| `STABILITY.PLATE_K_COMPRESSION_CLAMPED` | `alpha`: Length-to-width ratio a / b, dimensionless, finite and positive | `plate_k_compression_clamped` |
| `STABILITY.PLATE_K_COMPRESSION_FREE_EDGE` | `alpha`: Length-to-width ratio a / b, dimensionless, finite and positive; `nu`: Poisson ratio, dimensionless, finite in [0, 1/2]; lowest root must be supported | `plate_k_compression_free_edge` |
| `STABILITY.TORSIONAL_LOAD` | `e`: Elastic modulus, stress units, finite and positive; `g`: Shear modulus, same stress units as e, finite and positive; `j`: Torsion constant, length^4, finite and positive; `cw`: Warping constant, length^6, finite and nonnegative; `l_z`: Effective torsional length, length units, finite and positive; `r0`: Polar radius about the shear centre, length units, finite and positive | `torsional_load` |
| `STABILITY.FLEXURAL_TORSIONAL_SYMMETRIC` | `py`: Euler flexural load, force units, finite and positive; `pz`: Pure torsional load, same force units as py, finite and positive; `h`: Coupling ratio 1 - y0^2 / r0^2, dimensionless, finite in (0, 1] | `flexural_torsional_symmetric` |
| `STABILITY.FLEXURAL_TORSIONAL_LOAD` | `px`: Principal-axis Euler load, force units, finite and positive; `py`: Other principal-axis Euler load, same force units as px, finite and positive; `pz`: Pure torsional load, same force units as px, finite and positive; `x0`: Signed shear centre offset, length units, finite; `y0`: Signed shear centre offset, same length units as x0, finite; `r0`: Polar radius about shear centre, same length units, finite and positive with r0^2 > x0^2 + y0^2 | `flexural_torsional_load` |

## Errors

The add-in turns an error of the library into an Excel error with a message.

| Status of the library | Excel error |
| --- | --- |
| `invalid_input` | `#NUM!` |
| `not_finite` | `#NUM!` |
| `not_converged` | `#NUM!` |
| any other status (a wrong call) | `#VALUE!` |

The message is the text `<code> input <name>: <reason>`. Excel shows it when you hover over the cell,
for example `invalid_input input l_eff: must be finite and greater than 0`.

## How it works

- One shared runtime page, `excel/src/functions.html`, loads the wasm module once and gives it to every
  function with `setEngine`.
- The file `excel/generated/functions.json` is generated from the JSDoc of `excel/src/functions.ts`
  (`@customfunction`, `@param`, `@returns`). The gate checks that it is current.
- The Rust code is the crate itself. The module `wasm/` exports the calls, and the wrapper
  `wasm/js/stability.js` turns them into JavaScript functions. The add-in has no numeric code of its own.

## Build and sideload

These steps are owner steps. The gate does not run them. The URLs in the manifest are placeholders.

1. Build the add-in files: `node excel/tools/addin.mjs build target/excel/dist`.
2. Serve the folder `target/excel/dist` over HTTPS on `localhost:3000` (a local certificate that Excel
   trusts).
3. In Excel, use Insert > Add-ins > Upload My Add-in and choose `excel/manifest.xml`.
4. As an owner check, run the online `office-addin-manifest validate` on the manifest.

## Lint and tests

The gate runs these steps for `excel/`:

- `node excel/tools/addin.mjs functions-json --check` and `check-manifest`.
- `tsc` with `--strict` and `--erasableSyntaxOnly` on the sources and the tests.
- `eslint --max-warnings 0` and `prettier --check`.
- The tests `excel/tests/*.test.ts` with `node --test`. They need no Excel. They replay the fixtures
  through the wasm module and compare the bits with the native build.
- The build of the add-in files.

The host tools are in a prefix. Install them once:

```sh
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
```

An exception of a lint has a rule and a reason, on one line:
`// eslint-disable-next-line <rule> -- <reason>`. The gate rejects any other form.

## Example

The program `excel/examples/example.ts` takes the path of the wasm module and prints some cells as an
Excel user sees them: five values with 12 significant digits and three error cells. The test
`excel/tests/docs.test.ts` runs it and compares the output with the block below.

<!-- expected output of excel/examples/example.ts -->
```text
=STABILITY.EULER_LOAD(200000, 1000000, 3000) -> 219324.542246
=STABILITY.EULER_STRESS(200000, 80) -> 308.425137534
=STABILITY.K_BRACED(1, 2) -> 0.813262581500
=STABILITY.JOHNSON_TRANSITION(250, 200000) -> 125.663706144
=STABILITY.K_SWAY(1, 2) -> 1.44854591107
=STABILITY.EULER_LOAD(200000, 1000000, -3000) -> #NUM! invalid_input input l_eff: must be finite and greater than 0
=STABILITY.EULER_STRESS(200000, NaN) -> #NUM! invalid_input input slenderness: must be finite
=STABILITY.EULER_LOAD(200000, 1000000, 3000) with a wrong call -> #VALUE! bad_call: too many values
```

The source:

```ts
import { readFileSync } from "node:fs";
import { STATUS, StabilityError, load } from "../../wasm/js/stability.js";
import { call, setEngine } from "../src/engine.ts";
import * as fn from "../src/functions.ts";

/** One cell: the formula as typed and a function that gives its value. */
interface Cell {
  formula: string;
  value: () => number;
}

const cells: Cell[] = [
  {
    formula: "=STABILITY.EULER_LOAD(200000, 1000000, 3000)",
    value: () => fn.euler_load(200000, 1000000, 3000),
  },
  { formula: "=STABILITY.EULER_STRESS(200000, 80)", value: () => fn.euler_stress(200000, 80) },
  { formula: "=STABILITY.K_BRACED(1, 2)", value: () => fn.k_braced(1, 2) },
  {
    formula: "=STABILITY.JOHNSON_TRANSITION(250, 200000)",
    value: () => fn.johnson_transition(250, 200000),
  },
  { formula: "=STABILITY.K_SWAY(1, 2)", value: () => fn.k_sway(1, 2) },
  {
    formula: "=STABILITY.EULER_LOAD(200000, 1000000, -3000)",
    value: () => fn.euler_load(200000, 1000000, -3000),
  },
  {
    formula: "=STABILITY.EULER_STRESS(200000, NaN)",
    value: () => fn.euler_stress(200000, Number.NaN),
  },
  {
    formula: "=STABILITY.EULER_LOAD(200000, 1000000, 3000) with a wrong call",
    value: () =>
      call(() => {
        const detail = { input: "", reason: "too many values" };
        throw new StabilityError(STATUS.BAD_CALL, "bad_call", detail);
      }),
  },
];

const path = process.argv[2];
if (path === undefined) {
  throw new Error("usage: example.ts <path of the wasm module>");
}
setEngine(await load(readFileSync(path)));

const lines: string[] = [];
for (const cell of cells) {
  try {
    lines.push(`${cell.formula} -> ${cell.value().toPrecision(12)}`);
  } catch (error) {
    lines.push(`${cell.formula} -> ${error instanceof Error ? error.message : String(error)}`);
  }
}
console.log(lines.join("\n"));
```
