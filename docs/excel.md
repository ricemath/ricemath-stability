# ricemath-stability for Excel (Office.js add-in)

**Languages:** [Rust](https://github.com/ricemath/ricemath-stability/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-stability/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-stability/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-stability/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-stability/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-stability/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-stability/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-stability/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-stability/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-stability/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-stability/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-stability/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-stability/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-stability/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-stability/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-stability/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-stability/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-stability/blob/main/docs/pages/under-construction.md#vb)

ricemath-stability is a library of small calculations for slim parts that can bend, twist or buckle. Buckling means that a part under push suddenly bends away, even when the material is still strong. A thin ruler that you push on its ends does this. Engineers who design columns, beams, steel frames and thin plates need these numbers. So do students and people who write tools for them. You give the library sizes, material values and loads, and it gives back a force, a stress or a length. For example, you give the stiffness of a steel column and its length, and `euler_load` tells you the force at which the column starts to bend sideways. The library has no design rules and no safety factors: it gives the pure physical values.

This page is about the Excel functions `STABILITY.<NAME>` of the Office.js add-in. You type them in a cell as a formula. There are 40 functions. All of them work with 64-bit floating-point numbers (`double`).

There are two ways to bring these functions into Excel:

- **The Office.js add-in** (this page). It is a web add-in: Excel loads a small web page that holds the calculation code. It works in Excel on the web and in desktop Excel versions that support Office add-ins.
- **The XLL add-in.** An XLL is a file that desktop Excel for Windows loads directly. It is a different path. Read the [XLL page](https://github.com/ricemath/ricemath-stability/blob/main/docs/excel-xll.md) for it.

Load only one of the two at a time. Both use the same function names.

## Install

**Supported:** Excel versions that run Office.js custom functions (Excel on the web, and Microsoft 365 desktop Excel for Windows and Mac). You need Node.js 22 or later to build the add-in files.

Nothing is published: there is no store listing and no package. You build the add-in from a checkout and load it into Excel yourself. This is called sideloading.

1. Build the add-in files: `node excel/tools/addin.mjs build target/excel/dist`.
2. Serve the folder `target/excel/dist` over HTTPS on `localhost:3000`. Use a local certificate that Excel trusts. The URLs in the manifest are placeholders.
3. In Excel, use Insert > Add-ins > Upload My Add-in and choose `excel/manifest.xml`.
4. To check the manifest, run the online `office-addin-manifest validate` on it.

The import line: there is none. After the add-in loads, type a formula such as `=STABILITY.EULER_LOAD(200000, 1000000, 3000)` in a cell. Use the list separator of your Excel locale (a comma or a semicolon).

## Quick start

Type this on an empty sheet. The values are a steel column: E = 200000 N/mm², I = 1000000 mm⁴ and an effective length of 3000 mm.

```text
A1: 200000
A2: 1000000
A3: 3000
B1: =STABILITY.EULER_LOAD(A1, A2, A3)
```

Cell B1 shows `219324.542246`. This is the force in newtons at which the column starts to bend sideways.

To catch an error, put the call inside `IFERROR`. Here the length is below 0, so the add-in gives `#NUM!`. The text in the formula shows instead:

```text
B2: =IFERROR(STABILITY.EULER_LOAD(A1, A2, -A3), "Check the length")
```

Cell B2 shows `Check the length`.

## Functions

Arguments are in call order. All inputs are numbers. You can type a number or give a cell. "Force", "length" and "stress" mean any consistent set of units. For example, with newtons and millimetres, stress is in N/mm² and moment is in N·mm. Angles are in radians. A function with several results gives one row, and Excel spills it into the cells to the right.

| Function | What it does |
| --- | --- |
| [`STABILITY.EULER_LOAD`](#stabilityeuler_load) | Euler critical load of an ideal elastic column. |
| [`STABILITY.STEPPED_COLUMN_FACTOR`](#stabilitystepped_column_factor) | Smallest positive load factor of a two-segment fixed-free elastic column. |
| [`STABILITY.EULER_LOAD_FOUNDATION`](#stabilityeuler_load_foundation) | Critical load and half-wave number of a pinned column on a Winkler foundation. |
| [`STABILITY.EULER_STRESS`](#stabilityeuler_stress) | Euler critical stress for the slenderness L_eff / r. |
| [`STABILITY.EULER_SLENDERNESS`](#stabilityeuler_slenderness) | Slenderness at which the Euler stress equals the target stress. |
| [`STABILITY.SECANT_MAX_STRESS`](#stabilitysecant_max_stress) | Largest compressive stress of an eccentrically loaded pinned column. |
| [`STABILITY.SECANT_YIELD_STRESS`](#stabilitysecant_yield_stress) | Average stress that first reaches the supplied yield stress. |
| [`STABILITY.SECANT_MAX_STRESS_UNEQUAL`](#stabilitysecant_max_stress_unequal) | Largest compressive stress with unequal signed end eccentricities. |
| [`STABILITY.SECANT_YIELD_STRESS_UNEQUAL`](#stabilitysecant_yield_stress_unequal) | Average stress at first yield with unequal signed end eccentricities. |
| [`STABILITY.K_BRACED`](#stabilityk_braced) | Effective length factor of a braced frame column. |
| [`STABILITY.K_SWAY`](#stabilityk_sway) | Effective length factor of a sway frame column. |
| [`STABILITY.G_FOR_K_BRACED`](#stabilityg_for_k_braced) | End restraint for a target braced effective length factor. |
| [`STABILITY.G_FOR_K_SWAY`](#stabilityg_for_k_sway) | End restraint for a target sway effective length factor. |
| [`STABILITY.STABILITY_FUNCTIONS`](#stabilitystability_functions) | Stability coefficients of a compressed member. |
| [`STABILITY.AMPLIFICATION_UNIFORM_LOAD`](#stabilityamplification_uniform_load) | Moment amplification of a pinned member under uniform transverse load. |
| [`STABILITY.AMPLIFICATION_POINT_LOAD`](#stabilityamplification_point_load) | Moment amplification of a pinned member under a mid-span point load. |
| [`STABILITY.AMPLIFICATION_END_MOMENTS`](#stabilityamplification_end_moments) | Moment amplification of a pinned member loaded by end moments. |
| [`STABILITY.AMPLIFICATION_FIXED_UNIFORM_END`](#stabilityamplification_fixed_uniform_end) | Fixed-end moment amplification under uniform transverse load. |
| [`STABILITY.AMPLIFICATION_FIXED_UNIFORM_MID`](#stabilityamplification_fixed_uniform_mid) | Fixed-end member mid-span moment amplification under uniform load. |
| [`STABILITY.AMPLIFICATION_FIXED_POINT_LOAD`](#stabilityamplification_fixed_point_load) | Fixed-end member moment amplification under a central point load. |
| [`STABILITY.DEFLECTION_AMPLIFICATION_UNIFORM_LOAD`](#stabilitydeflection_amplification_uniform_load) | Pinned member mid-span deflection amplification under uniform load. |
| [`STABILITY.DEFLECTION_AMPLIFICATION_POINT_LOAD`](#stabilitydeflection_amplification_point_load) | Pinned member mid-span deflection amplification under a point load. |
| [`STABILITY.DEFLECTION_AMPLIFICATION_FIXED_UNIFORM_LOAD`](#stabilitydeflection_amplification_fixed_uniform_load) | Fixed-end member mid-span deflection amplification under uniform load. |
| [`STABILITY.DEFLECTION_AMPLIFICATION_FIXED_POINT_LOAD`](#stabilitydeflection_amplification_fixed_point_load) | Fixed-end member mid-span deflection amplification under point load. |
| [`STABILITY.JOHNSON_TRANSITION`](#stabilityjohnson_transition) | Slenderness where the Johnson parabola meets the Euler curve. |
| [`STABILITY.JOHNSON_STRESS`](#stabilityjohnson_stress) | Johnson compressive stress with Euler continuation. |
| [`STABILITY.RANKINE_STRESS`](#stabilityrankine_stress) | Rankine-Gordon compressive stress. |
| [`STABILITY.TANGENT_MODULUS`](#stabilitytangent_modulus) | Tangent modulus of the supplied Ramberg-Osgood curve. |
| [`STABILITY.TANGENT_MODULUS_STRESS`](#stabilitytangent_modulus_stress) | Tangent modulus buckling stress of a Ramberg-Osgood column. |
| [`STABILITY.LTB_MOMENT`](#stabilityltb_moment) | Elastic critical moment of a doubly symmetric beam under uniform moment. |
| [`STABILITY.LTB_LENGTH`](#stabilityltb_length) | Span giving the target uniform critical moment with k = kw = 1. |
| [`STABILITY.LTB_MOMENT_MONOSYMMETRIC`](#stabilityltb_moment_monosymmetric) | Elastic critical moment of a monosymmetric beam under uniform moment. |
| [`STABILITY.PLATE_K_COMPRESSION`](#stabilityplate_k_compression) | Simply supported plate coefficient under longitudinal compression. |
| [`STABILITY.PLATE_K_BIAXIAL`](#stabilityplate_k_biaxial) | Simply supported plate coefficient under biaxial stress. |
| [`STABILITY.PLATE_CRITICAL_STRESS`](#stabilityplate_critical_stress) | Critical stress of a plate for a supplied buckling coefficient. |
| [`STABILITY.PLATE_K_COMPRESSION_CLAMPED`](#stabilityplate_k_compression_clamped) | Plate coefficient with simply supported loaded and clamped unloaded edges. |
| [`STABILITY.PLATE_K_COMPRESSION_FREE_EDGE`](#stabilityplate_k_compression_free_edge) | Outstand plate coefficient with one free unloaded edge. |
| [`STABILITY.TORSIONAL_LOAD`](#stabilitytorsional_load) | Pure torsional buckling load. |
| [`STABILITY.FLEXURAL_TORSIONAL_SYMMETRIC`](#stabilityflexural_torsional_symmetric) | Smaller coupled buckling load of a section with one symmetry axis. |
| [`STABILITY.FLEXURAL_TORSIONAL_LOAD`](#stabilityflexural_torsional_load) | Smallest coupled buckling load of a section without symmetry. |

### `STABILITY.EULER_LOAD`

**In plain words:** Tells you the force at which a long, thin, straight column starts to bend sideways. You need it when you check that a column is not too slim for its load.

**Call:** `=STABILITY.EULER_LOAD(e, i, lEff)`. Type it in a cell. Each argument is a number or a cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `e` | Number | stress | Modulus of elasticity, a stress | finite and positive |
| `i` | Number | length⁴ | Second moment of area about the axis of bending, length to the fourth power | positive |
| `lEff` | Number | length | Effective length K L, a length | positive |

**Result:** The critical force, in the force unit that fits `e` and the lengths.

**Errors:** `e`, `i` or `l_eff` is not finite or is 0 or less; or the result is too large for the number type. Excel shows `#NUM!` in this case. Change the input so that it is inside the limits in the table.

**Example:**

```text
=STABILITY.EULER_LOAD(200000, 1000000, 3000)
219324.542246
```

**Method:** Euler's elastic buckling formula: pi squared times stiffness over effective length squared.

### `STABILITY.STEPPED_COLUMN_FACTOR`

**In plain words:** Tells you by what factor you can multiply two reference forces before a column with two different segments bends sideways. The base is fixed and the top is free.

**Call:** `=STABILITY.STEPPED_COLUMN_FACTOR(e, i1, l1, n1, i2, l2, n2)`. Type it in a cell. Each argument is a number or a cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `e` | Number | stress | Modulus of elasticity, a stress | positive |
| `i1` | Number | length⁴ | Second moment of area of segment 1 (fixed base) | positive |
| `l1` | Number | length | Length of segment 1 | positive |
| `n1` | Number | force | Reference compressive force in segment 1 | positive |
| `i2` | Number | length⁴ | Second moment of area of segment 2 (free top) | positive |
| `l2` | Number | length | Length of segment 2 | positive |
| `n2` | Number | force | Reference compressive force in segment 2 | positive |

**Result:** The load factor (no unit). It multiplies both reference forces.

**Errors:** A modulus, a second moment of area, a length or a reference force is not finite or is 0 or less; or no factor can be found. Excel shows `#NUM!` in this case. Change the input so that it is inside the limits in the table.

**Example:**

```text
=STABILITY.STEPPED_COLUMN_FACTOR(200000, 8000000, 2000, 100000, 4000000, 2000, 100000)
2.06723289674
```

**Method:** Finds the smallest positive load factor for which the stiffness of the two-segment column is zero.

### `STABILITY.EULER_LOAD_FOUNDATION`

**In plain words:** Tells you the force at which a pinned column on an elastic bed starts to bend sideways. The bed pushes back on the column along its whole length.

**Call:** `=STABILITY.EULER_LOAD_FOUNDATION(e, i, l, kF)`. The result is one row of two cells. Excel spills it into the cell on the right.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `e` | Number | stress | Modulus of elasticity, a stress | positive |
| `i` | Number | length⁴ | Second moment of area, length to the fourth power | positive |
| `l` | Number | length | Column length | positive |
| `kF` | Number | force / length² | Foundation force per length per deflection | zero or positive |

**Result:** One row of two cells: the critical force `P_cr` (a force), and the number of half waves `m` of the buckled shape (a whole number).

**Errors:** `e`, `i` or `l` is not finite or is 0 or less; or `kF` is not finite or is less than 0. Excel shows `#NUM!` in this case. Change the input so that it is inside the limits in the table.

**Example:**

```text
=STABILITY.EULER_LOAD_FOUNDATION(200000, 10000000, 4000, 0.5)
2044270.01927 | 1.00000000000
```

**Method:** Takes the lowest critical load over the whole numbers of half waves for a pinned column on a Winkler (spring) bed.

### `STABILITY.EULER_STRESS`

**In plain words:** Tells you the stress at which a column of a given slenderness starts to bend sideways. Use it when you know the slenderness and not the section.

**Call:** `=STABILITY.EULER_STRESS(e, slenderness)`. Type it in a cell. Each argument is a number or a cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `e` | Number | stress | Elastic modulus, a stress | finite and positive |
| `slenderness` | Number | none | Slenderness L_eff / r, dimensionless | finite and positive |

**Result:** The critical stress, in the unit of `e`.

**Errors:** `e` or `slenderness` is not finite or is 0 or less; or the result is too large. Excel shows `#NUM!` in this case. Change the input so that it is inside the limits in the table.

**Example:**

```text
=STABILITY.EULER_STRESS(200000, 80)
308.425137534
```

**Method:** Euler stress: pi squared times `e` over slenderness squared.

### `STABILITY.EULER_SLENDERNESS`

**In plain words:** Tells you how slim a column may be before a given stress makes it bend sideways. It is the reverse of `euler_stress`.

**Call:** `=STABILITY.EULER_SLENDERNESS(e, stress)`. Type it in a cell. Each argument is a number or a cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `e` | Number | stress | Elastic modulus, stress units | finite and positive |
| `stress` | Number | stress | Target stress, same units as e | finite and positive |

**Result:** The slenderness (no unit).

**Errors:** `e` or `stress` is not finite or is 0 or less; or the result is too large. Excel shows `#NUM!` in this case. Change the input so that it is inside the limits in the table.

**Example:**

```text
=STABILITY.EULER_SLENDERNESS(200000, 250)
88.8576587632
```

**Method:** Solves the Euler stress formula for the slenderness.

### `STABILITY.SECANT_MAX_STRESS`

**In plain words:** Tells you the largest stress in a column when the load does not push exactly on the centre line. Use it to see how much a small offset adds to the stress.

**Call:** `=STABILITY.SECANT_MAX_STRESS(sigma, e, slenderness, ecc)`. Type it in a cell. Each argument is a number or a cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sigma` | Number | stress | Average stress P / A | finite and nonnegative, below Euler stress |
| `e` | Number | stress | Elastic modulus, same stress units as sigma | finite and positive |
| `slenderness` | Number | none | L_eff / r, dimensionless | finite and positive |
| `ecc` | Number | none | Eccentricity ratio e_load c / r^2, dimensionless | finite and nonnegative |

**Result:** The largest stress, in the unit of `sigma`.

**Errors:** `sigma` is below 0, or is at or above the Euler stress; `e` or `slenderness` is 0 or less; `ecc` is below 0; an input is not finite; or the result is too large. Excel shows `#NUM!` in this case. Change the input so that it is inside the limits in the table.

**Example:**

```text
=STABILITY.SECANT_MAX_STRESS(100, 200000, 80, 0.2)
131.950636291
```

**Method:** The secant formula of a column with pinned ends and an offset load.

### `STABILITY.SECANT_YIELD_STRESS`

**In plain words:** Tells you the average stress at which an offset column first starts to yield (the material starts to deform for good). It is the reverse of `secant_max_stress`.

**Call:** `=STABILITY.SECANT_YIELD_STRESS(yield_stress, e, slenderness, ecc)`. Type it in a cell. Each argument is a number or a cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `yield_stress` | Number | stress | Yield stress | finite and positive |
| `e` | Number | stress | Elastic modulus, same stress units as yield_stress | finite and positive |
| `slenderness` | Number | none | L_eff / r, dimensionless | finite and positive |
| `ecc` | Number | none | Eccentricity ratio e_load c / r^2, dimensionless | finite and positive |

**Result:** The average stress at first yield, in the unit of `yield_stress`.

**Errors:** An input is not finite or is 0 or less; the search finds no answer; or the result is too large. Excel shows `#NUM!` in this case. Change the input so that it is inside the limits in the table.

**Example:**

```text
=STABILITY.SECANT_YIELD_STRESS(250, 200000, 80, 0.2)
167.069688192
```

**Method:** Searches by bisection for the stress at which the largest stress equals the yield stress.

### `STABILITY.SECANT_MAX_STRESS_UNEQUAL`

**In plain words:** Tells you the largest compressive stress in a column that has a different load offset at each end. The offsets are signed, so they can be on the same side or on opposite sides.

**Call:** `=STABILITY.SECANT_MAX_STRESS_UNEQUAL(sigma, e, slenderness, ecc_a, ecc_b)`. Type it in a cell. Each argument is a number or a cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `sigma` | Number | stress | Average stress P / A | finite and nonnegative, below Euler stress |
| `e` | Number | stress | Elastic modulus, same stress units as sigma | finite and positive |
| `slenderness` | Number | none | L_eff / r, dimensionless | finite and positive |
| `ecc_a` | Number | none | Signed end A eccentricity ratio e_a c / r^2, dimensionless | finite with /ecc_a/ <= ecc_b |
| `ecc_b` | Number | none | Signed end B eccentricity ratio e_b c / r^2, dimensionless | finite and nonnegative |

**Result:** The largest stress, in the unit of `sigma`.

**Errors:** `sigma` is less than 0 or is not below the Euler stress; or `e` or `slenderness` is not finite or is 0 or less; or an offset ratio is not finite, or `ecc_b` is less than 0, or the size of `ecc_a` is more than `ecc_b`. Excel shows `#NUM!` in this case. Change the input so that it is inside the limits in the table.

**Example:**

```text
=STABILITY.SECANT_MAX_STRESS_UNEQUAL(100, 200000, 80, 0.1, 0.2)
124.805874401
```

**Method:** Secant formula for a pinned column with unequal end eccentricities.

### `STABILITY.SECANT_YIELD_STRESS_UNEQUAL`

**In plain words:** Tells you the average stress at which the most loaded fibre of a column with unequal load offsets first reaches the yield stress.

**Call:** `=STABILITY.SECANT_YIELD_STRESS_UNEQUAL(yield_stress, e, slenderness, ecc_a, ecc_b)`. Type it in a cell. Each argument is a number or a cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `yield_stress` | Number | stress | Yield stress | finite and positive |
| `e` | Number | stress | Elastic modulus, same stress units as yield_stress | finite and positive |
| `slenderness` | Number | none | L_eff / r, dimensionless | finite and positive |
| `ecc_a` | Number | none | Signed end A eccentricity ratio e_a c / r^2, dimensionless | finite with /ecc_a/ <= ecc_b |
| `ecc_b` | Number | none | Signed end B eccentricity ratio e_b c / r^2, dimensionless | finite and nonnegative |

**Result:** The average stress `P / A` at first yield, in the unit of `yield_stress`.

**Errors:** `yield_stress`, `e` or `slenderness` is not finite or is 0 or less; or an offset ratio is not finite, or `ecc_b` is less than 0, or the size of `ecc_a` is more than `ecc_b`; or no root is found. Excel shows `#NUM!` in this case. Change the input so that it is inside the limits in the table.

**Example:**

```text
=STABILITY.SECANT_YIELD_STRESS_UNEQUAL(250, 200000, 80, 0.1, 0.2)
177.468096781
```

**Method:** Solves the secant formula for unequal end eccentricities for the average stress, with a bracketed root search.

### `STABILITY.K_BRACED`

**In plain words:** Tells you how long a column behaves, as a share of its real length, when the frame cannot sway. Use the answer with `euler_load`.

**Call:** `=STABILITY.K_BRACED(ga, gb)`. Type it in a cell. Each argument is a number or a cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `ga` | Number | none | End A column-to-beam sum(E I / L) ratio, dimensionless | finite and positive |
| `gb` | Number | none | End B column-to-beam sum(E I / L) ratio, dimensionless | finite and positive |

**Result:** The effective length factor K (no unit).

**Errors:** `ga` or `gb` is not finite or is 0 or less; the search finds no answer; or the result is not finite. Excel shows `#NUM!` in this case. Change the input so that it is inside the limits in the table.

**Example:**

```text
=STABILITY.K_BRACED(1, 2)
0.813262581500
```

**Method:** Solves the alignment chart equation for a frame that cannot sway, by a root search.

### `STABILITY.K_SWAY`

**In plain words:** Tells you how long a column behaves, as a share of its real length, when the frame can sway. The answer is more than 1.

**Call:** `=STABILITY.K_SWAY(ga, gb)`. Type it in a cell. Each argument is a number or a cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `ga` | Number | none | End A column-to-beam sum(E I / L) ratio, dimensionless | finite and positive |
| `gb` | Number | none | End B column-to-beam sum(E I / L) ratio, dimensionless | finite and positive |

**Result:** The effective length factor K (no unit), above 1.

**Errors:** `ga` or `gb` is not finite or is 0 or less; the search finds no answer; or the result is not finite. Excel shows `#NUM!` in this case. Change the input so that it is inside the limits in the table.

**Example:**

```text
=STABILITY.K_SWAY(1, 2)
1.44854591107
```

**Method:** Solves the alignment chart equation for a frame that can sway, by a root search.

### `STABILITY.G_FOR_K_BRACED`

**In plain words:** Tells you how stiff the restraint at one end of a braced frame column must be to reach a given effective length factor. It is the reverse of `k_braced`.

**Call:** `=STABILITY.G_FOR_K_BRACED(k, gb)`. Type it in a cell. Each argument is a number or a cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `k` | Number | none | Target effective length factor, dimensionless | finite in (1/2, 1), giving positive G |
| `gb` | Number | none | Other end restraint ratio, dimensionless | finite and positive |

**Result:** The restraint ratio `G` at end A (no unit).

**Errors:** `k` is not finite or is not between 1/2 and 1; or `gb` is not finite or is 0 or less; or the target gives no positive `G`. Excel shows `#NUM!` in this case. Change the input so that it is inside the limits in the table.

**Example:**

```text
=STABILITY.G_FOR_K_BRACED(0.8, 2)
0.825424985055
```

**Method:** Solves the alignment chart equation of a braced frame for the unknown end restraint.

### `STABILITY.G_FOR_K_SWAY`

**In plain words:** Tells you how stiff the restraint at one end of a sway frame column must be to reach a given effective length factor. It is the reverse of `k_sway`.

**Call:** `=STABILITY.G_FOR_K_SWAY(k, gb)`. Type it in a cell. Each argument is a number or a cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `k` | Number | none | Target effective length factor, dimensionless | finite above 1, giving positive G |
| `gb` | Number | none | Other end restraint ratio, dimensionless | finite and positive |

**Result:** The restraint ratio `G` at end A (no unit).

**Errors:** `k` is not finite or is not above 1; or `gb` is not finite or is 0 or less; or the target gives no positive `G`. Excel shows `#NUM!` in this case. Change the input so that it is inside the limits in the table.

**Example:**

```text
=STABILITY.G_FOR_K_SWAY(1.5, 2)
1.34073901279
```

**Method:** Solves the alignment chart equation of a sway frame for the unknown end restraint.

### `STABILITY.STABILITY_FUNCTIONS`

**In plain words:** Tells you how the end stiffness of a member drops when the member carries compression. Use it in a stiffness method.

**Call:** `=STABILITY.STABILITY_FUNCTIONS(p)`. The result is one row of two cells. Excel spills it into the cell on the right.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | Number | none | Load ratio P / P_e, dimensionless | finite in [0, 4) |

**Result:** One row of two cells: the stiffness coefficient `s` and the carry-over product `s c`. At `p = 0` they are 4 and 2.

**Errors:** `p` is not finite, is less than 0, or is 4 or more. Excel shows `#NUM!` in this case. Change the input so that it is inside the limits in the table.

**Example:**

```text
=STABILITY.STABILITY_FUNCTIONS(0.5)
3.29446547431 | 2.19364588102
```

**Method:** The stability functions of a compressed member, with sine and cosine terms and a series near zero.

### `STABILITY.AMPLIFICATION_UNIFORM_LOAD`

**In plain words:** Tells you by how much a compression force makes the bending of a column grow, when the sideways load is spread along the column.

**Call:** `=STABILITY.AMPLIFICATION_UNIFORM_LOAD(p)`. Type it in a cell. Each argument is a number or a cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | Number | none | Load ratio P / P_e, dimensionless | finite in [0, 1) |

**Result:** The factor by which the bending grows (no unit).

**Errors:** `p` is below 0, is 1 or more, or is not finite; or the result is too large. Excel shows `#NUM!` in this case. Change the input so that it is inside the limits in the table.

**Example:**

```text
=STABILITY.AMPLIFICATION_UNIFORM_LOAD(0.3)
1.44107433493
```

**Method:** A closed formula from the beam-column equation for pinned ends.

### `STABILITY.AMPLIFICATION_POINT_LOAD`

**In plain words:** Tells you by how much a compression force makes the bending of a column grow, when one sideways load acts at mid-span.

**Call:** `=STABILITY.AMPLIFICATION_POINT_LOAD(p)`. Type it in a cell. Each argument is a number or a cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | Number | none | Load ratio P / P_e, dimensionless | finite in [0, 1) |

**Result:** The factor by which the bending grows (no unit).

**Errors:** `p` is below 0, is 1 or more, or is not finite; or the result is too large. Excel shows `#NUM!` in this case. Change the input so that it is inside the limits in the table.

**Example:**

```text
=STABILITY.AMPLIFICATION_POINT_LOAD(0.3)
1.35106526256
```

**Method:** A closed formula from the beam-column equation for pinned ends.

### `STABILITY.AMPLIFICATION_END_MOMENTS`

**In plain words:** Tells you by how much a compression force makes the bending of a column grow, when moments act at the two ends.

**Call:** `=STABILITY.AMPLIFICATION_END_MOMENTS(p, beta)`. Type it in a cell. Each argument is a number or a cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | Number | none | Load ratio P / P_e, dimensionless | finite in [0, 1) |
| `beta` | Number | none | End moment ratio M_A / M_B with larger absolute M_B, dimensionless | finite in [-1, 1] |

**Result:** The factor by which the bending grows (no unit).

**Errors:** `p` is below 0, is 1 or more, or is not finite; `beta` is outside -1 to 1 or not finite; or the result is too large. Excel shows `#NUM!` in this case. Change the input so that it is inside the limits in the table.

**Example:**

```text
=STABILITY.AMPLIFICATION_END_MOMENTS(0.3, 0.5)
1.19636757116
```

**Method:** A closed formula from the beam-column equation for pinned ends.

### `STABILITY.AMPLIFICATION_FIXED_UNIFORM_END`

**In plain words:** Tells you how much the compression raises the end moment of a fixed-end member under a uniform load.

**Call:** `=STABILITY.AMPLIFICATION_FIXED_UNIFORM_END(p)`. Type it in a cell. Each argument is a number or a cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | Number | none | Load ratio P / P_e using pinned Euler load, dimensionless | finite in [0, 4) |

**Result:** The ratio of the end moment with the axial load to the end moment without it (no unit).

**Errors:** `p` is not finite, is less than 0, or is 4 or more. Excel shows `#NUM!` in this case. Change the input so that it is inside the limits in the table.

**Example:**

```text
=STABILITY.AMPLIFICATION_FIXED_UNIFORM_END(1)
1.21585420371
```

**Method:** Closed formula from the exact solution of the fixed-end beam-column under uniform load.

### `STABILITY.AMPLIFICATION_FIXED_UNIFORM_MID`

**In plain words:** Tells you how much the compression raises the mid-span moment of a fixed-end member under a uniform load.

**Call:** `=STABILITY.AMPLIFICATION_FIXED_UNIFORM_MID(p)`. Type it in a cell. Each argument is a number or a cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | Number | none | Load ratio P / P_e using pinned Euler load, dimensionless | finite in [0, 4) |

**Result:** The ratio of the mid-span moment with the axial load to the mid-span moment without it (no unit).

**Errors:** `p` is not finite, is less than 0, or is 4 or more. Excel shows `#NUM!` in this case. Change the input so that it is inside the limits in the table.

**Example:**

```text
=STABILITY.AMPLIFICATION_FIXED_UNIFORM_MID(1)
1.38801022679
```

**Method:** Closed formula from the exact solution of the fixed-end beam-column under uniform load.

### `STABILITY.AMPLIFICATION_FIXED_POINT_LOAD`

**In plain words:** Tells you how much the compression raises the moment of a fixed-end member that has a point load at mid-span.

**Call:** `=STABILITY.AMPLIFICATION_FIXED_POINT_LOAD(p)`. Type it in a cell. Each argument is a number or a cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | Number | none | Load ratio P / P_e using pinned Euler load, dimensionless | finite in [0, 4) |

**Result:** The ratio of the moment with the axial load to the moment without it (no unit).

**Errors:** `p` is not finite, is less than 0, or is 4 or more. Excel shows `#NUM!` in this case. Change the input so that it is inside the limits in the table.

**Example:**

```text
=STABILITY.AMPLIFICATION_FIXED_POINT_LOAD(1)
1.27323954474
```

**Method:** Closed formula from the exact solution of the fixed-end beam-column with a central point load.

### `STABILITY.DEFLECTION_AMPLIFICATION_UNIFORM_LOAD`

**In plain words:** Tells you how much the compression increases the mid-span deflection of a pinned member under a uniform load.

**Call:** `=STABILITY.DEFLECTION_AMPLIFICATION_UNIFORM_LOAD(p)`. Type it in a cell. Each argument is a number or a cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | Number | none | Load ratio P / P_e, dimensionless | finite in [0, 1) |

**Result:** The ratio of the deflection with the axial load to the deflection without it (no unit).

**Errors:** `p` is not finite, is less than 0, or is 1 or more. Excel shows `#NUM!` in this case. Change the input so that it is inside the limits in the table.

**Example:**

```text
=STABILITY.DEFLECTION_AMPLIFICATION_UNIFORM_LOAD(0.3)
1.43008555805
```

**Method:** Closed formula from the exact solution of the pinned beam-column under uniform load.

### `STABILITY.DEFLECTION_AMPLIFICATION_POINT_LOAD`

**In plain words:** Tells you how much the compression increases the mid-span deflection of a pinned member that has a point load at mid-span.

**Call:** `=STABILITY.DEFLECTION_AMPLIFICATION_POINT_LOAD(p)`. Type it in a cell. Each argument is a number or a cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | Number | none | Load ratio P / P_e, dimensionless | finite in [0, 1) |

**Result:** The ratio of the deflection with the axial load to the deflection without it (no unit).

**Errors:** `p` is not finite, is less than 0, or is 1 or more. Excel shows `#NUM!` in this case. Change the input so that it is inside the limits in the table.

**Example:**

```text
=STABILITY.DEFLECTION_AMPLIFICATION_POINT_LOAD(0.3)
1.42281391755
```

**Method:** Closed formula from the exact solution of the pinned beam-column with a central point load.

### `STABILITY.DEFLECTION_AMPLIFICATION_FIXED_UNIFORM_LOAD`

**In plain words:** Tells you how much the compression increases the mid-span deflection of a fixed-end member under a uniform load.

**Call:** `=STABILITY.DEFLECTION_AMPLIFICATION_FIXED_UNIFORM_LOAD(p)`. Type it in a cell. Each argument is a number or a cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | Number | none | Load ratio P / P_e using pinned Euler load, dimensionless | finite in [0, 4) |

**Result:** The ratio of the deflection with the axial load to the deflection without it (no unit).

**Errors:** `p` is not finite, is less than 0, or is 4 or more. Excel shows `#NUM!` in this case. Change the input so that it is inside the limits in the table.

**Example:**

```text
=STABILITY.DEFLECTION_AMPLIFICATION_FIXED_UNIFORM_LOAD(1)
1.32887779634
```

**Method:** Closed formula from the exact solution of the fixed-end beam-column under uniform load.

### `STABILITY.DEFLECTION_AMPLIFICATION_FIXED_POINT_LOAD`

**In plain words:** Tells you how much the compression increases the mid-span deflection of a fixed-end member that has a point load at mid-span.

**Call:** `=STABILITY.DEFLECTION_AMPLIFICATION_FIXED_POINT_LOAD(p)`. Type it in a cell. Each argument is a number or a cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `p` | Number | none | Load ratio P / P_e using pinned Euler load, dimensionless | finite in [0, 4) |

**Result:** The ratio of the deflection with the axial load to the deflection without it (no unit).

**Errors:** `p` is not finite, is less than 0, or is 4 or more. Excel shows `#NUM!` in this case. Change the input so that it is inside the limits in the table.

**Example:**

```text
=STABILITY.DEFLECTION_AMPLIFICATION_FIXED_POINT_LOAD(1)
1.32887779634
```

**Method:** Closed formula from the exact solution of the fixed-end beam-column with a central point load.

### `STABILITY.JOHNSON_TRANSITION`

**In plain words:** Tells you the slenderness where two column rules meet. Below it the column fails by yielding. Above it the column bends sideways.

**Call:** `=STABILITY.JOHNSON_TRANSITION(yield_stress, e)`. Type it in a cell. Each argument is a number or a cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `yield_stress` | Number | stress | Yield stress, same stress units as e | finite and positive |
| `e` | Number | stress | Elastic modulus, stress units | finite and positive |

**Result:** The transition slenderness (no unit).

**Errors:** `yield_stress` or `e` is not finite or is 0 or less; or the result is too large. Excel shows `#NUM!` in this case. Change the input so that it is inside the limits in the table.

**Example:**

```text
=STABILITY.JOHNSON_TRANSITION(250, 200000)
125.663706144
```

**Method:** Makes the parabola and the Euler curve meet with the same slope, and gives the slenderness at that point.

### `STABILITY.JOHNSON_STRESS`

**In plain words:** Tells you the failure stress of a column of a given slenderness, for short and long columns with one rule. Use it when a column may yield before it bends.

**Call:** `=STABILITY.JOHNSON_STRESS(yield_stress, e, slenderness)`. Type it in a cell. Each argument is a number or a cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `yield_stress` | Number | stress | Yield stress, same stress units as e | finite and positive |
| `e` | Number | stress | Elastic modulus, stress units | finite and positive |
| `slenderness` | Number | none | L_eff / r, dimensionless | finite and nonnegative |

**Result:** The stress, in the unit of `yield_stress`. A slenderness of 0 gives the yield stress.

**Errors:** `yield_stress` or `e` is 0 or less; `slenderness` is below 0; an input is not finite; or the result is too large. Excel shows `#NUM!` in this case. Change the input so that it is inside the limits in the table.

**Example:**

```text
=STABILITY.JOHNSON_STRESS(250, 200000, 80)
199.339408179
```

**Method:** A parabola below the transition slenderness, and the Euler stress above it.

### `STABILITY.RANKINE_STRESS`

**In plain words:** Tells you the failure stress of a column by a second rule. This rule blends yielding and sideways bending in one smooth curve.

**Call:** `=STABILITY.RANKINE_STRESS(yield_stress, e, slenderness)`. Type it in a cell. Each argument is a number or a cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `yield_stress` | Number | stress | Yield stress, same stress units as e | finite and positive |
| `e` | Number | stress | Elastic modulus, stress units | finite and positive |
| `slenderness` | Number | none | L_eff / r, dimensionless | finite and nonnegative |

**Result:** The stress, in the unit of `yield_stress`. A slenderness of 0 gives the yield stress.

**Errors:** `yield_stress` or `e` is 0 or less; `slenderness` is below 0; an input is not finite; or the result is too large. Excel shows `#NUM!` in this case. Change the input so that it is inside the limits in the table.

**Example:**

```text
=STABILITY.RANKINE_STRESS(250, 200000, 80)
138.078104299
```

**Method:** Combines the yield stress and the Euler stress as the reverse of the sum of their reverses.

### `STABILITY.TANGENT_MODULUS`

**In plain words:** Tells you how stiff a metal is at a given stress, when the stress-strain curve is not a straight line. The stiffness falls as the stress rises.

**Call:** `=STABILITY.TANGENT_MODULUS(e, sigma_02, n, sigma)`. Type it in a cell. Each argument is a number or a cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `e` | Number | stress | Elastic modulus, stress units | finite and positive |
| `sigma_02` | Number | stress | Reference stress at 0.002 offset strain, same units as e | finite and positive |
| `n` | Number | none | Ramberg-Osgood exponent, dimensionless | finite and greater than 1 |
| `sigma` | Number | stress | Applied stress, same units as e | finite and nonnegative |

**Result:** The tangent modulus, in the unit of `e`.

**Errors:** `e` or `sigma_02` is not finite or is 0 or less; or `n` is not finite or is 1 or less; or `sigma` is not finite or is less than 0. Excel shows `#NUM!` in this case. Change the input so that it is inside the limits in the table.

**Example:**

```text
=STABILITY.TANGENT_MODULUS(200000, 250, 10, 200)
63542.8241628
```

**Method:** Slope of the Ramberg-Osgood stress-strain curve at the given stress.

### `STABILITY.TANGENT_MODULUS_STRESS`

**In plain words:** Tells you the stress at which a column of a given slenderness bends sideways when the metal has a curved stress-strain line.

**Call:** `=STABILITY.TANGENT_MODULUS_STRESS(e, sigma_02, n, slenderness)`. Type it in a cell. Each argument is a number or a cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `e` | Number | stress | Elastic modulus, stress units | finite and positive |
| `sigma_02` | Number | stress | Reference stress at 0.002 offset strain, same units as e | finite and positive |
| `n` | Number | none | Ramberg-Osgood exponent, dimensionless | finite and greater than 1 |
| `slenderness` | Number | none | L_eff / r, dimensionless | finite and positive |

**Result:** The buckling stress, in the unit of `e`.

**Errors:** `e` or `sigma_02` is not finite or is 0 or less; or `n` is not finite or is 1 or less; or `slenderness` is not finite or is 0 or less; or no root is found. Excel shows `#NUM!` in this case. Change the input so that it is inside the limits in the table.

**Example:**

```text
=STABILITY.TANGENT_MODULUS_STRESS(200000, 250, 10, 80)
177.585658553
```

**Method:** Finds the stress at which the Euler stress that uses the tangent modulus equals the stress.

### `STABILITY.LTB_MOMENT`

**In plain words:** Tells you the bending moment at which a deep, narrow beam twists and falls sideways. You need it when a beam has no side support along its span.

**Call:** `=STABILITY.LTB_MOMENT(e, g, iy, j, cw, l, k, kw)`. Type it in a cell. Each argument is a number or a cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `e` | Number | stress | Elastic modulus, stress units | finite and positive |
| `g` | Number | stress | Shear modulus, same stress units as e | finite and positive |
| `iy` | Number | length⁴ | Lateral second moment of area, length^4 | finite and positive |
| `j` | Number | length⁴ | Torsion constant, length^4 | finite and positive |
| `cw` | Number | length⁶ | Warping constant, length^6 | finite and nonnegative |
| `l` | Number | length | Span between lateral supports, length units | finite and positive |
| `k` | Number | none | Lateral bending effective length factor, dimensionless | finite and positive |
| `kw` | Number | none | Warping effective length factor, dimensionless | finite and positive |

**Result:** The critical moment (force times length).

**Errors:** `cw` is below 0; any other input is 0 or less; an input is not finite; or the result is too large. Excel shows `#NUM!` in this case. Change the input so that it is inside the limits in the table.

**Example:**

```text
=STABILITY.LTB_MOMENT(200000, 77000, 15000000, 200000, 500000000000, 4000, 1, 1)
377690033.313
```

**Method:** The elastic formula for a beam with equal end moments, with one term for twisting and one for warping.

### `STABILITY.LTB_LENGTH`

**In plain words:** Tells you how long a beam may span between side supports before a given moment makes it fall sideways. It is the reverse of `ltb_moment` with both factors at 1.

**Call:** `=STABILITY.LTB_LENGTH(e, g, iy, j, cw, m)`. Type it in a cell. Each argument is a number or a cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `e` | Number | stress | Elastic modulus, stress units | finite and positive |
| `g` | Number | stress | Shear modulus, same stress units as e | finite and positive |
| `iy` | Number | length⁴ | Lateral second moment of area, length^4 | finite and positive |
| `j` | Number | length⁴ | Torsion constant, length^4 | finite and positive |
| `cw` | Number | length⁶ | Warping constant, length^6 | finite and nonnegative |
| `m` | Number | force × length | Target moment, force times length | finite and positive |

**Result:** The span (length).

**Errors:** `cw` is below 0; any other input is 0 or less; an input is not finite; or the result is too large. Excel shows `#NUM!` in this case. Change the input so that it is inside the limits in the table.

**Example:**

```text
=STABILITY.LTB_LENGTH(200000, 77000, 15000000, 200000, 500000000000, 200000000)
5772.62000466
```

**Method:** Solves the critical moment formula for the span.

### `STABILITY.LTB_MOMENT_MONOSYMMETRIC`

**In plain words:** Tells you the bending moment at which a beam with one axis of symmetry starts to twist and bend sideways. Use it for sections such as a T or a channel with unequal flanges.

**Call:** `=STABILITY.LTB_MOMENT_MONOSYMMETRIC(e, g, iy, j, cw, beta_x, l)`. Type it in a cell. Each argument is a number or a cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `e` | Number | stress | Elastic modulus, stress units | finite and positive |
| `g` | Number | stress | Shear modulus, same stress units as e | finite and positive |
| `iy` | Number | length⁴ | Lateral second moment of area, length^4 | finite and positive |
| `j` | Number | length⁴ | Torsion constant, length^4 | finite and positive |
| `cw` | Number | length⁶ | Warping constant, length^6 | finite and nonnegative |
| `beta_x` | Number | length | Signed monosymmetry parameter, length units | finite |
| `l` | Number | length | Span between lateral supports, length units | finite and positive |

**Result:** The critical moment, in force times length.

**Errors:** `e`, `g`, `iy`, `j` or `l` is not finite or is 0 or less; or `cw` is less than 0; or `beta_x` is not finite. Excel shows `#NUM!` in this case. Change the input so that it is inside the limits in the table.

**Example:**

```text
=STABILITY.LTB_MOMENT_MONOSYMMETRIC(200000, 77000, 15000000, 200000, 500000000000, 50, 4000)
426776710.931
```

**Method:** Elastic critical moment of a monosymmetric beam under uniform moment, with the monosymmetry term `beta_x`.

### `STABILITY.PLATE_K_COMPRESSION`

**In plain words:** Tells you the buckling coefficient of a flat rectangular plate that is pushed along its length. Use it before `plate_critical_stress`.

**Call:** `=STABILITY.PLATE_K_COMPRESSION(alpha)`. The result is one row of two cells. Excel spills it into the cell on the right.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `alpha` | Number | none | Length-to-width ratio a / b, dimensionless | finite and positive |

**Result:** One row of two cells: the coefficient `k` (no unit), and the number of half waves `m` of the buckled shape (a whole number).

**Errors:** `alpha` is not finite or is 0 or less; or `k` is too large. Excel shows `#NUM!` in this case. Change the input so that it is inside the limits in the table.

**Example:**

```text
=STABILITY.PLATE_K_COMPRESSION(1.5)
4.34027777778 | 2.00000000000
```

**Method:** Takes the lowest coefficient over the whole numbers of half waves, for a plate with simply supported edges.

### `STABILITY.PLATE_K_BIAXIAL`

**In plain words:** Tells you the buckling coefficient of a flat plate that is pushed along its length and also pushed or pulled across its width.

**Call:** `=STABILITY.PLATE_K_BIAXIAL(alpha, phi)`. The result is one row of two cells. Excel spills it into the cell on the right.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `alpha` | Number | none | Length-to-width ratio a / b, dimensionless | finite and positive |
| `phi` | Number | none | Transverse-to-longitudinal stress ratio, dimensionless | finite and at most 2 |

**Result:** One row of two cells: the coefficient `k` (no unit), and the number of half waves `m` of the buckled shape (a whole number).

**Errors:** `alpha` is 0 or less; `phi` is above 2; an input is not finite; or `k` is too large. Excel shows `#NUM!` in this case. Change the input so that it is inside the limits in the table.

**Example:**

```text
=STABILITY.PLATE_K_BIAXIAL(1.5, 0.5)
2.20915032680 | 1.00000000000
```

**Method:** Takes the lowest coefficient over the whole numbers of half waves, with the cross stress added.

### `STABILITY.PLATE_CRITICAL_STRESS`

**In plain words:** Tells you the stress at which a flat plate starts to buckle, when you know its coefficient, material, thickness and width.

**Call:** `=STABILITY.PLATE_CRITICAL_STRESS(k, e, nu, t, b)`. Type it in a cell. Each argument is a number or a cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `k` | Number | none | Buckling coefficient, dimensionless | finite and positive |
| `e` | Number | stress | Elastic modulus, stress units | finite and positive |
| `nu` | Number | none | Poisson ratio, dimensionless | finite in (-1, 1/2] |
| `t` | Number | length | Plate thickness, length units | finite and positive |
| `b` | Number | length | Plate width, same length units as t | finite and positive |

**Result:** The critical stress, in the unit of `e`.

**Errors:** `k`, `e`, `t` or `b` is 0 or less; `nu` is outside its range; an input is not finite; or the result is too large. Excel shows `#NUM!` in this case. Change the input so that it is inside the limits in the table.

**Example:**

```text
=STABILITY.PLATE_CRITICAL_STRESS(4, 200000, 0.3, 10, 300)
803.386601635
```

**Method:** The classic plate buckling formula: `k` times a stiffness term times thickness over width, squared.

### `STABILITY.PLATE_K_COMPRESSION_CLAMPED`

**In plain words:** Tells you the buckling coefficient of a flat plate that is pushed along its length. The loaded edges rest on supports and the other two edges are clamped.

**Call:** `=STABILITY.PLATE_K_COMPRESSION_CLAMPED(alpha)`. The result is one row of two cells. Excel spills it into the cell on the right.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `alpha` | Number | none | Length-to-width ratio a / b, dimensionless | finite and positive |

**Result:** One row of two cells: the coefficient `k` (no unit), and the number of half waves `m` of the buckled shape.

**Errors:** `alpha` is not finite or is 0 or less; or `k` is too large. Excel shows `#NUM!` in this case. Change the input so that it is inside the limits in the table.

**Example:**

```text
=STABILITY.PLATE_K_COMPRESSION_CLAMPED(1.5)
7.11592984932 | 2.00000000000
```

**Method:** Takes the lowest coefficient over the whole numbers of half waves for a plate with clamped unloaded edges.

### `STABILITY.PLATE_K_COMPRESSION_FREE_EDGE`

**In plain words:** Tells you the buckling coefficient of a plate that is pushed along its length and has one free side edge. Use it for a flange that sticks out of a section.

**Call:** `=STABILITY.PLATE_K_COMPRESSION_FREE_EDGE(alpha, nu)`. Type it in a cell. Each argument is a number or a cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `alpha` | Number | none | Length-to-width ratio a / b, dimensionless | finite and positive |
| `nu` | Number | none | Poisson ratio, dimensionless | finite in [0, 1/2]; lowest root must be supported |

**Result:** The coefficient `k` (no unit).

**Errors:** `alpha` is not finite or is 0 or less; or `nu` is not finite or is not between 0 and 1/2; or the lowest root is not supported. Excel shows `#NUM!` in this case. Change the input so that it is inside the limits in the table.

**Example:**

```text
=STABILITY.PLATE_K_COMPRESSION_FREE_EDGE(2, 0.3)
0.668138431916
```

**Method:** Finds the lowest root of the buckling condition of a plate with one free unloaded edge.

### `STABILITY.TORSIONAL_LOAD`

**In plain words:** Tells you the force at which a thin open section, such as an angle or a channel, starts to twist along its length.

**Call:** `=STABILITY.TORSIONAL_LOAD(e, g, j, cw, l_z, r0)`. Type it in a cell. Each argument is a number or a cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `e` | Number | stress | Elastic modulus, stress units | finite and positive |
| `g` | Number | stress | Shear modulus, same stress units as e | finite and positive |
| `j` | Number | length⁴ | Torsion constant, length^4 | finite and positive |
| `cw` | Number | length⁶ | Warping constant, length^6 | finite and nonnegative |
| `l_z` | Number | length | Effective torsional length, length units | finite and positive |
| `r0` | Number | length | Polar radius about the shear centre, length units | finite and positive |

**Result:** The force at which twisting starts.

**Errors:** `cw` is below 0; any other input is 0 or less; an input is not finite; or the result is too large. Excel shows `#NUM!` in this case. Change the input so that it is inside the limits in the table.

**Example:**

```text
=STABILITY.TORSIONAL_LOAD(200000, 77000, 200000, 500000000000, 4000, 100)
7708502.75068
```

**Method:** Adds the twist stiffness of the section and its warping stiffness, then divides by the polar radius squared.

### `STABILITY.FLEXURAL_TORSIONAL_SYMMETRIC`

**In plain words:** Tells you the buckling force of a column that bends and twists together, when the section has one line of symmetry.

**Call:** `=STABILITY.FLEXURAL_TORSIONAL_SYMMETRIC(py, pz, h)`. Type it in a cell. Each argument is a number or a cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `py` | Number | force | Euler flexural load, force units | finite and positive |
| `pz` | Number | force | Pure torsional load, same force units as py | finite and positive |
| `h` | Number | none | Coupling ratio 1 - y0^2 / r0^2, dimensionless | finite in (0, 1] |

**Result:** The smaller force at which bending and twisting buckle together.

**Errors:** `py`, `pz` or `h` is 0 or less; `h` is above 1; an input is not finite; or the result is too large. Excel shows `#NUM!` in this case. Change the input so that it is inside the limits in the table.

**Example:**

```text
=STABILITY.FLEXURAL_TORSIONAL_SYMMETRIC(1000000, 2000000, 0.8)
867217.781463
```

**Method:** Solves a quadratic equation and takes the smaller root.

### `STABILITY.FLEXURAL_TORSIONAL_LOAD`

**In plain words:** Tells you the buckling force of a column that bends and twists together, when the section has no line of symmetry.

**Call:** `=STABILITY.FLEXURAL_TORSIONAL_LOAD(px, py, pz, x0, y0, r0)`. Type it in a cell. Each argument is a number or a cell that holds a number.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `px` | Number | force | Principal-axis Euler load, force units | finite and positive |
| `py` | Number | force | Other principal-axis Euler load, same force units as px | finite and positive |
| `pz` | Number | force | Pure torsional load, same force units as px | finite and positive |
| `x0` | Number | length | Signed shear centre offset, length units | finite |
| `y0` | Number | length | Signed shear centre offset, same length units as x0 | finite |
| `r0` | Number | length | Polar radius about shear centre, same length units | finite and positive with r0^2 > x0^2 + y0^2 |

**Result:** The smallest force at which bending and twisting buckle together.

**Errors:** A force or `r0` is 0 or less; an offset is not finite; the offsets are too large for `r0`; the root search fails; or the result is too large. Excel shows `#NUM!` in this case. Change the input so that it is inside the limits in the table.

**Example:**

```text
=STABILITY.FLEXURAL_TORSIONAL_LOAD(1000000, 2000000, 3000000, 20, 30, 100)
980141.849984
```

**Method:** Finds the lowest root of the coupled cubic equation by a root search.


## Errors

The add-in turns an error of the library into an Excel error, and keeps a message.

| What went wrong | Excel error |
| --- | --- |
| An input is outside its limits (`invalid_input`) | `#NUM!` |
| An input or a result is not a finite number (`not_finite`) | `#NUM!` |
| A root search did not find a result (`not_converged`) | `#NUM!` |
| Any other wrong call (for example too many values) | `#VALUE!` |

The message has the form `<code> input <name>: <reason>`. Excel shows it when you point at the cell. An example is `invalid_input input l_eff: must be finite and greater than 0`. To fix the error, change the named input so that it is inside the limits in the function section.

Excel can show its own error before the add-in runs, for example when an argument is text that is not a number. Correct the argument.

## Number types

All numbers are 64-bit floating point (`double`). Excel has no single precision. A cell gives each argument as a number.

## Accuracy

The tests compared each function with an independent calculation (mpmath at 60 digits, and numpy and scipy). The [validation report](https://github.com/ricemath/ricemath-stability/blob/main/docs/validation-report.json) lists, for each function and number type, the number of rows tested and the largest error that was found. The add-in gives the same result bits as the Rust core for the same number type. The report is evidence for the tested cases. It is not a promise for every input. Near a critical load a small input change can cause a large change in the result.

Not in this language: euler_load_batch, euler_stress_batch, euler_slenderness_batch, batch_kernel, batch_force_scalar

## Uncertainty

Each function above has a twin with `_U` at the end of its name. The twin takes the same inputs in the same order, then one standard deviation for each input in the same order. A cell holds one number, so the plain name cannot take a number with a standard deviation: the `_U` name is needed. Existing formulas do not change.

Plain formula and `_U` formula, side by side (E = 200000, I = 1000000, effective length 3000, with standard deviations 2000, 10000 and 30):

```text
A1: 200000   A2: 1000000   A3: 3000
B1: =STABILITY.EULER_LOAD(A1, A2, A3)
B2: =STABILITY.EULER_LOAD_U(A1, A2, A3, 2000, 10000, 30)
```

B1 shows the plain result. B2 shows a row of three cells that spills to the right: the value (the same number as B1), the standard deviation of the result, and a note. A function with two outputs gives two rows. The note cell is empty, or it holds `near_limit: <input>` when the nominal value plus or minus 2 standard deviations of that input leaves the range of the input. The result is still complete. When an output is unavailable (the formula changes across the standard deviation of an input), the first two cells show `#N/A` and the note cell holds the reason.

An empty standard deviation cell counts as 0. A standard deviation that is negative, infinite or not a number gives `#NUM!` with a message that names `std_dev`. The standard deviation has the unit of its input. For a temperature it is a difference. The inputs are independent. The tests compare each `_U` function with the reference table `tests/data/uncertain_reference.tsv`.

The `_U` functions:

- `STABILITY.EULER_LOAD_U(e, i, lEff, u_e, u_i, u_lEff)`
- `STABILITY.STEPPED_COLUMN_FACTOR_U(e, i1, l1, n1, i2, l2, n2, u_e, u_i1, u_l1, u_n1, u_i2, u_l2, u_n2)`
- `STABILITY.EULER_LOAD_FOUNDATION_U(e, i, l, kF, u_e, u_i, u_l, u_kF)`
- `STABILITY.EULER_STRESS_U(e, slenderness, u_e, u_slenderness)`
- `STABILITY.EULER_SLENDERNESS_U(e, stress, u_e, u_stress)`
- `STABILITY.SECANT_MAX_STRESS_U(sigma, e, slenderness, ecc, u_sigma, u_e, u_slenderness, u_ecc)`
- `STABILITY.SECANT_YIELD_STRESS_U(yield_stress, e, slenderness, ecc, u_yield_stress, u_e, u_slenderness, u_ecc)`
- `STABILITY.SECANT_MAX_STRESS_UNEQUAL_U(sigma, e, slenderness, ecc_a, ecc_b, u_sigma, u_e, u_slenderness, u_ecc_a, u_ecc_b)`
- `STABILITY.SECANT_YIELD_STRESS_UNEQUAL_U(yield_stress, e, slenderness, ecc_a, ecc_b, u_yield_stress, u_e, u_slenderness, u_ecc_a, u_ecc_b)`
- `STABILITY.K_BRACED_U(ga, gb, u_ga, u_gb)`
- `STABILITY.K_SWAY_U(ga, gb, u_ga, u_gb)`
- `STABILITY.G_FOR_K_BRACED_U(k, gb, u_k, u_gb)`
- `STABILITY.G_FOR_K_SWAY_U(k, gb, u_k, u_gb)`
- `STABILITY.STABILITY_FUNCTIONS_U(p, u_p)`
- `STABILITY.AMPLIFICATION_UNIFORM_LOAD_U(p, u_p)`
- `STABILITY.AMPLIFICATION_POINT_LOAD_U(p, u_p)`
- `STABILITY.AMPLIFICATION_END_MOMENTS_U(p, beta, u_p, u_beta)`
- `STABILITY.AMPLIFICATION_FIXED_UNIFORM_END_U(p, u_p)`
- `STABILITY.AMPLIFICATION_FIXED_UNIFORM_MID_U(p, u_p)`
- `STABILITY.AMPLIFICATION_FIXED_POINT_LOAD_U(p, u_p)`
- `STABILITY.DEFLECTION_AMPLIFICATION_UNIFORM_LOAD_U(p, u_p)`
- `STABILITY.DEFLECTION_AMPLIFICATION_POINT_LOAD_U(p, u_p)`
- `STABILITY.DEFLECTION_AMPLIFICATION_FIXED_UNIFORM_LOAD_U(p, u_p)`
- `STABILITY.DEFLECTION_AMPLIFICATION_FIXED_POINT_LOAD_U(p, u_p)`
- `STABILITY.JOHNSON_TRANSITION_U(yield_stress, e, u_yield_stress, u_e)`
- `STABILITY.JOHNSON_STRESS_U(yield_stress, e, slenderness, u_yield_stress, u_e, u_slenderness)`
- `STABILITY.RANKINE_STRESS_U(yield_stress, e, slenderness, u_yield_stress, u_e, u_slenderness)`
- `STABILITY.TANGENT_MODULUS_U(e, sigma_02, n, sigma, u_e, u_sigma_02, u_n, u_sigma)`
- `STABILITY.TANGENT_MODULUS_STRESS_U(e, sigma_02, n, slenderness, u_e, u_sigma_02, u_n, u_slenderness)`
- `STABILITY.LTB_MOMENT_U(e, g, iy, j, cw, l, k, kw, u_e, u_g, u_iy, u_j, u_cw, u_l, u_k, u_kw)`
- `STABILITY.LTB_LENGTH_U(e, g, iy, j, cw, m, u_e, u_g, u_iy, u_j, u_cw, u_m)`
- `STABILITY.LTB_MOMENT_MONOSYMMETRIC_U(e, g, iy, j, cw, beta_x, l, u_e, u_g, u_iy, u_j, u_cw, u_beta_x, u_l)`
- `STABILITY.PLATE_K_COMPRESSION_U(alpha, u_alpha)`
- `STABILITY.PLATE_K_BIAXIAL_U(alpha, phi, u_alpha, u_phi)`
- `STABILITY.PLATE_CRITICAL_STRESS_U(k, e, nu, t, b, u_k, u_e, u_nu, u_t, u_b)`
- `STABILITY.PLATE_K_COMPRESSION_CLAMPED_U(alpha, u_alpha)`
- `STABILITY.PLATE_K_COMPRESSION_FREE_EDGE_U(alpha, nu, u_alpha, u_nu)`
- `STABILITY.TORSIONAL_LOAD_U(e, g, j, cw, l_z, r0, u_e, u_g, u_j, u_cw, u_l_z, u_r0)`
- `STABILITY.FLEXURAL_TORSIONAL_SYMMETRIC_U(py, pz, h, u_py, u_pz, u_h)`
- `STABILITY.FLEXURAL_TORSIONAL_LOAD_U(px, py, pz, x0, y0, r0, u_px, u_py, u_pz, u_x0, u_y0, u_r0)`

Functions that Excel does not have today have no `_U` twin: A function that is in no custom function is not in scope. The batch functions (euler_load_batch, euler_stress_batch, euler_slenderness_batch, batch_kernel, batch_force_scalar) are listed above under "Not in this language".

## Release notes

Newest first. Only changes that an Excel user can see are listed.

- **Unreleased:** Office.js add-in for Excel with 40 functions and 40 `_U` twins that take standard deviations. Build it from a checkout. It is in no store and no package registry.
- **0.1.1 and 0.1.0 (2026-12-08):** no Excel add-in. These releases hold the Rust crate.

The full list is in the [CHANGELOG](https://github.com/ricemath/ricemath-stability/blob/main/CHANGELOG.md).

## Help

To report a fault or ask a question, use the [issues page](https://github.com/ricemath/ricemath-stability/issues).

## Technical notes

### How it works

- One shared runtime page, `excel/src/functions.html`, loads the wasm module once and gives it to every function with `setEngine`.
- The file `excel/generated/functions.json` is generated from the JSDoc of `excel/src/functions.ts` (`@customfunction`, `@param`, `@returns`). The gate checks that it is current.
- The Rust code is the crate itself. The module `wasm/` exports the calls, and the wrapper `wasm/js/stability.js` turns them into JavaScript functions. The add-in has no numeric code of its own.

### How the checks run

The gate runs these steps for `excel/`:

- `node excel/tools/addin.mjs functions-json --check` and `check-manifest`.
- `tsc` with `--strict` and `--erasableSyntaxOnly` on the sources and the tests.
- `eslint --max-warnings 0` and `prettier --check`.
- The tests `excel/tests/*.test.ts` with `node --test`. They need no Excel. They replay the fixtures through the wasm module and compare the bits with the native build. The test `excel/tests/docs.test.ts` also runs every example of this page and checks the printed result.
- The build of the add-in files.

The host tools are in a prefix. Install them once:

```sh
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
```

An exception of a lint has a rule and a reason, on one line: `// eslint-disable-next-line <rule> -- <reason>`. The gate rejects any other form.

### Example program

The program `excel/examples/example.ts` takes the path of the wasm module and prints some cells as an Excel user sees them: five values with 12 significant digits and three error cells. The test `excel/tests/docs.test.ts` runs it and compares the output with the block below.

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

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-stability/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-stability/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
