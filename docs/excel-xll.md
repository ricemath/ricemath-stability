# ricemath-stability, for Excel

**Languages:** [Rust](https://github.com/ricemath/ricemath-stability/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-stability/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-stability/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-stability/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-stability/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-stability/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-stability/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-stability/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-stability/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-stability/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-stability/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-stability/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-stability/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-stability/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-stability/blob/main/docs/excel-xll.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-stability/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-stability/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-stability/blob/main/docs/pages/under-construction.md#vb)

ricemath-stability is a library of small calculations for slim parts that can bend, twist or buckle. Buckling means that a part under push suddenly bends away, even when the material is still strong. A thin ruler that you push on its ends does this. Engineers who design columns, beams, steel frames and thin plates need these numbers. So do students and people who write tools for them. You give the library sizes, material values and loads, and it gives back a force, a stress or a length. For example, you give the stiffness of a steel column and its length, and `euler_load` tells you the force at which the column starts to bend sideways. The library has no design rules and no safety factors: it gives the pure physical values.

This page is about the Excel functions `STABILITY.<NAME>`. You type them in a cell as a formula. This repository has one route today: an XLL add-in for 64-bit Excel for Windows. An XLL is a file that adds worksheet functions to desktop Excel. The XLL calls the C library. It is not signed and is in no registry.

An Office add-in (the web route) would also serve Excel on the web and on Mac. This repository has no Office add-in today. Choose the XLL. If an Office add-in appears later, it will use the same names, so load only one route at a time. This page is the one page for all functions.

## Install

Build the XLL from a checkout, then add it to Excel. It needs 64-bit Excel for Windows. Other Excel versions are not supported.

### Build the XLL

From the repository root, use mingw-w64 (`x86_64-w64-mingw32-gcc`) and the Rust
`x86_64-pc-windows-gnu` target. Build the C static library with:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release \
  --target x86_64-pc-windows-gnu -p ricemath-stability-capi
```

It obtains native link libraries from `cargo rustc --print native-static-libs`,
then uses MinGW to link `excel-xll/src/xll.c` and the static library into
`target/xll/ricemath_stability.xll`.
The XLL needs no separately installed Rust C-library DLL.

### Install the XLL

Do these steps in Windows. The build does not install the add-in.

1. Copy `ricemath_stability.xll` to a trusted folder you control.
2. The add-in is **never code-signed** . For a downloaded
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

The import line: there is none. After the add-in loads, type a formula such as `=STABILITY.EULER_LOAD(200000,1000000,3000)` in a cell. Use the list separator of your Excel locale (a comma or a semicolon).

## Quick start

Type this in a cell to get a result:

```text
=STABILITY.EULER_LOAD(200000,1000000,3000)
219324.542246
```

The cell shows 219324.542246 (a force in N, for E in N/mm², I in mm⁴ and a length in mm). Type this to see an error:

```text
=STABILITY.EULER_LOAD(-1,1000000,3000)
#NUM!
```

The cell shows `#NUM!`, because the elastic modulus must be above 0. These examples, with the K and amplification results, are run against the loaded XLL:

<!-- expected output of the XLL harness example -->
```text
STABILITY.EULER_LOAD(200000,1000000,3000): 219324.542246
STABILITY.K_SWAY(1,1): 1.31727510263
STABILITY.AMPLIFICATION_UNIFORM_LOAD(0.5): 2.02994462912
STABILITY.EULER_LOAD(-1,1000000,3000): #NUM!
```

## Functions

Type a formula such as `=STABILITY.EULER_LOAD(200000,1000000,3000)`. Arguments are in call order. All inputs are numbers. You can type a number or give a cell. F means force, L means length, S means stress (F/L²), and 1 means no unit. With N and mm, stress is in N/mm² and moment is in N·mm. Angles are in radians. The XLL uses `double` only; there is no single precision in Excel. The two plate coefficient functions return one row with two cells (`k` and `m`). Leave the cell on the right empty, or use a two-cell array formula in Excel versions without dynamic arrays.

- [`STABILITY.AMPLIFICATION_END_MOMENTS`](#stabilityamplification_end_moments)
- [`STABILITY.AMPLIFICATION_POINT_LOAD`](#stabilityamplification_point_load)
- [`STABILITY.AMPLIFICATION_UNIFORM_LOAD`](#stabilityamplification_uniform_load)
- [`STABILITY.EULER_LOAD`](#stabilityeuler_load)
- [`STABILITY.EULER_SLENDERNESS`](#stabilityeuler_slenderness)
- [`STABILITY.EULER_STRESS`](#stabilityeuler_stress)
- [`STABILITY.FLEXURAL_TORSIONAL_LOAD`](#stabilityflexural_torsional_load)
- [`STABILITY.FLEXURAL_TORSIONAL_SYMMETRIC`](#stabilityflexural_torsional_symmetric)
- [`STABILITY.JOHNSON_STRESS`](#stabilityjohnson_stress)
- [`STABILITY.JOHNSON_TRANSITION`](#stabilityjohnson_transition)
- [`STABILITY.K_BRACED`](#stabilityk_braced)
- [`STABILITY.K_SWAY`](#stabilityk_sway)
- [`STABILITY.LTB_LENGTH`](#stabilityltb_length)
- [`STABILITY.LTB_MOMENT`](#stabilityltb_moment)
- [`STABILITY.PLATE_CRITICAL_STRESS`](#stabilityplate_critical_stress)
- [`STABILITY.PLATE_K_BIAXIAL`](#stabilityplate_k_biaxial)
- [`STABILITY.PLATE_K_COMPRESSION`](#stabilityplate_k_compression)
- [`STABILITY.RANKINE_STRESS`](#stabilityrankine_stress)
- [`STABILITY.SECANT_MAX_STRESS`](#stabilitysecant_max_stress)
- [`STABILITY.SECANT_YIELD_STRESS`](#stabilitysecant_yield_stress)
- [`STABILITY.TORSIONAL_LOAD`](#stabilitytorsional_load)

### `amplification_end_moments`

- **In plain words:** Tells you by how much a compression force makes the bending of a column grow, when moments act at the two ends.
- **Call:** `=STABILITY.AMPLIFICATION_END_MOMENTS(p, beta)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | number, or a cell that holds a number | none | compression force over the Euler force | Finite, 0 or more, and below 1 |
| `beta` | number, or a cell that holds a number | none | ratio of the two end moments | Finite, from -1 to 1 |

- **Result:** The factor by which the bending grows (no unit). It is one number in the cell.
- **Errors:**

- `#NUM!`: `p` is below 0, is 1 or more, or is not finite; `beta` is outside -1 to 1 or not finite; or the result is too large. Correct the input.

- **Example:**

```text
=STABILITY.AMPLIFICATION_END_MOMENTS(0.5,0.5)
1.71201758361
```

- **Method:** A closed formula from the beam-column equation for pinned ends.



### `amplification_point_load`

- **In plain words:** Tells you by how much a compression force makes the bending of a column grow, when one sideways load acts at mid-span.
- **Call:** `=STABILITY.AMPLIFICATION_POINT_LOAD(p)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | number, or a cell that holds a number | none | compression force over the Euler force | Finite, 0 or more, and below 1 |

- **Result:** The factor by which the bending grows (no unit). It is one number in the cell.
- **Errors:**

- `#NUM!`: `p` is below 0, is 1 or more, or is not finite; or the result is too large. Correct the input.

- **Example:**

```text
=STABILITY.AMPLIFICATION_POINT_LOAD(0.5)
1.81682812714
```

- **Method:** A closed formula from the beam-column equation for pinned ends.

### `amplification_uniform_load`

- **In plain words:** Tells you by how much a compression force makes the bending of a column grow, when the sideways load is spread along the column.
- **Call:** `=STABILITY.AMPLIFICATION_UNIFORM_LOAD(p)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | number, or a cell that holds a number | none | compression force over the Euler force of the column | Finite, 0 or more, and below 1 |

- **Result:** The factor by which the bending grows (no unit). It is one number in the cell.
- **Errors:**

- `#NUM!`: `p` is below 0, is 1 or more, or is not finite; or the result is too large. Correct the input.

- **Example:**

```text
=STABILITY.AMPLIFICATION_UNIFORM_LOAD(0.5)
2.02994462912
```

- **Method:** A closed formula from the beam-column equation for pinned ends.

### `euler_load`

- **In plain words:** Tells you the force at which a long, thin, straight column starts to bend sideways. You need it when you check that a column is not too slim for its load.
- **Call:** `=STABILITY.EULER_LOAD(e, i, l_eff)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | number, or a cell that holds a number | for example Pa | elastic modulus of the material, a stress | Finite, above 0 |
| `i` | number, or a cell that holds a number | length to the power 4 | second moment of area of the cross-section | Finite, above 0 |
| `l_eff` | number, or a cell that holds a number | length | effective length of the column | Finite, above 0 |

- **Result:** The critical force, in the force unit that fits `e` and the lengths. It is one number in the cell.
- **Errors:**

- `#NUM!`: `e`, `i` or `l_eff` is not finite or is 0 or less; or the result is too large for the number type. Correct the input.

- **Example:**

```text
=STABILITY.EULER_LOAD(200000,1000000,3000)
219324.542246
```

- **Method:** Euler's elastic buckling formula: pi squared times stiffness over effective length squared.

### `euler_slenderness`

- **In plain words:** Tells you how slim a column may be before a given stress makes it bend sideways. It is the reverse of `euler_stress`.
- **Call:** `=STABILITY.EULER_SLENDERNESS(e, stress)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | number, or a cell that holds a number | stress | elastic modulus | Finite, above 0 |
| `stress` | number, or a cell that holds a number | same unit system as the other inputs | target stress, same unit as `e` | Finite, above 0 |

- **Result:** The slenderness (no unit). It is one number in the cell.
- **Errors:**

- `#NUM!`: `e` or `stress` is not finite or is 0 or less; or the result is too large. Correct the input.

- **Example:**

```text
=STABILITY.EULER_SLENDERNESS(200000,138.94493504)
119.191012904
```

- **Method:** Solves the Euler stress formula for the slenderness.

### `euler_stress`

- **In plain words:** Tells you the stress at which a column of a given slenderness starts to bend sideways. Use it when you know the slenderness and not the section.
- **Call:** `=STABILITY.EULER_STRESS(e, slenderness)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | number, or a cell that holds a number | stress | elastic modulus | Finite, above 0 |
| `slenderness` | number, or a cell that holds a number | none | effective length divided by radius of gyration | Finite, above 0 |

- **Result:** The critical stress, in the unit of `e`. It is one number in the cell.
- **Errors:**

- `#NUM!`: `e` or `slenderness` is not finite or is 0 or less; or the result is too large. Correct the input.

- **Example:**

```text
=STABILITY.EULER_STRESS(200000,100)
197.392088022
```

- **Method:** Euler stress: pi squared times `e` over slenderness squared.

### `flexural_torsional_load`

- **In plain words:** Tells you the buckling force of a column that bends and twists together, when the section has no line of symmetry.
- **Call:** `=STABILITY.FLEXURAL_TORSIONAL_LOAD(px, py, pz, x0, y0, r0)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `px` | number, or a cell that holds a number | force | Euler force about the first axis | Finite, above 0 |
| `py` | number, or a cell that holds a number | force | Euler force about the second axis | Finite, above 0 |
| `pz` | number, or a cell that holds a number | force | force for pure twisting | Finite, above 0 |
| `x0` | number, or a cell that holds a number | length | shear centre offset in the first direction | Finite; it may be negative |
| `y0` | number, or a cell that holds a number | length | shear centre offset in the second direction | Finite; it may be negative |
| `r0` | number, or a cell that holds a number | length | polar radius about the shear centre. Finite, above 0 | Its square must be above `x0` squared plus `y0` squared |

- **Result:** The smallest force at which bending and twisting buckle together. It is one number in the cell.
- **Errors:**

- `#NUM!`: A force or `r0` is 0 or less; an offset is not finite; the offsets are too large for `r0`; the root search fails; or the result is too large. Correct the input.

- **Example:**

```text
=STABILITY.FLEXURAL_TORSIONAL_LOAD(600000,500000,300000,20,10,80)
279279.046604
```

- **Method:** Finds the lowest root of the coupled cubic equation by a root search.

### `flexural_torsional_symmetric`

- **In plain words:** Tells you the buckling force of a column that bends and twists together, when the section has one line of symmetry.
- **Call:** `=STABILITY.FLEXURAL_TORSIONAL_SYMMETRIC(py, pz, h)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `py` | number, or a cell that holds a number | force | Euler force for bending | Finite, above 0 |
| `pz` | number, or a cell that holds a number | force | force for pure twisting | Finite, above 0 |
| `h` | number, or a cell that holds a number | none | shape factor | Above 0 and at most 1 |

- **Result:** The smaller force at which bending and twisting buckle together. It is one number in the cell.
- **Errors:**

- `#NUM!`: `py`, `pz` or `h` is 0 or less; `h` is above 1; an input is not finite; or the result is too large. Correct the input.

- **Example:**

```text
=STABILITY.FLEXURAL_TORSIONAL_SYMMETRIC(500000,300000,0.8)
250000
```

- **Method:** Solves a quadratic equation and takes the smaller root.

### `johnson_stress`

- **In plain words:** Tells you the failure stress of a column of a given slenderness, for short and long columns with one rule. Use it when a column may yield before it bends.
- **Call:** `=STABILITY.JOHNSON_STRESS(yield_stress, e, slenderness)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `yield_stress` | number, or a cell that holds a number | stress | yield stress | Finite, above 0 |
| `e` | number, or a cell that holds a number | same unit system as the other inputs | elastic modulus, same unit | Finite, above 0 |
| `slenderness` | number, or a cell that holds a number | same unit system as the other inputs | no unit | Finite, 0 or more |

- **Result:** The stress, in the unit of `yield_stress`. A slenderness of 0 gives the yield stress. It is one number in the cell.
- **Errors:**

- `#NUM!`: `yield_stress` or `e` is 0 or less; `slenderness` is below 0; an input is not finite; or the result is too large. Correct the input.

- **Example:**

```text
=STABILITY.JOHNSON_STRESS(250,200000,60)
221.503417101
```

- **Method:** A parabola below the transition slenderness, and the Euler stress above it.

### `johnson_transition`

- **In plain words:** Tells you the slenderness where two column rules meet. Below it the column fails by yielding. Above it the column bends sideways.
- **Call:** `=STABILITY.JOHNSON_TRANSITION(yield_stress, e)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `yield_stress` | number, or a cell that holds a number | stress | yield stress | Finite, above 0 |
| `e` | number, or a cell that holds a number | same unit system as the other inputs | elastic modulus, same unit | Finite, above 0 |

- **Result:** The transition slenderness (no unit). It is one number in the cell.
- **Errors:**

- `#NUM!`: `yield_stress` or `e` is not finite or is 0 or less; or the result is too large. Correct the input.

- **Example:**

```text
=STABILITY.JOHNSON_TRANSITION(250,200000)
125.663706144
```

- **Method:** Makes the parabola and the Euler curve meet with the same slope, and gives the slenderness at that point.

### `k_braced`

- **In plain words:** Tells you how long a column behaves, as a share of its real length, when the frame cannot sway. Use the answer with `euler_load`.
- **Call:** `=STABILITY.K_BRACED(ga, gb)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ga` | number, or a cell that holds a number | none | stiffness ratio at one end, the sum of column stiffness over the sum of beam stiffness. Finite, above 0 | Tested from 0.000001 to 1000000 |
| `gb` | number, or a cell that holds a number | same unit system as the other inputs | same ratio at the other end | Finite, above 0 |

- **Result:** The effective length factor K (no unit). It is one number in the cell.
- **Errors:**

- `#NUM!`: `ga` or `gb` is not finite or is 0 or less; the search finds no answer; or the result is not finite. Correct the input.

- **Example:**

```text
=STABILITY.K_BRACED(1,1)
0.774265068648
```

- **Method:** Solves the alignment chart equation for a frame that cannot sway, by a root search.

### `k_sway`

- **In plain words:** Tells you how long a column behaves, as a share of its real length, when the frame can sway. The answer is more than 1.
- **Call:** `=STABILITY.K_SWAY(ga, gb)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ga` | number, or a cell that holds a number | none | stiffness ratio at one end. Finite, above 0 | Tested from 0.000001 to 1000000 |
| `gb` | number, or a cell that holds a number | same unit system as the other inputs | same ratio at the other end | Finite, above 0 |

- **Result:** The effective length factor K (no unit), above 1. It is one number in the cell.
- **Errors:**

- `#NUM!`: `ga` or `gb` is not finite or is 0 or less; the search finds no answer; or the result is not finite. Correct the input.

- **Example:**

```text
=STABILITY.K_SWAY(1,1)
1.31727510263
```

- **Method:** Solves the alignment chart equation for a frame that can sway, by a root search.

### `ltb_length`

- **In plain words:** Tells you how long a beam may span between side supports before a given moment makes it fall sideways. It is the reverse of `ltb_moment` with both factors at 1.
- **Call:** `=STABILITY.LTB_LENGTH(e, g, iy, j, cw, m)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | number, or a cell that holds a number | stress | elastic modulus | Finite, above 0 |
| `g` | number, or a cell that holds a number | stress | shear modulus | Finite, above 0 |
| `iy` | number, or a cell that holds a number | length to the power 4 | weak axis second moment of area | Finite, above 0 |
| `j` | number, or a cell that holds a number | length to the power 4 | torsion constant | Finite, above 0 |
| `cw` | number, or a cell that holds a number | length to the power 6 | warping constant | Finite, 0 or more |
| `m` | number, or a cell that holds a number | force times length | target moment | Finite, above 0 |

- **Result:** The span (length). It is one number in the cell.
- **Errors:**

- `#NUM!`: `cw` is below 0; any other input is 0 or less; an input is not finite; or the result is too large. Correct the input.

- **Example:**

```text
=STABILITY.LTB_LENGTH(200000,77000,5000000,200000,50000000000,100000000)
4478.39671538
```

- **Method:** Solves the critical moment formula for the span.

### `ltb_moment`

- **In plain words:** Tells you the bending moment at which a deep, narrow beam twists and falls sideways. You need it when a beam has no side support along its span.
- **Call:** `=STABILITY.LTB_MOMENT(e, g, iy, j, cw, l, k, kw)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | number, or a cell that holds a number | stress | elastic modulus | Finite, above 0 |
| `g` | number, or a cell that holds a number | stress | shear modulus | Finite, above 0 |
| `iy` | number, or a cell that holds a number | length to the power 4 | second moment of area about the weak axis | Finite, above 0 |
| `j` | number, or a cell that holds a number | length to the power 4 | torsion constant | Finite, above 0 |
| `cw` | number, or a cell that holds a number | length to the power 6 | warping constant | Finite, 0 or more |
| `l` | number, or a cell that holds a number | length | span between side supports | Finite, above 0 |
| `k` | number, or a cell that holds a number | none | effective length factor for sideways bending | Finite, above 0 |
| `kw` | number, or a cell that holds a number | none | effective length factor for warping | Finite, above 0 |

- **Result:** The critical moment (force times length). It is one number in the cell.
- **Errors:**

- `#NUM!`: `cw` is below 0; any other input is 0 or less; an input is not finite; or the result is too large. Correct the input.

- **Example:**

```text
=STABILITY.LTB_MOMENT(200000,77000,5000000,200000,50000000000,4000,1,1)
115345294.029
```

- **Method:** The elastic formula for a beam with equal end moments, with one term for twisting and one for warping.

### `plate_critical_stress`

- **In plain words:** Tells you the stress at which a flat plate starts to buckle, when you know its coefficient, material, thickness and width.
- **Call:** `=STABILITY.PLATE_CRITICAL_STRESS(k, e, nu, t, b)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `k` | number, or a cell that holds a number | none | buckling coefficient | Finite, above 0 |
| `e` | number, or a cell that holds a number | stress | elastic modulus | Finite, above 0 |
| `nu` | number, or a cell that holds a number | none | Poisson's ratio of the material, how much it gets thinner when you stretch it | Finite, above -1 and at most 0.5 |
| `t` | number, or a cell that holds a number | length | plate thickness | Finite, above 0 |
| `b` | number, or a cell that holds a number | length, same unit as `t` | plate width | Finite, above 0 |

- **Result:** The critical stress, in the unit of `e`. It is one number in the cell.
- **Errors:**

- `#NUM!`: `k`, `e`, `t` or `b` is 0 or less; `nu` is outside its range; an input is not finite; or the result is too large. Correct the input.

- **Example:**

```text
=STABILITY.PLATE_CRITICAL_STRESS(4,200000,0.3,10,500)
289.219176589
```

- **Method:** The classic plate buckling formula: `k` times a stiffness term times thickness over width, squared.

### `plate_k_biaxial`

- **In plain words:** Tells you the buckling coefficient of a flat plate that is pushed along its length and also pushed or pulled across its width.
- **Call:** `=STABILITY.PLATE_K_BIAXIAL(alpha, phi)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `alpha` | number, or a cell that holds a number | none | length over width. Finite, above 0 | Tested from 0.1 to 1000000 |
| `phi` | number, or a cell that holds a number | none | cross stress over length stress. Finite, at most 2 | A negative value means a pull |

- **Result:** Two numbers: the coefficient `k`, and the number of half waves `m` (as a float). The formula fills two cells in one row: `k`, then `m`. Leave the cell on the right empty.
- **Errors:**

- `#NUM!`: `alpha` is 0 or less; `phi` is above 2; an input is not finite; or `k` is too large. Correct the input.

- **Example:**

```text
=STABILITY.PLATE_K_BIAXIAL(2,0.5)
2.08333333333 1
```

The two numbers are in two cells.

- **Method:** Takes the lowest coefficient over the whole numbers of half waves, with the cross stress added.

### `plate_k_compression`

- **In plain words:** Tells you the buckling coefficient of a flat rectangular plate that is pushed along its length. Use it before `plate_critical_stress`.
- **Call:** `=STABILITY.PLATE_K_COMPRESSION(alpha)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `alpha` | number, or a cell that holds a number | none | length over width of the plate. Finite, above 0 | Tested from 0.1 to 1000000 |

- **Result:** Two numbers: the coefficient `k` (no unit), and the number of half waves `m` of the buckled shape (as a float). The formula fills two cells in one row: `k`, then `m`. Leave the cell on the right empty.
- **Errors:**

- `#NUM!`: `alpha` is not finite or is 0 or less; or `k` is too large. Correct the input.

- **Example:**

```text
=STABILITY.PLATE_K_COMPRESSION(2.4)
4.13444444444 2
```

The two numbers are in two cells.

- **Method:** Takes the lowest coefficient over the whole numbers of half waves, for a plate with simply supported edges.

### `rankine_stress`

- **In plain words:** Tells you the failure stress of a column by a second rule. This rule blends yielding and sideways bending in one smooth curve.
- **Call:** `=STABILITY.RANKINE_STRESS(yield_stress, e, slenderness)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `yield_stress` | number, or a cell that holds a number | stress | yield stress | Finite, above 0 |
| `e` | number, or a cell that holds a number | same unit system as the other inputs | elastic modulus, same unit | Finite, above 0 |
| `slenderness` | number, or a cell that holds a number | same unit system as the other inputs | no unit | Finite, 0 or more |

- **Result:** The stress, in the unit of `yield_stress`. A slenderness of 0 gives the yield stress. It is one number in the cell.
- **Errors:**

- `#NUM!`: `yield_stress` or `e` is 0 or less; `slenderness` is below 0; an input is not finite; or the result is too large. Correct the input.

- **Example:**

```text
=STABILITY.RANKINE_STRESS(250,200000,100)
110.301508066
```

- **Method:** Combines the yield stress and the Euler stress as the reverse of the sum of their reverses.

### `secant_max_stress`

- **In plain words:** Tells you the largest stress in a column when the load does not push exactly on the centre line. Use it to see how much a small offset adds to the stress.
- **Call:** `=STABILITY.SECANT_MAX_STRESS(sigma, e, slenderness, ecc)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sigma` | number, or a cell that holds a number | stress | average stress, force over area | Finite, 0 or more, and below the Euler stress of the column |
| `e` | number, or a cell that holds a number | same unit system as the other inputs | elastic modulus, same unit | Finite, above 0 |
| `slenderness` | number, or a cell that holds a number | none | effective length over radius of gyration | Finite, above 0 |
| `ecc` | number, or a cell that holds a number | none | offset ratio, offset times distance to the edge over radius of gyration squared | Finite, 0 or more |

- **Result:** The largest stress, in the unit of `sigma`. It is one number in the cell.
- **Errors:**

- `#NUM!`: `sigma` is below 0, or is at or above the Euler stress; `e` or `slenderness` is 0 or less; `ecc` is below 0; an input is not finite; or the result is too large. Correct the input.

- **Example:**

```text
=STABILITY.SECANT_MAX_STRESS(138.94493504,200000,100,0.2)
249.999999999
```

- **Method:** The secant formula of a column with pinned ends and an offset load.

### `secant_yield_stress`

- **In plain words:** Tells you the average stress at which an offset column first starts to yield (the material starts to deform for good). It is the reverse of `secant_max_stress`.
- **Call:** `=STABILITY.SECANT_YIELD_STRESS(yield_stress, e, slenderness, ecc)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `yield_stress` | number, or a cell that holds a number | stress | yield stress of the material | Finite, above 0 |
| `e` | number, or a cell that holds a number | same unit system as the other inputs | elastic modulus, same unit | Finite, above 0 |
| `slenderness` | number, or a cell that holds a number | same unit system as the other inputs | no unit | Finite, above 0 |
| `ecc` | number, or a cell that holds a number | none | offset ratio, as for `secant_max_stress` | Finite, above 0 |

- **Result:** The average stress at first yield, in the unit of `yield_stress`. It is one number in the cell.
- **Errors:**

- `#NUM!`: An input is not finite or is 0 or less; the search finds no answer; or the result is too large. Correct the input.

- **Example:**

```text
=STABILITY.SECANT_YIELD_STRESS(250,200000,100,0.2)
138.94493504
```

- **Method:** Searches by bisection for the stress at which the largest stress equals the yield stress.

### `torsional_load`

- **In plain words:** Tells you the force at which a thin open section, such as an angle or a channel, starts to twist along its length.
- **Call:** `=STABILITY.TORSIONAL_LOAD(e, g, j, cw, l_z, r0)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | number, or a cell that holds a number | stress | elastic modulus | Finite, above 0 |
| `g` | number, or a cell that holds a number | stress | shear modulus | Finite, above 0 |
| `j` | number, or a cell that holds a number | length to the power 4 | torsion constant | Finite, above 0 |
| `cw` | number, or a cell that holds a number | length to the power 6 | warping constant | Finite, 0 or more |
| `l_z` | number, or a cell that holds a number | length | effective length for twisting | Finite, above 0 |
| `r0` | number, or a cell that holds a number | length | polar radius of gyration about the shear centre | Finite, above 0 |

- **Result:** The force at which twisting starts. It is one number in the cell.
- **Errors:**

- `#NUM!`: `cw` is below 0; any other input is 0 or less; an input is not finite; or the result is too large. Correct the input.

- **Example:**

```text
=STABILITY.TORSIONAL_LOAD(200000,77000,100000,1000000000,3000,60)
2199812.37285
```

- **Method:** Adds the twist stiffness of the section and its warping stiffness, then divides by the polar radius squared.

## Errors

- `#NUM!`: an input is not a finite number or is outside its limits, or the result is too large. Correct the input.
- `#VALUE!`: another C library failure, for example a root search that did not converge. Change the inputs.
- Excel can show its own error before the XLL runs, for example when an argument is text that is not a number. Correct the argument.

The XLL shows no error details in the cell. To see the cause, check the limits in the function section.

## Number types

All numbers are 64-bit floating point (`double`). Excel gives each argument as a number.

## Accuracy

The tests compared each function with an independent calculation (mpmath at 60 digits, and numpy and scipy). The [validation report](https://github.com/ricemath/ricemath-stability/blob/main/docs/validation-report.json) lists, for each function and number type, the number of rows tested and the largest error (`worst`) that was found. The wrapper gives the same result bits as the Rust core for the same number type. The report is evidence for the tested cases. It is not a promise for every input. Near a critical load a small input change can cause a large change in the result.

The batch functions are in the Rust library only.

Not in this language: euler_load_batch, euler_stress_batch, euler_slenderness_batch, batch_kernel, batch_force_scalar

## Release notes

Newest first. Only changes that a Excel user can see are listed.

- **Unreleased:** Excel wrapper around the C library, with all 21 functions. Build it from a checkout. It is in no package registry.
- **0.1.1 and 0.1.0 (2026-12-08):** no Excel package. These releases hold the Rust crate, which the C library wraps. The 21 functions were in the first release.

The full list is in the [CHANGELOG](https://github.com/ricemath/ricemath-stability/blob/main/CHANGELOG.md).

## Help

To report a fault or ask a question, use the [issues page](https://github.com/ricemath/ricemath-stability/issues).

## Uncertain forms

The [guide on numbers with an uncertainty](https://github.com/ricemath/ricemath-stability/blob/main/docs/guide/numbers-with-an-uncertainty.md) shows the plain call and the uncertain call side by side. The plain call does not change.

The worksheet functions with the suffix `_U` give a value with its standard deviation. The arguments are the values of the inputs in call order, then the standard deviation of each input, then an optional square range with the correlation matrix (leave it out for uncorrelated inputs). The result is a block of one row per output with three columns: value, standard deviation and note (0, or kind + 256 × (input position + 1); kind 1 is near a limit, kind 2 is unavailable and shows `#NUM!`). The value has the bits of the plain result. The block is an array formula. An error of the core gives `#NUM!` or `#VALUE!` as for the plain function; a correlation range of the wrong size gives `#VALUE!`. Every function of the C header that has an uncertainty form has a `_U` worksheet function.

| Excel name | Arguments | C function | Result |
|---|---|---|---|
| `STABILITY.AMPLIFICATION_END_MOMENTS_U` | p, beta, sd_p, sd_beta, corr | `rm_stability_amplification_end_moments_propagate` | 1 row(s) of value, std_dev, note |
| `STABILITY.AMPLIFICATION_FIXED_POINT_LOAD_U` | p, sd_p, corr | `rm_stability_amplification_fixed_point_load_propagate` | 1 row(s) of value, std_dev, note |
| `STABILITY.AMPLIFICATION_FIXED_UNIFORM_END_U` | p, sd_p, corr | `rm_stability_amplification_fixed_uniform_end_propagate` | 1 row(s) of value, std_dev, note |
| `STABILITY.AMPLIFICATION_FIXED_UNIFORM_MID_U` | p, sd_p, corr | `rm_stability_amplification_fixed_uniform_mid_propagate` | 1 row(s) of value, std_dev, note |
| `STABILITY.AMPLIFICATION_POINT_LOAD_U` | p, sd_p, corr | `rm_stability_amplification_point_load_propagate` | 1 row(s) of value, std_dev, note |
| `STABILITY.AMPLIFICATION_UNIFORM_LOAD_U` | p, sd_p, corr | `rm_stability_amplification_uniform_load_propagate` | 1 row(s) of value, std_dev, note |
| `STABILITY.DEFLECTION_AMPLIFICATION_FIXED_POINT_LOAD_U` | p, sd_p, corr | `rm_stability_deflection_amplification_fixed_point_load_propagate` | 1 row(s) of value, std_dev, note |
| `STABILITY.DEFLECTION_AMPLIFICATION_FIXED_UNIFORM_LOAD_U` | p, sd_p, corr | `rm_stability_deflection_amplification_fixed_uniform_load_propagate` | 1 row(s) of value, std_dev, note |
| `STABILITY.DEFLECTION_AMPLIFICATION_POINT_LOAD_U` | p, sd_p, corr | `rm_stability_deflection_amplification_point_load_propagate` | 1 row(s) of value, std_dev, note |
| `STABILITY.DEFLECTION_AMPLIFICATION_UNIFORM_LOAD_U` | p, sd_p, corr | `rm_stability_deflection_amplification_uniform_load_propagate` | 1 row(s) of value, std_dev, note |
| `STABILITY.EULER_LOAD_FOUNDATION_U` | e, i, l, k_f, sd_e, sd_i, sd_l, sd_k_f, corr | `rm_stability_euler_load_foundation_propagate` | 2 row(s) of value, std_dev, note |
| `STABILITY.EULER_LOAD_U` | e, i, l_eff, sd_e, sd_i, sd_l_eff, corr | `rm_stability_euler_load_propagate` | 1 row(s) of value, std_dev, note |
| `STABILITY.EULER_SLENDERNESS_U` | e, stress, sd_e, sd_stress, corr | `rm_stability_euler_slenderness_propagate` | 1 row(s) of value, std_dev, note |
| `STABILITY.EULER_STRESS_U` | e, slenderness, sd_e, sd_slenderness, corr | `rm_stability_euler_stress_propagate` | 1 row(s) of value, std_dev, note |
| `STABILITY.FLEXURAL_TORSIONAL_LOAD_U` | px, py, pz, x0, y0, r0, sd_px, sd_py, sd_pz, sd_x0, sd_y0, sd_r0, corr | `rm_stability_flexural_torsional_load_propagate` | 1 row(s) of value, std_dev, note |
| `STABILITY.FLEXURAL_TORSIONAL_SYMMETRIC_U` | py, pz, h, sd_py, sd_pz, sd_h, corr | `rm_stability_flexural_torsional_symmetric_propagate` | 1 row(s) of value, std_dev, note |
| `STABILITY.G_FOR_K_BRACED_U` | k, gb, sd_k, sd_gb, corr | `rm_stability_g_for_k_braced_propagate` | 1 row(s) of value, std_dev, note |
| `STABILITY.G_FOR_K_SWAY_U` | k, gb, sd_k, sd_gb, corr | `rm_stability_g_for_k_sway_propagate` | 1 row(s) of value, std_dev, note |
| `STABILITY.JOHNSON_STRESS_U` | yield_stress, e, slenderness, sd_yield_stress, sd_e, sd_slenderness, corr | `rm_stability_johnson_stress_propagate` | 1 row(s) of value, std_dev, note |
| `STABILITY.JOHNSON_TRANSITION_U` | yield_stress, e, sd_yield_stress, sd_e, corr | `rm_stability_johnson_transition_propagate` | 1 row(s) of value, std_dev, note |
| `STABILITY.K_BRACED_U` | ga, gb, sd_ga, sd_gb, corr | `rm_stability_k_braced_propagate` | 1 row(s) of value, std_dev, note |
| `STABILITY.K_SWAY_U` | ga, gb, sd_ga, sd_gb, corr | `rm_stability_k_sway_propagate` | 1 row(s) of value, std_dev, note |
| `STABILITY.LTB_LENGTH_U` | e, g, iy, j, cw, m, sd_e, sd_g, sd_iy, sd_j, sd_cw, sd_m, corr | `rm_stability_ltb_length_propagate` | 1 row(s) of value, std_dev, note |
| `STABILITY.LTB_MOMENT_U` | e, g, iy, j, cw, l, k, kw, sd_e, sd_g, sd_iy, sd_j, sd_cw, sd_l, sd_k, sd_kw, corr | `rm_stability_ltb_moment_propagate` | 1 row(s) of value, std_dev, note |
| `STABILITY.LTB_MOMENT_MONOSYMMETRIC_U` | e, g, iy, j, cw, beta_x, l, sd_e, sd_g, sd_iy, sd_j, sd_cw, sd_beta_x, sd_l, corr | `rm_stability_ltb_moment_monosymmetric_propagate` | 1 row(s) of value, std_dev, note |
| `STABILITY.PLATE_CRITICAL_STRESS_U` | k, e, nu, t, b, sd_k, sd_e, sd_nu, sd_t, sd_b, corr | `rm_stability_plate_critical_stress_propagate` | 1 row(s) of value, std_dev, note |
| `STABILITY.PLATE_K_BIAXIAL_U` | alpha, phi, sd_alpha, sd_phi, corr | `rm_stability_plate_k_biaxial_propagate` | 2 row(s) of value, std_dev, note |
| `STABILITY.PLATE_K_COMPRESSION_U` | alpha, sd_alpha, corr | `rm_stability_plate_k_compression_propagate` | 2 row(s) of value, std_dev, note |
| `STABILITY.PLATE_K_COMPRESSION_CLAMPED_U` | alpha, sd_alpha, corr | `rm_stability_plate_k_compression_clamped_propagate` | 2 row(s) of value, std_dev, note |
| `STABILITY.PLATE_K_COMPRESSION_FREE_EDGE_U` | alpha, nu, sd_alpha, sd_nu, corr | `rm_stability_plate_k_compression_free_edge_propagate` | 1 row(s) of value, std_dev, note |
| `STABILITY.RANKINE_STRESS_U` | yield_stress, e, slenderness, sd_yield_stress, sd_e, sd_slenderness, corr | `rm_stability_rankine_stress_propagate` | 1 row(s) of value, std_dev, note |
| `STABILITY.SECANT_MAX_STRESS_U` | sigma, e, slenderness, ecc, sd_sigma, sd_e, sd_slenderness, sd_ecc, corr | `rm_stability_secant_max_stress_propagate` | 1 row(s) of value, std_dev, note |
| `STABILITY.SECANT_MAX_STRESS_UNEQUAL_U` | sigma, e, slenderness, ecc_a, ecc_b, sd_sigma, sd_e, sd_slenderness, sd_ecc_a, sd_ecc_b, corr | `rm_stability_secant_max_stress_unequal_propagate` | 1 row(s) of value, std_dev, note |
| `STABILITY.SECANT_YIELD_STRESS_U` | yield_stress, e, slenderness, ecc, sd_yield_stress, sd_e, sd_slenderness, sd_ecc, corr | `rm_stability_secant_yield_stress_propagate` | 1 row(s) of value, std_dev, note |
| `STABILITY.SECANT_YIELD_STRESS_UNEQUAL_U` | yield_stress, e, slenderness, ecc_a, ecc_b, sd_yield_stress, sd_e, sd_slenderness, sd_ecc_a, sd_ecc_b, corr | `rm_stability_secant_yield_stress_unequal_propagate` | 1 row(s) of value, std_dev, note |
| `STABILITY.STABILITY_FUNCTIONS_U` | p, sd_p, corr | `rm_stability_stability_functions_propagate` | 2 row(s) of value, std_dev, note |
| `STABILITY.STEPPED_COLUMN_FACTOR_U` | e, i1, l1, n1, i2, l2, n2, sd_e, sd_i1, sd_l1, sd_n1, sd_i2, sd_l2, sd_n2, corr | `rm_stability_stepped_column_factor_propagate` | 1 row(s) of value, std_dev, note |
| `STABILITY.TANGENT_MODULUS_U` | e, sigma_02, n, sigma, sd_e, sd_sigma_02, sd_n, sd_sigma, corr | `rm_stability_tangent_modulus_propagate` | 1 row(s) of value, std_dev, note |
| `STABILITY.TANGENT_MODULUS_STRESS_U` | e, sigma_02, n, slenderness, sd_e, sd_sigma_02, sd_n, sd_slenderness, corr | `rm_stability_tangent_modulus_stress_propagate` | 1 row(s) of value, std_dev, note |
| `STABILITY.TORSIONAL_LOAD_U` | e, g, j, cw, l_z, r0, sd_e, sd_g, sd_j, sd_cw, sd_l_z, sd_r0, corr | `rm_stability_torsional_load_propagate` | 1 row(s) of value, std_dev, note |

### Examples of uncertain forms

Put the input values in row 1 (columns A, B, C and on) and their standard deviations in row 2, in the same order. The first example gives a standard deviation of 0 to each input: it is a plain call. The second example gives the standard deviations from row 2.

| Function | Plain call | With uncertainty |
|---|---|---|
| `amplification_end_moments` | `=STABILITY.AMPLIFICATION_END_MOMENTS_U(A1,B1,0,0)` | `=STABILITY.AMPLIFICATION_END_MOMENTS_U(A1,B1,A2,B2)` |
| `amplification_fixed_point_load` | `=STABILITY.AMPLIFICATION_FIXED_POINT_LOAD_U(A1,0)` | `=STABILITY.AMPLIFICATION_FIXED_POINT_LOAD_U(A1,A2)` |
| `amplification_fixed_uniform_end` | `=STABILITY.AMPLIFICATION_FIXED_UNIFORM_END_U(A1,0)` | `=STABILITY.AMPLIFICATION_FIXED_UNIFORM_END_U(A1,A2)` |
| `amplification_fixed_uniform_mid` | `=STABILITY.AMPLIFICATION_FIXED_UNIFORM_MID_U(A1,0)` | `=STABILITY.AMPLIFICATION_FIXED_UNIFORM_MID_U(A1,A2)` |
| `amplification_point_load` | `=STABILITY.AMPLIFICATION_POINT_LOAD_U(A1,0)` | `=STABILITY.AMPLIFICATION_POINT_LOAD_U(A1,A2)` |
| `amplification_uniform_load` | `=STABILITY.AMPLIFICATION_UNIFORM_LOAD_U(A1,0)` | `=STABILITY.AMPLIFICATION_UNIFORM_LOAD_U(A1,A2)` |
| `deflection_amplification_fixed_point_load` | `=STABILITY.DEFLECTION_AMPLIFICATION_FIXED_POINT_LOAD_U(A1,0)` | `=STABILITY.DEFLECTION_AMPLIFICATION_FIXED_POINT_LOAD_U(A1,A2)` |
| `deflection_amplification_fixed_uniform_load` | `=STABILITY.DEFLECTION_AMPLIFICATION_FIXED_UNIFORM_LOAD_U(A1,0)` | `=STABILITY.DEFLECTION_AMPLIFICATION_FIXED_UNIFORM_LOAD_U(A1,A2)` |
| `deflection_amplification_point_load` | `=STABILITY.DEFLECTION_AMPLIFICATION_POINT_LOAD_U(A1,0)` | `=STABILITY.DEFLECTION_AMPLIFICATION_POINT_LOAD_U(A1,A2)` |
| `deflection_amplification_uniform_load` | `=STABILITY.DEFLECTION_AMPLIFICATION_UNIFORM_LOAD_U(A1,0)` | `=STABILITY.DEFLECTION_AMPLIFICATION_UNIFORM_LOAD_U(A1,A2)` |
| `euler_load_foundation` | `=STABILITY.EULER_LOAD_FOUNDATION_U(A1,B1,C1,D1,0,0,0,0)` | `=STABILITY.EULER_LOAD_FOUNDATION_U(A1,B1,C1,D1,A2,B2,C2,D2)` |
| `euler_load` | `=STABILITY.EULER_LOAD_U(A1,B1,C1,0,0,0)` | `=STABILITY.EULER_LOAD_U(A1,B1,C1,A2,B2,C2)` |
| `euler_slenderness` | `=STABILITY.EULER_SLENDERNESS_U(A1,B1,0,0)` | `=STABILITY.EULER_SLENDERNESS_U(A1,B1,A2,B2)` |
| `euler_stress` | `=STABILITY.EULER_STRESS_U(A1,B1,0,0)` | `=STABILITY.EULER_STRESS_U(A1,B1,A2,B2)` |
| `flexural_torsional_load` | `=STABILITY.FLEXURAL_TORSIONAL_LOAD_U(A1,B1,C1,D1,E1,F1,0,0,0,0,0,0)` | `=STABILITY.FLEXURAL_TORSIONAL_LOAD_U(A1,B1,C1,D1,E1,F1,A2,B2,C2,D2,E2,F2)` |
| `flexural_torsional_symmetric` | `=STABILITY.FLEXURAL_TORSIONAL_SYMMETRIC_U(A1,B1,C1,0,0,0)` | `=STABILITY.FLEXURAL_TORSIONAL_SYMMETRIC_U(A1,B1,C1,A2,B2,C2)` |
| `g_for_k_braced` | `=STABILITY.G_FOR_K_BRACED_U(A1,B1,0,0)` | `=STABILITY.G_FOR_K_BRACED_U(A1,B1,A2,B2)` |
| `g_for_k_sway` | `=STABILITY.G_FOR_K_SWAY_U(A1,B1,0,0)` | `=STABILITY.G_FOR_K_SWAY_U(A1,B1,A2,B2)` |
| `johnson_stress` | `=STABILITY.JOHNSON_STRESS_U(A1,B1,C1,0,0,0)` | `=STABILITY.JOHNSON_STRESS_U(A1,B1,C1,A2,B2,C2)` |
| `johnson_transition` | `=STABILITY.JOHNSON_TRANSITION_U(A1,B1,0,0)` | `=STABILITY.JOHNSON_TRANSITION_U(A1,B1,A2,B2)` |
| `k_braced` | `=STABILITY.K_BRACED_U(A1,B1,0,0)` | `=STABILITY.K_BRACED_U(A1,B1,A2,B2)` |
| `k_sway` | `=STABILITY.K_SWAY_U(A1,B1,0,0)` | `=STABILITY.K_SWAY_U(A1,B1,A2,B2)` |
| `ltb_length` | `=STABILITY.LTB_LENGTH_U(A1,B1,C1,D1,E1,F1,0,0,0,0,0,0)` | `=STABILITY.LTB_LENGTH_U(A1,B1,C1,D1,E1,F1,A2,B2,C2,D2,E2,F2)` |
| `ltb_moment` | `=STABILITY.LTB_MOMENT_U(A1,B1,C1,D1,E1,F1,G1,H1,0,0,0,0,0,0,0,0)` | `=STABILITY.LTB_MOMENT_U(A1,B1,C1,D1,E1,F1,G1,H1,A2,B2,C2,D2,E2,F2,G2,H2)` |
| `ltb_moment_monosymmetric` | `=STABILITY.LTB_MOMENT_MONOSYMMETRIC_U(A1,B1,C1,D1,E1,F1,G1,0,0,0,0,0,0,0)` | `=STABILITY.LTB_MOMENT_MONOSYMMETRIC_U(A1,B1,C1,D1,E1,F1,G1,A2,B2,C2,D2,E2,F2,G2)` |
| `plate_critical_stress` | `=STABILITY.PLATE_CRITICAL_STRESS_U(A1,B1,C1,D1,E1,0,0,0,0,0)` | `=STABILITY.PLATE_CRITICAL_STRESS_U(A1,B1,C1,D1,E1,A2,B2,C2,D2,E2)` |
| `plate_k_biaxial` | `=STABILITY.PLATE_K_BIAXIAL_U(A1,B1,0,0)` | `=STABILITY.PLATE_K_BIAXIAL_U(A1,B1,A2,B2)` |
| `plate_k_compression` | `=STABILITY.PLATE_K_COMPRESSION_U(A1,0)` | `=STABILITY.PLATE_K_COMPRESSION_U(A1,A2)` |
| `plate_k_compression_clamped` | `=STABILITY.PLATE_K_COMPRESSION_CLAMPED_U(A1,0)` | `=STABILITY.PLATE_K_COMPRESSION_CLAMPED_U(A1,A2)` |
| `plate_k_compression_free_edge` | `=STABILITY.PLATE_K_COMPRESSION_FREE_EDGE_U(A1,B1,0,0)` | `=STABILITY.PLATE_K_COMPRESSION_FREE_EDGE_U(A1,B1,A2,B2)` |
| `rankine_stress` | `=STABILITY.RANKINE_STRESS_U(A1,B1,C1,0,0,0)` | `=STABILITY.RANKINE_STRESS_U(A1,B1,C1,A2,B2,C2)` |
| `secant_max_stress` | `=STABILITY.SECANT_MAX_STRESS_U(A1,B1,C1,D1,0,0,0,0)` | `=STABILITY.SECANT_MAX_STRESS_U(A1,B1,C1,D1,A2,B2,C2,D2)` |
| `secant_max_stress_unequal` | `=STABILITY.SECANT_MAX_STRESS_UNEQUAL_U(A1,B1,C1,D1,E1,0,0,0,0,0)` | `=STABILITY.SECANT_MAX_STRESS_UNEQUAL_U(A1,B1,C1,D1,E1,A2,B2,C2,D2,E2)` |
| `secant_yield_stress` | `=STABILITY.SECANT_YIELD_STRESS_U(A1,B1,C1,D1,0,0,0,0)` | `=STABILITY.SECANT_YIELD_STRESS_U(A1,B1,C1,D1,A2,B2,C2,D2)` |
| `secant_yield_stress_unequal` | `=STABILITY.SECANT_YIELD_STRESS_UNEQUAL_U(A1,B1,C1,D1,E1,0,0,0,0,0)` | `=STABILITY.SECANT_YIELD_STRESS_UNEQUAL_U(A1,B1,C1,D1,E1,A2,B2,C2,D2,E2)` |
| `stability_functions` | `=STABILITY.STABILITY_FUNCTIONS_U(A1,0)` | `=STABILITY.STABILITY_FUNCTIONS_U(A1,A2)` |
| `stepped_column_factor` | `=STABILITY.STEPPED_COLUMN_FACTOR_U(A1,B1,C1,D1,E1,F1,G1,0,0,0,0,0,0,0)` | `=STABILITY.STEPPED_COLUMN_FACTOR_U(A1,B1,C1,D1,E1,F1,G1,A2,B2,C2,D2,E2,F2,G2)` |
| `tangent_modulus` | `=STABILITY.TANGENT_MODULUS_U(A1,B1,C1,D1,0,0,0,0)` | `=STABILITY.TANGENT_MODULUS_U(A1,B1,C1,D1,A2,B2,C2,D2)` |
| `tangent_modulus_stress` | `=STABILITY.TANGENT_MODULUS_STRESS_U(A1,B1,C1,D1,0,0,0,0)` | `=STABILITY.TANGENT_MODULUS_STRESS_U(A1,B1,C1,D1,A2,B2,C2,D2)` |
| `torsional_load` | `=STABILITY.TORSIONAL_LOAD_U(A1,B1,C1,D1,E1,F1,0,0,0,0,0,0)` | `=STABILITY.TORSIONAL_LOAD_U(A1,B1,C1,D1,E1,F1,A2,B2,C2,D2,E2,F2)` |


## Technical notes

### Function table

The Excel name, its arguments, the C function and the result. [The C library](https://github.com/ricemath/ricemath-stability/blob/main/docs/c-api.md) holds the C functions.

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

The adapter's ABI enums (not worksheet arguments) are pinned in
[`xll_abi.h`](https://github.com/ricemath/ricemath-stability/blob/main/excel-xll/src/xll_abi.h):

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

### The declarations

[`excel-xll/src/xll_abi.h`](https://github.com/ricemath/ricemath-stability/blob/main/excel-xll/src/xll_abi.h) contains the project's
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

### Build checks

From the repository root, with mingw-w64 (`x86_64-w64-mingw32-gcc`), the Rust
`x86_64-pc-windows-gnu` target and Wine installed, run the project gate:

```sh
nice -n 10 bash tools/gate.sh
```

It also builds `target/xll/harness.exe`.
The XLL needs no separately installed Rust C-library DLL. The gate has no
signing step or certificate placeholder. Its last line on success is
`GATE GREEN`; read any `SKIPPED` messages, since a missing compiler or Rust
target skips XLL builds and checks, and missing Wine skips execution.


### Lint and tests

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
[`docs.inc`](https://github.com/ricemath/ricemath-stability/blob/main/excel-xll/tests/docs.inc), checks that every registered Excel id
has one function-table row, and compares the following block with results
from the loaded XLL. Missing documentation or an altered example fails the
harness; the first differing example line is printed with expected and found
text. The harness also prints replay diagnostics and its final failure count.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-stability/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-stability/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-stability/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-stability/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
