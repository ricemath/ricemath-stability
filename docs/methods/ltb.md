# Methods of src/ltb.rs

Written by hand from the code. A function with a Definition or Derivation line is complete; the others stay in the gap list until a source is read. The plain function names the method of its `_u`, `_propagate` and `_batch` forms.

## ltb_moment

**What it calculates.** The elastic critical moment of a doubly symmetric beam under uniform moment.

**Equation.** M = (pi/(k L)) sqrt(E Iy) sqrt(G J + (pi/(kw L))^2 E Cw).

**Steps of the code.** Checks inputs; q = pi/(k l), qw = pi/(kw l); q sqrt(e iy) sqrt(g j + qw^2 e cw).

**Range and errors.** `InvalidInput` `cw` not >= 0; the others not > 0. `NotFinite` when the result does not fit the type.

**Derivation.** Model: a straight beam, span L, forks at both ends (no lateral deflection, no twist, free warping), a doubly symmetric section, a constant moment M about the strong axis. For a small lateral deflection u and twist t, the moment M seen along the twisted axis gives a lateral component M t in the weak-axis bending and a torque M u' about the beam axis. The two equations are E Iy u'' + M t = 0 and E Cw t''' - G J t' + M u' = 0.
Differentiate the second equation once: E Cw t'''' - G J t'' + M u'' = 0. Put u'' = -M t/(E Iy) from the first: E Cw t'''' - G J t'' - M^2 t/(E Iy) = 0. Take t = T sin(pi x/L), which satisfies t = t'' = 0 at both ends: t'' = -(pi/L)^2 t and t'''' = (pi/L)^4 t. Then E Cw (pi/L)^4 + G J (pi/L)^2 - M^2/(E Iy) = 0, so M^2 = (pi/L)^2 E Iy (G J + (pi/L)^2 E Cw), and M = (pi/L) sqrt(E Iy) sqrt(G J + (pi/L)^2 E Cw).
The factors k and kw replace L in the bending term and in the warping term (this is the definition of an effective length for each of the two end conditions): pi/L becomes pi/(k L) and pi/(kw L). This is the expression of the code.

**Source.** Derived from the stated model above. Unread works in the register are see-also only.

## ltb_length

**What it calculates.** The unbraced length at which the uniform-moment critical moment equals a given moment.

**Equation.** With d = hypot(G J, 2 m sqrt(Cw/Iy)): L = (pi/m) sqrt(E Iy) sqrt((G J + d)/2).

**Steps of the code.** Checks inputs; closed form, no iteration.

**Range and errors.** `InvalidInput` for the first bad input. `NotFinite` when the result does not fit the type.

**Derivation.** Start with M^2 = (pi/L)^2 E Iy (G J + (pi/L)^2 E Cw) of `ltb_moment` with k = kw = 1, and M = m. Put y = (pi/L)^2 E Iy. Then (pi/L)^4 E^2 Iy Cw = y^2 Cw/Iy, so m^2 = y G J + y^2 Cw/Iy. This is a quadratic in y with a positive root: (Cw/Iy) y^2 + G J y - m^2 = 0, y = (-G J + sqrt((G J)^2 + 4 m^2 Cw/Iy)) / (2 Cw/Iy).
Multiply top and bottom by (G J + d), with d = sqrt((G J)^2 + 4 m^2 Cw/Iy) = hypot(G J, 2 m sqrt(Cw/Iy)): the numerator becomes d^2 - (G J)^2 = 4 m^2 Cw/Iy, so y = 2 m^2/(G J + d). This also holds for Cw = 0 (y = m^2/(G J)), and has no cancellation. Then 1/y = (G J + d)/(2 m^2). Since L = pi sqrt(E Iy/y), L = pi sqrt(E Iy) sqrt((G J + d)/2)/m = (pi/m) sqrt(E Iy) sqrt((G J + d)/2). This is the expression of the code.

**Source.** Derived from the stated model above. Unread works in the register are see-also only.

## ltb_moment_monosymmetric

**What it calculates.** The elastic critical moment of a monosymmetric beam under uniform moment.

**Equation.** M = Py (a + sqrt(a^2 + c)), a = beta_x/2, c = Cw/Iy + G J / Py, Py = (pi/L)^2 E Iy.

**Steps of the code.** Checks inputs. If a < 0 the factor is c / (sqrt(a^2+c) - a) (no cancellation).

**Range and errors.** `InvalidInput` `beta_x` not finite; `cw` not >= 0; others not > 0. `NotFinite` when the result does not fit the type.

**Derivation.** Start with the equations of `ltb_moment` for a section with one axis of symmetry (the strong axis is the axis of bending). The bending stresses of M, taken about the shear centre, give an extra torque: the integral of the stress times the squared distance to the shear centre, which is M beta_x t' (the Wagner term; beta_x is the section property of the code, with its sign). The torque equation then has G J + M beta_x in place of G J: E Cw t'''' - (G J + M beta_x) t'' + M u'' = 0, with E Iy u'' + M t = 0 as before.
Put u'' = -M t/(E Iy) and t = T sin(pi x/L): E Cw (pi/L)^4 + (G J + M beta_x)(pi/L)^2 - M^2/(E Iy) = 0. Multiply by E Iy: Py (G J + M beta_x + (pi/L)^2 E Cw) = M^2 with Py = (pi/L)^2 E Iy. So M^2 - Py beta_x M - Py (G J + (pi/L)^2 E Cw) = 0.
The positive root is M = Py beta_x/2 + sqrt((Py beta_x/2)^2 + Py (G J + (pi/L)^2 E Cw)) = Py (a + sqrt(a^2 + c)), with a = beta_x/2 and c = (G J + (pi/L)^2 E Cw)/Py = G J/Py + Cw/Iy, because (pi/L)^2 E Cw/Py = Cw/Iy. For a < 0 the sum a + sqrt(a^2 + c) cancels; the equal form c/(sqrt(a^2 + c) - a) (multiply by (sqrt(a^2 + c) - a)/(sqrt(a^2 + c) - a)) is the one the code uses. For beta_x = 0 the result is the one of `ltb_moment` with k = kw = 1.

**Source.** Derived from the stated model above. Unread works in the register are see-also only.
