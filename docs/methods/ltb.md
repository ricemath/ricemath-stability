# Methods of src/ltb.rs

Written by hand from the code. A function with a Definition or Derivation line is complete; the others stay in the gap list until a source is read. The plain function names the method of its `_u`, `_propagate` and `_batch` forms.

## ltb_moment

**What it calculates.** The elastic critical moment of a doubly symmetric beam under uniform moment.

**Equation.** M = (pi/(k L)) sqrt(E Iy) sqrt(G J + (pi/(kw L))^2 E Cw).

**Steps of the code.** Checks inputs; q = pi/(k l), qw = pi/(kw l); q sqrt(e iy) sqrt(g j + qw^2 e cw).

**Range and errors.** `InvalidInput` `cw` not >= 0; the others not > 0. `NotFinite` when the result does not fit the type.

**Source.** Timoshenko and Gere; the book was not read.

## ltb_length

**What it calculates.** The unbraced length at which the uniform-moment critical moment equals a given moment.

**Equation.** With d = hypot(G J, 2 m sqrt(Cw/Iy)): L = (pi/m) sqrt(E Iy) sqrt((G J + d)/2).

**Steps of the code.** Checks inputs; closed form, no iteration.

**Range and errors.** `InvalidInput` for the first bad input. `NotFinite` when the result does not fit the type.

**Source.** Timoshenko and Gere; the book was not read. The formula is the inverse of `ltb_moment` with k = kw = 1; it is not derived here.

## ltb_moment_monosymmetric

**What it calculates.** The elastic critical moment of a monosymmetric beam under uniform moment.

**Equation.** M = Py (a + sqrt(a^2 + c)), a = beta_x/2, c = Cw/Iy + G J / Py, Py = (pi/L)^2 E Iy.

**Steps of the code.** Checks inputs. If a < 0 the factor is c / (sqrt(a^2+c) - a) (no cancellation).

**Range and errors.** `InvalidInput` `beta_x` not finite; `cw` not >= 0; others not > 0. `NotFinite` when the result does not fit the type.

**Source.** Named by the spec; no text was read.
