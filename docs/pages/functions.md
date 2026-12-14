# ricemath-stability

**Languages:** [Rust](https://github.com/ricemath/ricemath-stability/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-stability/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-stability/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-stability/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-stability/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-stability/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-stability/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-stability/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-stability/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-stability/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-stability/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-stability/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-stability/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-stability/blob/main/docs/excel-xll.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-stability/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-stability/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-stability/blob/main/docs/pages/under-construction.md#vb)

## In plain words

ricemath-stability is a library of small calculations for slim parts that can bend, twist or buckle. Buckling means that a part under push suddenly bends away, even when the material is still strong. A thin ruler that you push on its ends does this. Engineers who design columns, beams, steel frames and thin plates need these numbers. So do students and people who write tools for them. You give the library sizes, material values and loads, and it gives back a force, a stress or a length. For example, you give the stiffness of a steel column and its length, and `euler_load` tells you the force at which the column starts to bend sideways. The library has no design rules and no safety factors: it gives the pure physical values.

## Words to know

- **Buckling:** a sudden sideways bend or twist of a part that is under push.
- **Column:** a straight part that carries a push along its length.
- **Stress:** force divided by area. Use one unit, for example Pa, for all stresses.
- **Elastic modulus (`e`):** how stiff a material is when you stretch or push it.
- **Shear modulus (`g`):** how stiff a material is when you twist or slide it.
- **Yield stress:** the stress at which a material starts to deform for good.
- **Second moment of area (`i`):** a number for a cross-section that tells how well it resists bending.
- **Radius of gyration:** a length from the cross-section; a wide section has a larger one.
- **Slenderness:** effective length divided by radius of gyration. A larger number means a slimmer column.
- **Effective length:** the length of an equal column with pinned ends. The end supports change it.
- **Euler load:** the force at which a perfect, straight, elastic column starts to bend sideways.
- **Eccentricity:** the distance between the line of the load and the centre line of the column.
- **Torsion constant (`j`):** how well a section resists twisting.
- **Warping constant (`cw`):** how well an open section resists the bending of its flat cross-section out of its plane when it twists.
- **Shear centre:** the point of a section where a force causes no twist.
- **Poisson's ratio (`nu`):** how much a material gets thinner when you stretch it.
- **Aspect ratio:** length of a plate divided by its width.
- **Half wave:** one bulge of a buckled plate.
- **Moment:** a bending effect, force times distance.

Use one set of units for all inputs. Each function gives an error, and not a wrong number, when an input is outside its range.

## Column buckling (Euler)

### euler_load

**In plain words:** Tells you the force at which a long, thin, straight column starts to bend sideways. You need it when you check that a column is not too slim for its load.

**Inputs:**
- `e`: elastic modulus of the material, a stress (for example Pa). Finite, above 0.
- `i`: second moment of area of the cross-section (length to the power 4). Finite, above 0.
- `l_eff`: effective length of the column (length). Finite, above 0.

**Result:** The critical force, in the force unit that fits `e` and the lengths.

**It fails when:** `e`, `i` or `l_eff` is not finite or is 0 or less; or the result is too large for the number type.

**Method:** Euler's elastic buckling formula: pi squared times stiffness over effective length squared.

### euler_stress

**In plain words:** Tells you the stress at which a column of a given slenderness starts to bend sideways. Use it when you know the slenderness and not the section.

**Inputs:**
- `e`: elastic modulus (stress). Finite, above 0.
- `slenderness`: effective length divided by radius of gyration (no unit). Finite, above 0.

**Result:** The critical stress, in the unit of `e`.

**It fails when:** `e` or `slenderness` is not finite or is 0 or less; or the result is too large.

**Method:** Euler stress: pi squared times `e` over slenderness squared.

### euler_slenderness

**In plain words:** Tells you how slim a column may be before a given stress makes it bend sideways. It is the reverse of `euler_stress`.

**Inputs:**
- `e`: elastic modulus (stress). Finite, above 0.
- `stress`: target stress, same unit as `e`. Finite, above 0.

**Result:** The slenderness (no unit).

**It fails when:** `e` or `stress` is not finite or is 0 or less; or the result is too large.

**Method:** Solves the Euler stress formula for the slenderness.

## Column stress with load offset or yielding

### euler_load_batch

**In plain words:** Runs `euler_load` on each lane of three slices. Each lane has the same bits as the single call. Use it for many inputs at once.

**Inputs:**
- `e`, `i` and `l_eff`: slices of the same length as `out`.

**Result:** One result in `out` for each lane. A lane with a bad input holds the error of the single call.

**It fails when:** A slice has a length that differs from the others. Nothing is written then.

**Method:** The same formula as the single call, in blocks of 64 lanes.

### euler_stress_batch

**In plain words:** Runs `euler_stress` on each lane of two slices. Each lane has the same bits as the single call. Use it for many inputs at once.

**Inputs:**
- `e` and `slenderness`: slices of the same length as `out`.

**Result:** One result in `out` for each lane. A lane with a bad input holds the error of the single call.

**It fails when:** A slice has a length that differs from the others. Nothing is written then.

**Method:** The same formula as the single call, in blocks of 64 lanes.

### euler_slenderness_batch

**In plain words:** Runs `euler_slenderness` on each lane of two slices. Each lane has the same bits as the single call. Use it for many inputs at once.

**Inputs:**
- `e` and `stress`: slices of the same length as `out`.

**Result:** One result in `out` for each lane. A lane with a bad input holds the error of the single call.

**It fails when:** A slice has a length that differs from the others. Nothing is written then.

**Method:** The same formula as the single call, in blocks of 64 lanes.

### batch_kernel

**In plain words:** Tells you the name of the code that runs the batch functions. Today it is `scalar`.

**Inputs:**
- None.

**Result:** The name of the kernel, as text.

**It fails when:** It does not fail.

**Method:** Returns a fixed name.

### secant_max_stress

**In plain words:** Tells you the largest stress in a column when the load does not push exactly on the centre line. Use it to see how much a small offset adds to the stress.

**Inputs:**
- `sigma`: average stress, force over area (stress). Finite, 0 or more, and below the Euler stress of the column.
- `e`: elastic modulus, same unit. Finite, above 0.
- `slenderness`: effective length over radius of gyration (no unit). Finite, above 0.
- `ecc`: offset ratio, offset times distance to the edge over radius of gyration squared (no unit). Finite, 0 or more.

**Result:** The largest stress, in the unit of `sigma`.

**It fails when:** `sigma` is below 0, or is at or above the Euler stress; `e` or `slenderness` is 0 or less; `ecc` is below 0; an input is not finite; or the result is too large.

**Method:** The secant formula of a column with pinned ends and an offset load.

### secant_yield_stress

**In plain words:** Tells you the average stress at which an offset column first starts to yield (the material starts to deform for good). It is the reverse of `secant_max_stress`.

**Inputs:**
- `yield_stress`: yield stress of the material (stress). Finite, above 0.
- `e`: elastic modulus, same unit. Finite, above 0.
- `slenderness`: no unit. Finite, above 0.
- `ecc`: offset ratio, as for `secant_max_stress` (no unit). Finite, above 0.

**Result:** The average stress at first yield, in the unit of `yield_stress`.

**It fails when:** An input is not finite or is 0 or less; the search finds no answer; or the result is too large.

**Method:** Searches by bisection for the stress at which the largest stress equals the yield stress.

### johnson_transition

**In plain words:** Tells you the slenderness where two column rules meet. Below it the column fails by yielding. Above it the column bends sideways.

**Inputs:**
- `yield_stress`: yield stress (stress). Finite, above 0.
- `e`: elastic modulus, same unit. Finite, above 0.

**Result:** The transition slenderness (no unit).

**It fails when:** `yield_stress` or `e` is not finite or is 0 or less; or the result is too large.

**Method:** Makes the parabola and the Euler curve meet with the same slope, and gives the slenderness at that point.

### johnson_stress

**In plain words:** Tells you the failure stress of a column of a given slenderness, for short and long columns with one rule. Use it when a column may yield before it bends.

**Inputs:**
- `yield_stress`: yield stress (stress). Finite, above 0.
- `e`: elastic modulus, same unit. Finite, above 0.
- `slenderness`: no unit. Finite, 0 or more.

**Result:** The stress, in the unit of `yield_stress`. A slenderness of 0 gives the yield stress.

**It fails when:** `yield_stress` or `e` is 0 or less; `slenderness` is below 0; an input is not finite; or the result is too large.

**Method:** A parabola below the transition slenderness, and the Euler stress above it.

### rankine_stress

**In plain words:** Tells you the failure stress of a column by a second rule. This rule blends yielding and sideways bending in one smooth curve.

**Inputs:**
- `yield_stress`: yield stress (stress). Finite, above 0.
- `e`: elastic modulus, same unit. Finite, above 0.
- `slenderness`: no unit. Finite, 0 or more.

**Result:** The stress, in the unit of `yield_stress`. A slenderness of 0 gives the yield stress.

**It fails when:** `yield_stress` or `e` is 0 or less; `slenderness` is below 0; an input is not finite; or the result is too large.

**Method:** Combines the yield stress and the Euler stress as the reverse of the sum of their reverses.

## Frame columns (effective length)

### k_braced

**In plain words:** Tells you how long a column behaves, as a share of its real length, when the frame cannot sway. Use the answer with `euler_load`.

**Inputs:**
- `ga`: stiffness ratio at one end, the sum of column stiffness over the sum of beam stiffness (no unit). Finite, above 0. Tested from 0.000001 to 1000000.
- `gb`: same ratio at the other end. Finite, above 0.

**Result:** The effective length factor K (no unit).

**It fails when:** `ga` or `gb` is not finite or is 0 or less; the search finds no answer; or the result is not finite.

**Method:** Solves the alignment chart equation for a frame that cannot sway, by a root search.

### k_sway

**In plain words:** Tells you how long a column behaves, as a share of its real length, when the frame can sway. The answer is more than 1.

**Inputs:**
- `ga`: stiffness ratio at one end (no unit). Finite, above 0. Tested from 0.000001 to 1000000.
- `gb`: same ratio at the other end. Finite, above 0.

**Result:** The effective length factor K (no unit), above 1.

**It fails when:** `ga` or `gb` is not finite or is 0 or less; the search finds no answer; or the result is not finite.

**Method:** Solves the alignment chart equation for a frame that can sway, by a root search.

## Twisting, and bending with twisting

### torsional_load

**In plain words:** Tells you the force at which a thin open section, such as an angle or a channel, starts to twist along its length.

**Inputs:**
- `e`: elastic modulus (stress). Finite, above 0.
- `g`: shear modulus (stress). Finite, above 0.
- `j`: torsion constant (length to the power 4). Finite, above 0.
- `cw`: warping constant (length to the power 6). Finite, 0 or more.
- `l_z`: effective length for twisting (length). Finite, above 0.
- `r0`: polar radius of gyration about the shear centre (length). Finite, above 0.

**Result:** The force at which twisting starts.

**It fails when:** `cw` is below 0; any other input is 0 or less; an input is not finite; or the result is too large.

**Method:** Adds the twist stiffness of the section and its warping stiffness, then divides by the polar radius squared.

### flexural_torsional_symmetric

**In plain words:** Tells you the buckling force of a column that bends and twists together, when the section has one line of symmetry.

**Inputs:**
- `py`: Euler force for bending (force). Finite, above 0.
- `pz`: force for pure twisting (force). Finite, above 0.
- `h`: shape factor (no unit). Above 0 and at most 1.

**Result:** The smaller force at which bending and twisting buckle together.

**It fails when:** `py`, `pz` or `h` is 0 or less; `h` is above 1; an input is not finite; or the result is too large.

**Method:** Solves a quadratic equation and takes the smaller root.

### flexural_torsional_load

**In plain words:** Tells you the buckling force of a column that bends and twists together, when the section has no line of symmetry.

**Inputs:**
- `px`: Euler force about the first axis (force). Finite, above 0.
- `py`: Euler force about the second axis (force). Finite, above 0.
- `pz`: force for pure twisting (force). Finite, above 0.
- `x0`: shear centre offset in the first direction (length). Finite; it may be negative.
- `y0`: shear centre offset in the second direction (length). Finite; it may be negative.
- `r0`: polar radius about the shear centre (length). Finite, above 0. Its square must be above `x0` squared plus `y0` squared.

**Result:** The smallest force at which bending and twisting buckle together.

**It fails when:** A force or `r0` is 0 or less; an offset is not finite; the offsets are too large for `r0`; the root search fails; or the result is too large.

**Method:** Finds the lowest root of the coupled cubic equation by a root search.

## Beam sideways buckling

### ltb_moment

**In plain words:** Tells you the bending moment at which a deep, narrow beam twists and falls sideways. You need it when a beam has no side support along its span.

**Inputs:**
- `e`: elastic modulus (stress). Finite, above 0.
- `g`: shear modulus (stress). Finite, above 0.
- `iy`: second moment of area about the weak axis (length to the power 4). Finite, above 0.
- `j`: torsion constant (length to the power 4). Finite, above 0.
- `cw`: warping constant (length to the power 6). Finite, 0 or more.
- `l`: span between side supports (length). Finite, above 0.
- `k`: effective length factor for sideways bending (no unit). Finite, above 0.
- `kw`: effective length factor for warping (no unit). Finite, above 0.

**Result:** The critical moment (force times length).

**It fails when:** `cw` is below 0; any other input is 0 or less; an input is not finite; or the result is too large.

**Method:** The elastic formula for a beam with equal end moments, with one term for twisting and one for warping.

### ltb_length

**In plain words:** Tells you how long a beam may span between side supports before a given moment makes it fall sideways. It is the reverse of `ltb_moment` with both factors at 1.

**Inputs:**
- `e`: elastic modulus (stress). Finite, above 0.
- `g`: shear modulus (stress). Finite, above 0.
- `iy`: weak axis second moment of area (length to the power 4). Finite, above 0.
- `j`: torsion constant (length to the power 4). Finite, above 0.
- `cw`: warping constant (length to the power 6). Finite, 0 or more.
- `m`: target moment (force times length). Finite, above 0.

**Result:** The span (length).

**It fails when:** `cw` is below 0; any other input is 0 or less; an input is not finite; or the result is too large.

**Method:** Solves the critical moment formula for the span.

## Plate buckling

### plate_k_compression

**In plain words:** Tells you the buckling coefficient of a flat rectangular plate that is pushed along its length. Use it before `plate_critical_stress`.

**Inputs:**
- `alpha`: length over width of the plate (no unit). Finite, above 0. Tested from 0.1 to 1000000.

**Result:** Two numbers: the coefficient `k` (no unit), and the number of half waves `m` of the buckled shape (as a float).

**It fails when:** `alpha` is not finite or is 0 or less; or `k` is too large.

**Method:** Takes the lowest coefficient over the whole numbers of half waves, for a plate with simply supported edges.

### plate_k_biaxial

**In plain words:** Tells you the buckling coefficient of a flat plate that is pushed along its length and also pushed or pulled across its width.

**Inputs:**
- `alpha`: length over width (no unit). Finite, above 0. Tested from 0.1 to 1000000.
- `phi`: cross stress over length stress (no unit). Finite, at most 2. A negative value means a pull.

**Result:** Two numbers: the coefficient `k`, and the number of half waves `m` (as a float).

**It fails when:** `alpha` is 0 or less; `phi` is above 2; an input is not finite; or `k` is too large.

**Method:** Takes the lowest coefficient over the whole numbers of half waves, with the cross stress added.

### plate_critical_stress

**In plain words:** Tells you the stress at which a flat plate starts to buckle, when you know its coefficient, material, thickness and width.

**Inputs:**
- `k`: buckling coefficient (no unit). Finite, above 0.
- `e`: elastic modulus (stress). Finite, above 0.
- `nu`: Poisson's ratio of the material, how much it gets thinner when you stretch it (no unit). Finite, above -1 and at most 0.5.
- `t`: plate thickness (length). Finite, above 0.
- `b`: plate width (length, same unit as `t`). Finite, above 0.

**Result:** The critical stress, in the unit of `e`.

**It fails when:** `k`, `e`, `t` or `b` is 0 or less; `nu` is outside its range; an input is not finite; or the result is too large.

**Method:** The classic plate buckling formula: `k` times a stiffness term times thickness over width, squared.

## Beam-columns (bending and compression together)

### amplification_uniform_load

**In plain words:** Tells you by how much a compression force makes the bending of a column grow, when the sideways load is spread along the column.

**Inputs:**
- `p`: compression force over the Euler force of the column (no unit). Finite, 0 or more, and below 1.

**Result:** The factor by which the bending grows (no unit).

**It fails when:** `p` is below 0, is 1 or more, or is not finite; or the result is too large.

**Method:** A closed formula from the beam-column equation for pinned ends.

### amplification_point_load

**In plain words:** Tells you by how much a compression force makes the bending of a column grow, when one sideways load acts at mid-span.

**Inputs:**
- `p`: compression force over the Euler force (no unit). Finite, 0 or more, and below 1.

**Result:** The factor by which the bending grows (no unit).

**It fails when:** `p` is below 0, is 1 or more, or is not finite; or the result is too large.

**Method:** A closed formula from the beam-column equation for pinned ends.

### amplification_end_moments

**In plain words:** Tells you by how much a compression force makes the bending of a column grow, when moments act at the two ends.

**Inputs:**
- `p`: compression force over the Euler force (no unit). Finite, 0 or more, and below 1.
- `beta`: ratio of the two end moments (no unit). Finite, from -1 to 1.

**Result:** The factor by which the bending grows (no unit).

**It fails when:** `p` is below 0, is 1 or more, or is not finite; `beta` is outside -1 to 1 or not finite; or the result is too large.

**Method:** A closed formula from the beam-column equation for pinned ends.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-stability/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-stability/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
