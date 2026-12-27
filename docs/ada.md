# Ada library

**Languages:** [Rust](https://github.com/ricemath/ricemath-stability/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-stability/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-stability/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-stability/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-stability/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-stability/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-stability/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-stability/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-stability/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-stability/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-stability/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-stability/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-stability/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-stability/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-stability/blob/main/docs/excel-xll.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-stability/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-stability/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-stability/blob/main/docs/pages/under-construction.md#vb)

## What the library does

`ricemath_stability` is an Ada 2022 library. It tells you the loads and stresses at which columns, beams and plates buckle. It also gives
the factors that make bending grow when a member is also pushed. The results describe mechanics. They are not design strengths: no design
code is applied. The library is written in Ada and does not call Rust or C.

## Install

The crate is not in the Alire index yet. Make a copy of the repository, then point Alire at the folder `ada/`. Use the crate name of `ada/alire.toml`:

```sh
alr with ricemath_stability --use=/path/to/ricemath-stability/ada
```

Or build the project file `ada/ricemath_stability.gpr` with `gprbuild -P ada/ricemath_stability.gpr`, or add `with "/path/to/ricemath-stability/ada/ricemath_stability.gpr";` to your own GNAT project file. Use a GNAT compiler that supports Ada 2022.

## Use

Every package is generic over a floating-point type. Make one instance for the type that you use, `Float` or `Long_Float`:

```ada
package Euler is new Ricemath_Stability.Euler (Long_Float);
```

A function returns a `Result` record, and not an exception. When `Success` is true, read `Value`. When it is false, read `Fault`: its `Kind`
is `Invalid_Input`, `Not_Finite` or `Not_Converged`. `Ricemath_Stability.Display (Fault)` gives the text of the error. Read `Value` only
when `Success` is true.

Use one consistent unit system. Angles are in radians. In this page, F is force, L is length and 1 means no unit. Stress and moduli have
units F/L². Second moments of area have units L⁴, torsion constants L⁴ and warping constants L⁶. You give section properties and
effective lengths yourself.

Functions that return two numbers use `Pair_Result`. For a plate, the fields are `K` and `M`. For the alignment functions, `Value` is an
array of two numbers.

## Numbers with an uncertainty

The [guide on numbers with an uncertainty](https://github.com/ricemath/ricemath-stability/blob/main/docs/guide/numbers-with-an-uncertainty.md) shows the plain call and the uncertain call side by side. The plain call does not change.

A function can also take one measured number for each input, in the order of the plain function. A measured number is
`(Value, Std_Dev)`, in the units of the input. `Exact (x)` is a number with `Std_Dev` 0.

```ada
package Euler is new Ricemath_Stability.Euler (Long_Float);

Plain     : constant Euler.Result := Euler.Euler_Load (200_000.0, 8.0, 4.0);
Uncertain : constant Euler.U.Output :=
  Euler.Euler_Load ((200_000.0, 20.0), (8.0, 0.0008), (4.0, 0.0004));
```

`Uncertain.Plain` has the same bits as the plain result. `Uncertain.Std_Dev` is the standard deviation of the output, and
`Uncertain.Gradient` holds the partial derivatives in the order of the inputs. A second form takes a correlation matrix
`Corr` as the last argument; without it the inputs are independent.

To read the note, call `Euler.U.Image (Uncertain.Note)`. It gives an empty text, `near_limit: <input>` when the nominal value
plus or minus two standard deviations of that input leaves its range, or `unavailable: <reason>`. A `near_limit` call gives the
full result and raises no exception. `Euler.U.Value (Output)` raises `Unavailable_Output` when the output is unavailable. A std_dev
that is negative, infinite or NaN, or a nominal value outside its range, raises `Invalid_Input`; the message names the reason.

Plain calls do not change: same signature, same result bits, no new argument.

Every function that has a `_u` or `_propagate` form in the C library has an uncertain form in Ada. The page of each of `Stepped_Column_Factor`, `Secant_Max_Stress`, `Secant_Yield_Stress`, `Secant_Max_Stress_Unequal` and `Secant_Yield_Stress_Unequal` shows a plain call and a call with an uncertainty.

## Functions

### Euler_Load

**In plain words:** Tells you the force at which a long, thin, straight column starts to bend sideways. You need it when you check that a column is not too slim for its load.

- Call: `Euler.Euler_Load (E, I, L_Eff)` in `Ricemath_Stability.Euler`. Result type: `Euler.Result`.
- Units: `E` is a stress (F/L²), `I` is a second moment (L⁴), `L_Eff` is a length. The result is a force.
- Limits: `E`, `I` and `L_Eff` must be finite and greater than 0.
- Errors: `Invalid_Input` names the first bad argument. `Not_Finite` means the result is too large for the type.
- Example: `R : constant Euler.Result := Euler.Euler_Load (200.0e9, 8.0e-6, 4.0);`

### Euler_Stress

**In plain words:** Tells you the stress at which a column of a given slenderness starts to bend sideways. Use it when you know the slenderness and not the section.

- Call: `Euler.Euler_Stress (E, Slenderness)`. Result type: `Euler.Result`.
- Units: `E` is a stress. `Slenderness` has no unit. The result is a stress.
- Limits: both arguments must be finite and greater than 0.
- Errors: `Invalid_Input` names the bad argument. `Not_Finite` means the result is too large.
- Example: `R : constant Euler.Result := Euler.Euler_Stress (200.0e9, 100.0);`

### Euler_Slenderness

**In plain words:** Tells you how slim a column may be before a given stress makes it bend sideways. It is the reverse of `euler_stress`.

- Call: `Euler.Euler_Slenderness (E, Stress)`. Result type: `Euler.Result`.
- Units: `E` and `Stress` are stresses. The result has no unit.
- Limits: both arguments must be finite and greater than 0.
- Errors: `Invalid_Input` names the bad argument. `Not_Finite` means the result is too large.
- Example: `R : constant Euler.Result := Euler.Euler_Slenderness (200.0e9, 250.0e6);`

### Euler_Load_Foundation

**In plain words:** Tells you the buckling force of a column that rests on an elastic foundation, such as soil or a spring bed. The foundation raises the force. The function also gives the number of half waves of the buckled shape.

- Call: `Euler.Euler_Load_Foundation (E, I, L, K_F)`. Result type: `Euler.Result`.
- Units: `E` is a stress, `I` is L⁴, `L` is a length, `K_F` is the foundation stiffness in F/L². The result `Value` is a force. `Waves` is the half-wave count.
- Limits: `E`, `I` and `L` must be finite and greater than 0. `K_F` must be finite and 0 or more. With `K_F` of 0 the answer is the Euler load.
- Errors: `Invalid_Input` names the bad argument. `Not_Finite` means the result is too large.
- Example: `R : constant Euler.Result := Euler.Euler_Load_Foundation (200.0e9, 8.0e-6, 4.0, 1.0e6);`

### Stepped_Column_Factor

**In plain words:** Tells you the factor by which the two axial forces on a column of two segments must grow before it buckles. The column is fixed at the base and has a different section in each segment.

- Call: `Euler.Stepped_Column_Factor (E, I1, L1, N1, I2, L2, N2)`. Segment 1 starts at the fixed base. Result type: `Euler.Result`.
- Units: `E` is a stress, `I1` and `I2` are L⁴, `L1` and `L2` are lengths, `N1` and `N2` are forces. The result has no unit. It multiplies the forces that you give.
- Limits: all arguments must be finite and greater than 0.
- Errors: `Invalid_Input` names the bad argument. `Not_Finite` means overflow. `Not_Converged` means the root search failed; it carries the step count.
- Example: `R : constant Euler.Result := Euler.Stepped_Column_Factor (200.0e9, 8.0e-6, 2.0, 1.0e3, 4.0e-6, 2.0, 1.0e3);`
- Example with an uncertainty: `O : constant Euler.U.Output := Euler.Stepped_Column_Factor ((200.0e9, 2.0e9), (8.0e-6, 0.0), (2.0, 0.0), (1.0e3, 0.0), (4.0e-6, 0.0), (2.0, 0.0), (1.0e3, 0.0));` The std_dev is `O.Std_Dev`; a version with a `Corr : Euler.U.Matrix` argument takes correlated inputs.

### Secant_Max_Stress

**In plain words:** Tells you the largest stress in a column when the load does not push exactly on the centre line. Use it to see how much a small offset adds to the stress.

- Call: `Secant.Secant_Max_Stress (Sigma, E, Slenderness, Ecc)` in `Ricemath_Stability.Secant`. Result type: `Secant.Result`.
- Units: `Sigma` and `E` are stresses. `Slenderness` and `Ecc` (the eccentricity ratio) have no unit. The result is a stress.
- Limits: `Sigma` is 0 or more and below the Euler stress. `E` and `Slenderness` are greater than 0. `Ecc` is 0 or more.
- Errors: `Invalid_Input` names the bad argument, or `sigma` when it reaches the Euler stress. `Not_Finite` means overflow.
- Example: `R : constant Secant.Result := Secant.Secant_Max_Stress (100.0e6, 200.0e9, 80.0, 0.2);`
- Example with an uncertainty: `O : constant Secant.U.Output := Secant.Secant_Max_Stress ((100.0e6, 1.0e6), (200.0e9, 0.0), (80.0, 0.0), (0.2, 0.01));`

### Secant_Yield_Stress

**In plain words:** Tells you the average stress at which an offset column first starts to yield (the material starts to deform for good). It is the reverse of `secant_max_stress`.

- Call: `Secant.Secant_Yield_Stress (Yield_Stress, E, Slenderness, Ecc)`. Result type: `Secant.Result`.
- Units: `Yield_Stress` and `E` are stresses. `Slenderness` and `Ecc` have no unit. The result is a stress.
- Limits: all arguments must be finite and greater than 0.
- Errors: `Invalid_Input` names the bad argument. `Not_Converged` means the search failed. `Not_Finite` means the result is not finite.
- Example: `R : constant Secant.Result := Secant.Secant_Yield_Stress (250.0e6, 200.0e9, 80.0, 0.2);`
- Example with an uncertainty: `O : constant Secant.U.Output := Secant.Secant_Yield_Stress ((250.0e6, 2.0e6), (200.0e9, 0.0), (80.0, 0.0), (0.2, 0.01));`

### Secant_Max_Stress_Unequal

**In plain words:** Tells you the largest stress in a column when the load is offset by different amounts at the two ends. A negative offset at one end gives double curvature.

- Call: `Secant.Secant_Max_Stress_Unequal (Sigma, E, Slenderness, Ecc_A, Ecc_B)`. Result type: `Secant.Result`.
- Units: as for `Secant_Max_Stress`. `Ecc_A` and `Ecc_B` have no unit.
- Limits: `|Ecc_A|` must not be more than `Ecc_B`. The other limits are the same as for `Secant_Max_Stress`.
- Errors: `Invalid_Input` names the bad argument. `Not_Finite` means overflow.
- Example: `R : constant Secant.Result := Secant.Secant_Max_Stress_Unequal (100.0e6, 200.0e9, 80.0, -0.1, 0.2);`
- Example with an uncertainty: `O : constant Secant.U.Output := Secant.Secant_Max_Stress_Unequal ((100.0e6, 1.0e6), (200.0e9, 0.0), (80.0, 0.0), (-0.1, 0.01), (0.2, 0.01));`

### Secant_Yield_Stress_Unequal

**In plain words:** Tells you the average stress at which a column with different offsets at its two ends first starts to yield. It is the reverse of `secant_max_stress_unequal`.

- Call: `Secant.Secant_Yield_Stress_Unequal (Yield_Stress, E, Slenderness, Ecc_A, Ecc_B)`. Result type: `Secant.Result`.
- Units: as for `Secant_Yield_Stress`. The result is between 0 and the smaller of the yield stress and the Euler stress.
- Limits: `|Ecc_A|` must not be more than `Ecc_B`. The other limits are the same as for `Secant_Yield_Stress`.
- Errors: `Invalid_Input` names the bad argument. `Not_Converged` means the search failed. `Not_Finite` means the result is not finite.
- Example: `R : constant Secant.Result := Secant.Secant_Yield_Stress_Unequal (250.0e6, 200.0e9, 80.0, -0.1, 0.2);`
- Example with an uncertainty: `O : constant Secant.U.Output := Secant.Secant_Yield_Stress_Unequal ((250.0e6, 2.0e6), (200.0e9, 0.0), (80.0, 0.0), (-0.1, 0.01), (0.2, 0.01));`

### Johnson_Transition

**In plain words:** Tells you the slenderness where two column rules meet. Below it the column fails by yielding. Above it the column bends sideways.

- Call: `Johnson.Johnson_Transition (Yield_Stress, E)` in `Ricemath_Stability.Johnson`. Result type: `Johnson.Result`.
- Units: both arguments are stresses. The result has no unit.
- Limits: both arguments must be finite and greater than 0.
- Errors: `Invalid_Input` names the bad argument. `Not_Finite` means the result is too large.
- Example: `R : constant Johnson.Result := Johnson.Johnson_Transition (250.0e6, 200.0e9);`

### Johnson_Stress

**In plain words:** Tells you the failure stress of a column of a given slenderness, for short and long columns with one rule. Use it when a column may yield before it bends.

- Call: `Johnson.Johnson_Stress (Yield_Stress, E, Slenderness)`. Result type: `Johnson.Result`.
- Units: `Yield_Stress` and `E` are stresses. `Slenderness` has no unit. The result is a stress. A slenderness of 0 gives the yield stress.
- Limits: `Yield_Stress` and `E` must be greater than 0. `Slenderness` must be 0 or more. All must be finite.
- Errors: `Invalid_Input` names the bad argument. `Not_Finite` means the result is too large.
- Example: `R : constant Johnson.Result := Johnson.Johnson_Stress (250.0e6, 200.0e9, 60.0);`

### Rankine_Stress

**In plain words:** Tells you the failure stress of a column by a second rule. This rule blends yielding and sideways bending in one smooth curve.

- Call: `Johnson.Rankine_Stress (Yield_Stress, E, Slenderness)`. Result type: `Johnson.Result`.
- Units: as for `Johnson_Stress`. A slenderness of 0 gives the yield stress.
- Limits: as for `Johnson_Stress`.
- Errors: `Invalid_Input` names the bad argument. `Not_Finite` means the result is too large.
- Example: `R : constant Johnson.Result := Johnson.Rankine_Stress (250.0e6, 200.0e9, 60.0);`

### Tangent_Modulus

**In plain words:** Tells you the stiffness of a material at a given stress, when the stress-strain curve follows the Ramberg-Osgood law. Past the proportional limit the stiffness drops, and so does the buckling stress.

- Call: `Johnson.Tangent_Modulus (E, Sigma_02, N, Sigma)`. Result type: `Johnson.Result`.
- Units: `E`, `Sigma_02` (the stress at 0.2 percent permanent strain) and `Sigma` are stresses. `N` has no unit. The result is a stress. At `Sigma` of 0 the result is `E`.
- Limits: `E` and `Sigma_02` greater than 0, `N` greater than 1, `Sigma` 0 or more. All must be finite.
- Errors: `Invalid_Input` names the bad argument. `Not_Finite` means overflow.
- Example: `R : constant Johnson.Result := Johnson.Tangent_Modulus (70.0e9, 250.0e6, 10.0, 200.0e6);`

### Tangent_Modulus_Stress

**In plain words:** Tells you the buckling stress of a column made of a material that softens as the stress grows. It solves the tangent modulus equation for the stress.

- Call: `Johnson.Tangent_Modulus_Stress (E, Sigma_02, N, Slenderness)`. Result type: `Johnson.Result`.
- Units: `E` and `Sigma_02` are stresses. `N` and `Slenderness` have no unit. The result is a stress.
- Limits: `E`, `Sigma_02` and `Slenderness` greater than 0, `N` greater than 1. All must be finite.
- Errors: `Invalid_Input` names the bad argument. `Not_Finite` means overflow. `Not_Converged` means the bisection failed.
- Example: `R : constant Johnson.Result := Johnson.Tangent_Modulus_Stress (70.0e9, 250.0e6, 10.0, 60.0);`

### K_Braced

**In plain words:** Tells you how long a column behaves, as a share of its real length, when the frame cannot sway. Use the answer with `euler_load`.

- Call: `Alignment.K_Braced (Ga, Gb)` in `Ricemath_Stability.Alignment`. Result type: `Alignment.Result`.
- Units: `Ga` and `Gb` are the stiffness ratios at the two ends. They have no unit. The result `K` has no unit.
- Limits: `Ga` and `Gb` must be finite and greater than 0.
- Errors: `Invalid_Input` names the bad argument. `Not_Converged` means the search failed. `Not_Finite` means the result is not finite.
- Example: `R : constant Alignment.Result := Alignment.K_Braced (1.0, 2.0);`

### K_Sway

**In plain words:** Tells you how long a column behaves, as a share of its real length, when the frame can sway. The answer is more than 1.

- Call: `Alignment.K_Sway (Ga, Gb)`. Result type: `Alignment.Result`.
- Units: no unit for the arguments or the result. `K` is above 1.
- Limits: `Ga` and `Gb` must be finite and greater than 0.
- Errors: as for `K_Braced`.
- Example: `R : constant Alignment.Result := Alignment.K_Sway (1.0, 2.0);`

### G_For_K_Braced

**In plain words:** Tells you the stiffness ratio at one end that gives a chosen effective length factor, when the frame cannot sway and the ratio at the other end is known. It is the reverse of `k_braced`.

- Call: `Alignment.G_For_K_Braced (K, Gb)`. Result type: `Alignment.Result`.
- Units: no unit for the arguments or the result.
- Limits: `K` must be finite and between 1/2 and 1. `Gb` must be finite and greater than 0.
- Errors: `Invalid_Input` names the bad argument. It names `K` when no end ratio gives that factor. `Not_Finite` means the result is not finite.
- Example: `R : constant Alignment.Result := Alignment.G_For_K_Braced (0.8, 2.0);`

### G_For_K_Sway

**In plain words:** Tells you the stiffness ratio at one end that gives a chosen effective length factor, when the frame can sway and the ratio at the other end is known. It is the reverse of `k_sway`.

- Call: `Alignment.G_For_K_Sway (K, Gb)`. Result type: `Alignment.Result`.
- Units: no unit for the arguments or the result.
- Limits: `K` must be finite and greater than 1. `Gb` must be finite and greater than 0.
- Errors: `Invalid_Input` names the bad argument. It names `K` when no end ratio gives that factor. `Not_Finite` means the result is not finite.
- Example: `R : constant Alignment.Result := Alignment.G_For_K_Sway (1.5, 2.0);`

### Stability_Functions

**In plain words:** Gives the two stability functions of a column that carries a compression force. Slope-deflection formulas use them when the force changes the stiffness of the member.

- Call: `Alignment.Stability_Functions (P)`. Result type: `Alignment.Pair_Result`; `Value (1)` is s and `Value (2)` is s times c.
- Units: `P` is the force divided by the Euler load. It has no unit. The results have no unit. At `P` of 0 the pair is 4 and 2.
- Limits: `P` must be finite, 0 or more, and below 4.
- Errors: `Invalid_Input` names `p`. `Not_Finite` means a component is not finite.
- Example: `R : constant Alignment.Pair_Result := Alignment.Stability_Functions (0.5);`

### Torsional_Load

**In plain words:** Tells you the force at which a thin open section, such as an angle or a channel, starts to twist along its length.

- Call: `Torsional.Torsional_Load (E, G, J, Cw, L_Z, R0)` in `Ricemath_Stability.Torsional`. Result type: `Torsional.Result`.
- Units: `E` and `G` are stresses, `J` is L⁴, `Cw` is L⁶, `L_Z` is a length, `R0` is a length (the polar radius of gyration). The result is a force.
- Limits: `Cw` is 0 or more. All other arguments are greater than 0. All must be finite.
- Errors: `Invalid_Input` names the bad argument. `Not_Finite` means the result is too large.
- Example: `R : constant Torsional.Result := Torsional.Torsional_Load (200.0e9, 77.0e9, 1.0e-8, 1.0e-10, 3.0, 0.1);`

### Flexural_Torsional_Symmetric

**In plain words:** Tells you the buckling force of a column that bends and twists together, when the section has one line of symmetry.

- Call: `Torsional.Flexural_Torsional_Symmetric (Py, Pz, H)`. Result type: `Torsional.Result`.
- Units: `Py` and `Pz` are forces. `H` has no unit. The result is a force.
- Limits: all arguments must be finite and greater than 0, and `H` is not more than 1.
- Errors: `Invalid_Input` names the bad argument. `Not_Finite` means the result is too large.
- Example: `R : constant Torsional.Result := Torsional.Flexural_Torsional_Symmetric (1.0e6, 2.0e6, 0.8);`

### Flexural_Torsional_Load

**In plain words:** Tells you the buckling force of a column that bends and twists together, when the section has no line of symmetry.

- Call: `Torsional.Flexural_Torsional_Load (Px, Py, Pz, X0, Y0, R0)`. Result type: `Torsional.Result`.
- Units: `Px`, `Py` and `Pz` are forces. `X0`, `Y0` and `R0` are lengths. The result is a force.
- Limits: the forces and `R0` are greater than 0. The offsets `X0` and `Y0` are finite, and `R0` squared is more than `X0` squared plus `Y0` squared.
- Errors: `Invalid_Input` names the bad argument. `Not_Converged` means the root search failed. `Not_Finite` means the result is too large.
- Example: `R : constant Torsional.Result := Torsional.Flexural_Torsional_Load (1.0e6, 2.0e6, 3.0e6, 0.02, 0.01, 0.1);`

### Ltb_Moment

**In plain words:** Tells you the bending moment at which a deep, narrow beam twists and falls sideways. You need it when a beam has no side support along its span.

- Call: `Ltb.Ltb_Moment (E, G, Iy, J, Cw, L, K, Kw)` in `Ricemath_Stability.Ltb`. Result type: `Ltb.Result`.
- Units: `E` and `G` are stresses, `Iy` and `J` are L⁴, `Cw` is L⁶, `L` is a length. `K` and `Kw` have no unit. The result is force times length.
- Limits: `Cw` is 0 or more. All other arguments are greater than 0. All must be finite.
- Errors: `Invalid_Input` names the bad argument. `Not_Finite` means the result is too large.
- Example: `R : constant Ltb.Result := Ltb.Ltb_Moment (200.0e9, 77.0e9, 1.0e-6, 1.0e-8, 1.0e-9, 5.0, 1.0, 1.0);`

### Ltb_Length

**In plain words:** Tells you how long a beam may span between side supports before a given moment makes it fall sideways. It is the reverse of `ltb_moment` with both factors at 1.

- Call: `Ltb.Ltb_Length (E, G, Iy, J, Cw, M)`. Result type: `Ltb.Result`.
- Units: as for `Ltb_Moment`. `M` is force times length. The result is a length.
- Limits: `Cw` is 0 or more. All other arguments are greater than 0. All must be finite.
- Errors: `Invalid_Input` names the bad argument. `Not_Finite` means the result is too large.
- Example: `R : constant Ltb.Result := Ltb.Ltb_Length (200.0e9, 77.0e9, 1.0e-6, 1.0e-8, 1.0e-9, 5.0e3);`

### Ltb_Moment_Monosymmetric

**In plain words:** Tells you the bending moment at which a beam with one line of symmetry twists and falls sideways. The monosymmetry constant shifts the answer up or down, depending on which flange is in compression.

- Call: `Ltb.Ltb_Moment_Monosymmetric (E, G, Iy, J, Cw, Beta_X, L)`. Result type: `Ltb.Result`.
- Units: `E` and `G` are stresses, `Iy` and `J` are L⁴, `Cw` is L⁶, `Beta_X` and `L` are lengths. The result is force times length.
- Limits: `Cw` is 0 or more. `Beta_X` is finite and may be negative. All other arguments are greater than 0.
- Errors: `Invalid_Input` names the bad argument. `Not_Finite` means the result is too large.
- Example: `R : constant Ltb.Result := Ltb.Ltb_Moment_Monosymmetric (200.0e9, 77.0e9, 1.0e-6, 1.0e-8, 1.0e-9, 0.05, 5.0);`

### Plate_K_Compression

**In plain words:** Tells you the buckling coefficient of a flat rectangular plate that is pushed along its length. Use it before `plate_critical_stress`.

- Call: `Plate.Plate_K_Compression (Alpha)` in `Ricemath_Stability.Plate`. Result type: `Plate.Pair_Result`.
- Units: `Alpha` is the length divided by the width. It has no unit. `K` has no unit. `M` is the number of half waves, as a float.
- Limits: `Alpha` must be finite and greater than 0.
- Errors: `Invalid_Input` names `alpha`. `Not_Finite` means `K` is too large.
- Example: `R : constant Plate.Pair_Result := Plate.Plate_K_Compression (1.0);`

### Plate_K_Biaxial

**In plain words:** Tells you the buckling coefficient of a flat plate that is pushed along its length and also pushed or pulled across its width.

- Call: `Plate.Plate_K_Biaxial (Alpha, Phi)`. Result type: `Plate.Pair_Result`.
- Units: `Alpha` and `Phi` (the ratio of the two loads) have no unit. `K` has no unit. `M` is the number of half waves.
- Limits: `Alpha` greater than 0. `Phi` must be 2 or less. Both must be finite.
- Errors: `Invalid_Input` names the bad argument. `Not_Finite` means `K` is too large.
- Example: `R : constant Plate.Pair_Result := Plate.Plate_K_Biaxial (1.0, 0.5);`

### Plate_Critical_Stress

**In plain words:** Tells you the stress at which a flat plate starts to buckle, when you know its coefficient, material, thickness and width.

- Call: `Plate.Plate_Critical_Stress (K, E, Nu, T, B)`. Result type: `Plate.Result`.
- Units: `K` and `Nu` (Poisson's ratio) have no unit. `E` is a stress. `T` (thickness) and `B` (width) are lengths. The result is a stress.
- Limits: `K`, `E`, `T` and `B` are greater than 0. `Nu` is above -1 and not more than 1/2. All must be finite.
- Errors: `Invalid_Input` names the bad argument. `Not_Finite` means the result is too large.
- Example: `R : constant Plate.Result := Plate.Plate_Critical_Stress (4.0, 200.0e9, 0.3, 0.01, 0.5);`

### Plate_K_Compression_Clamped

**In plain words:** Tells you the buckling coefficient of a flat plate that is pushed along its length when the loaded edges are clamped and not just supported. It also gives the number of half waves.

- Call: `Plate.Plate_K_Compression_Clamped (Alpha)`. Result type: `Plate.Pair_Result`.
- Units: `Alpha` has no unit. `K` has no unit. `M` is the number of half waves.
- Limits: `Alpha` must be finite and greater than 0.
- Errors: `Invalid_Input` names `alpha`. `Not_Converged` means the search failed or the plate is too long. `Not_Finite` means overflow.
- Example: `R : constant Plate.Pair_Result := Plate.Plate_K_Compression_Clamped (1.5);`

### Plate_K_Compression_Free_Edge

**In plain words:** Tells you the buckling coefficient of a flat plate that is pushed along its length when one long edge is free. Flanges of angles and channels act like this.

- Call: `Plate.Plate_K_Compression_Free_Edge (Alpha, Nu)`. Result type: `Plate.Result`.
- Units: `Alpha` and `Nu` have no unit. The result has no unit.
- Limits: `Alpha` greater than 0. `Nu` from 0 to 1/2. Both must be finite.
- Errors: `Invalid_Input` names the bad argument, or `alpha` when no root is in the search interval. `Not_Converged` means the bisection failed. `Not_Finite` means overflow.
- Example: `R : constant Plate.Result := Plate.Plate_K_Compression_Free_Edge (2.0, 0.3);`

### Amplification_Uniform_Load

**In plain words:** Tells you by how much a compression force makes the bending of a column grow, when the sideways load is spread along the column.

- Call: `Beam.Amplification_Uniform_Load (P)` in `Ricemath_Stability.Beamcolumn`. Result type: `Beam.Result`.
- Units: `P` is the compression force divided by the Euler load. It has no unit. The result has no unit.
- Limits: `P` must be finite, 0 or more, and below 1.
- Errors: `Invalid_Input` names `p`. `Not_Finite` means the result is too large.
- Example: `R : constant Beam.Result := Beam.Amplification_Uniform_Load (0.5);`

### Amplification_Point_Load

**In plain words:** Tells you by how much a compression force makes the bending of a column grow, when one sideways load acts at mid-span.

- Call: `Beam.Amplification_Point_Load (P)`. Result type: `Beam.Result`.
- Units: as for `Amplification_Uniform_Load`.
- Limits: `P` must be finite, 0 or more, and below 1.
- Errors: as for `Amplification_Uniform_Load`.
- Example: `R : constant Beam.Result := Beam.Amplification_Point_Load (0.5);`

### Amplification_End_Moments

**In plain words:** Tells you by how much a compression force makes the bending of a column grow, when moments act at the two ends.

- Call: `Beam.Amplification_End_Moments (P, Beta)`. Result type: `Beam.Result`.
- Units: `P` and `Beta` (the ratio of the end moments) have no unit. The result has no unit.
- Limits: `P` is finite, 0 or more, and below 1. `Beta` is finite and from -1 to 1.
- Errors: `Invalid_Input` names `p` first, then `beta`. `Not_Finite` means the result is too large.
- Example: `R : constant Beam.Result := Beam.Amplification_End_Moments (0.5, -1.0);`

### Amplification_Fixed_Uniform_End

**In plain words:** Tells you by how much a compression force makes the bending at the ends of a fixed-end column grow, when the sideways load is spread along the column.

- Call: `Beam.Amplification_Fixed_Uniform_End (P)`. Result type: `Beam.Result`.
- Units: `P` is the force divided by the Euler load. It has no unit. The result has no unit.
- Limits: `P` must be finite, 0 or more, and below 4.
- Errors: `Invalid_Input` names `p`. `Not_Finite` means the result is too large.
- Example: `R : constant Beam.Result := Beam.Amplification_Fixed_Uniform_End (0.5);`

### Amplification_Fixed_Uniform_Mid

**In plain words:** Tells you by how much a compression force makes the bending at mid-span of a fixed-end column grow, when the sideways load is spread along the column.

- Call: `Beam.Amplification_Fixed_Uniform_Mid (P)`. Result type: `Beam.Result`.
- Units, limits and errors: as for `Amplification_Fixed_Uniform_End`.
- Example: `R : constant Beam.Result := Beam.Amplification_Fixed_Uniform_Mid (0.5);`

### Amplification_Fixed_Point_Load

**In plain words:** Tells you by how much a compression force makes the bending of a fixed-end column grow, when one sideways load acts at mid-span.

- Call: `Beam.Amplification_Fixed_Point_Load (P)`. Result type: `Beam.Result`.
- Units, limits and errors: as for `Amplification_Fixed_Uniform_End`.
- Example: `R : constant Beam.Result := Beam.Amplification_Fixed_Point_Load (0.5);`

### Deflection_Amplification_Uniform_Load

**In plain words:** Tells you by how much a compression force makes the sideways deflection of a column grow, when the sideways load is spread along the column.

- Call: `Beam.Deflection_Amplification_Uniform_Load (P)`. Result type: `Beam.Result`.
- Units: `P` is the force divided by the Euler load. It has no unit. The result has no unit.
- Limits: `P` must be finite, 0 or more, and below 1.
- Errors: `Invalid_Input` names `p`. `Not_Finite` means the result is too large.
- Example: `R : constant Beam.Result := Beam.Deflection_Amplification_Uniform_Load (0.5);`

### Deflection_Amplification_Point_Load

**In plain words:** Tells you by how much a compression force makes the sideways deflection of a column grow, when one sideways load acts at mid-span.

- Call: `Beam.Deflection_Amplification_Point_Load (P)`. Result type: `Beam.Result`.
- Units, limits and errors: as for `Deflection_Amplification_Uniform_Load`.
- Example: `R : constant Beam.Result := Beam.Deflection_Amplification_Point_Load (0.5);`

### Deflection_Amplification_Fixed_Uniform_Load

**In plain words:** Tells you by how much a compression force makes the sideways deflection of a fixed-end column grow, when the sideways load is spread along the column.

- Call: `Beam.Deflection_Amplification_Fixed_Uniform_Load (P)`. Result type: `Beam.Result`.
- Units: `P` is the force divided by the Euler load. It has no unit. The result has no unit.
- Limits: `P` must be finite, 0 or more, and below 4.
- Errors: `Invalid_Input` names `p`. `Not_Finite` means the result is too large.
- Example: `R : constant Beam.Result := Beam.Deflection_Amplification_Fixed_Uniform_Load (0.5);`

### Deflection_Amplification_Fixed_Point_Load

**In plain words:** Tells you by how much a compression force makes the sideways deflection of a fixed-end column grow, when one sideways load acts at mid-span.

- Call: `Beam.Deflection_Amplification_Fixed_Point_Load (P)`. Result type: `Beam.Result`.
- Units, limits and errors: as for `Deflection_Amplification_Fixed_Uniform_Load`.
- Example: `R : constant Beam.Result := Beam.Deflection_Amplification_Fixed_Point_Load (0.5);`

Not in this language: euler_load_batch, euler_stress_batch, euler_slenderness_batch, batch_kernel, batch_force_scalar

## Errors

A function returns an error value, and not an exception. `Invalid_Input` carries the name of the first bad argument and the reason. `Not_Finite`
means that the result is not finite in the type. `Not_Converged` carries the number of steps of a root search that failed. The texts are the
same as those of the Rust crate:

| Error | Text |
|---|---|
| Invalid input | `invalid input {name}: {reason}` |
| Result not finite | `the result is not finite in the type` |
| Failed search | `no convergence after {steps} steps` |

## Example

The program below uses `Euler_Load`, `Euler_Stress` and `Plate_K_Compression`. It then shows one error case. The tests compare its source
and its output with this page. The files are `ada/examples/doc_example.adb` and `ada/examples/show_example.adb`.

```ada
with Ada.Long_Float_Text_IO;
with Ada.Strings;
with Ada.Strings.Fixed;
with Ricemath_Stability;
with Ricemath_Stability.Euler;
with Ricemath_Stability.Plate;

package body Doc_Example is

   package Euler is new Ricemath_Stability.Euler (Long_Float);
   package Plate is new Ricemath_Stability.Plate (Long_Float);

   LF : constant Character := ASCII.LF;

   --  A number with four digits after the point.
   function Image (X : Long_Float) return String is
      Buffer : String (1 .. 40);
   begin
      Ada.Long_Float_Text_IO.Put (Buffer, X, Aft => 4, Exp => 0);
      return Ada.Strings.Fixed.Trim (Buffer, Ada.Strings.Both);
   end Image;

   function Output return String is
      --  Use N and m: E is in N/m**2, I in m**4, L_Eff in m.
      Load : constant Euler.Result := Euler.Euler_Load (200.0e9, 8.0e-6, 4.0);
      Pres : constant Euler.Result := Euler.Euler_Stress (200.0e9, 100.0);
      Wave : constant Plate.Pair_Result := Plate.Plate_K_Compression (1.0);
      Bad  : constant Euler.Result := Euler.Euler_Load (0.0, 1.0, 1.0);
   begin
      if not Load.Success or else not Pres.Success or else not Wave.Success
      then
         return "error" & LF;
      end if;
      return
        "euler_load: " & Image (Load.Value) & " N" & LF
        & "euler_stress: " & Image (Pres.Value) & " Pa" & LF
        & "plate_k_compression: k " & Image (Wave.K)
        & " at m " & Image (Wave.M) & LF
        & "error: " & Ricemath_Stability.Display (Bad.Fault) & LF;
   end Output;

end Doc_Example;
```

Output:

<!-- expected output of ada/examples/doc_example.adb -->
```text
euler_load: 986960.4401 N
euler_stress: 197392088.0218 Pa
plate_k_compression: k 4.0000 at m 1.0000
error: invalid input e: must be finite and greater than 0
```

## Release notes

- 0.1.1: the first Ada release. It has all 40 public functions of the Rust crate, for `Float` and `Long_Float`.

## Licence

MIT or Apache-2.0, at your option. The licence files are in the root of the repository.

## Technical notes

### Tests

The test `ada_uncertain_coverage` in the gate keeps this so.

Run the project gate from the repository root with `tools/gate.sh`. Its Ada steps build the library with warnings as errors, check the
format and the rules, prove the code with GNATprove, and run the AUnit tests for `Float` and `Long_Float`. Two tests check this page:
one checks that each public function has a section here, and one checks the example code and its output.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-stability/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-stability/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
