# Methods of src/torsional.rs

Written by hand from the code. A function with a Definition or Derivation line is complete; the others stay in the gap list until a source is read. The plain function names the method of its `_u`, `_propagate` and `_batch` forms.

## torsional_load

**What it calculates.** The torsional buckling load of a column.

**Equation.** P = (G J + (pi/l_z)^2 E Cw) / r0^2.

**Steps of the code.** Checks inputs; the formula in `T`.

**Range and errors.** `InvalidInput` `cw` not >= 0; others not > 0. `NotFinite` when the result does not fit the type.

**Source.** Timoshenko and Gere; not read.

## flexural_torsional_symmetric

**What it calculates.** The flexural-torsional load of a singly symmetric section from Py, Pz and h = 1 - (y0/r0)^2.

**Equation.** P = 2 Py Pz / (Py + Pz + hypot(Py - Pz, 2 sqrt(1-h) sqrt(Py Pz))).

**Steps of the code.** Checks inputs; the form above.

**Range and errors.** `InvalidInput` `h` > 1 or any input not > 0. `NotFinite` when the result does not fit the type.

**Source.** Timoshenko and Gere; not read.

## flexural_torsional_load

**What it calculates.** The lowest flexural-torsional load from Px, Py, Pz and shear-centre offsets x0, y0.

**Equation.** (P - Px)(P - Py)(P - Pz) - P^2 ((x0/r0)^2 (P - Py) + (y0/r0)^2 (P - Px)) = 0.

**Steps of the code.** Scales by m = min(Px, Py, Pz). Bisection of the scaled cubic on [0, 1]; result root times m. Root search: bisection (`solve::bisect`): halve the bracket until no float lies between the ends (at most 2200 halvings); `NotConverged` when the ends show no sign change or `f` gives NaN.

**Range and errors.** `InvalidInput` loads, `r0` not > 0; `x0`, `y0` not finite; `r0^2` <= x0^2 + y0^2. `NotFinite` when the result does not fit the type. `NotConverged`.

**Source.** Timoshenko and Gere; not read.
