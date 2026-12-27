# Methods of src/torsional.rs

Written by hand from the code. A function with a Definition or Derivation line is complete; the others stay in the gap list until a source is read. The plain function names the method of its `_u`, `_propagate` and `_batch` forms.

## torsional_load

**What it calculates.** The torsional buckling load of a column.

**Equation.** P = (G J + (pi/l_z)^2 E Cw) / r0^2.

**Steps of the code.** Checks inputs; the formula in `T`.

**Range and errors.** `InvalidInput` `cw` not >= 0; others not > 0. `NotFinite` when the result does not fit the type.

**Derivation.** Model: a thin-walled open section, twist t(x) about the shear centre, simply supported in torsion with warping free, so t = T sin(pi x/l_z). Start with the three coupled equations of the section (u, v are the displacements of the centroid axis, (x0, y0) is the vector from the centroid to the shear centre, r0^2 = x0^2 + y0^2 + (Ix + Iy)/A):
E Iy u'''' + P u'' + P y0 t'' = 0; E Ix v'''' + P v'' - P x0 t'' = 0; E Cw t'''' - (G J - P r0^2) t'' + P y0 u'' - P x0 v'' = 0.
The term P r0^2 t'' comes from the energy of the axial force: a fibre at the distance d from the shear axis shortens by d^2 t'^2/2 for a twist t', and the sum of P/A d^2 over the area is P r0^2. For a section with no offset (x0 = y0 = 0) the first two equations do not contain t and the third reads E Cw t'''' - (G J - P r0^2) t'' = 0. Put t = T sin(pi x/l_z), so t'' = -(pi/l_z)^2 t and t'''' = (pi/l_z)^4 t, and divide by (pi/l_z)^2 T: E Cw (pi/l_z)^2 + G J - P r0^2 = 0. Hence P = (G J + (pi/l_z)^2 E Cw)/r0^2. This is the expression of the code, with l_z the effective length of the twist.

**Source.** Derived from the stated model above. Unread works in the register are see-also only.

## flexural_torsional_symmetric

**What it calculates.** The flexural-torsional load of a singly symmetric section from Py, Pz and h = 1 - (offset/r0)^2, where the offset is the distance of the shear centre from the centroid on the axis of symmetry.

**Equation.** P = 2 Py Pz / (Py + Pz + hypot(Py - Pz, 2 sqrt(1-h) sqrt(Py Pz))).

**Steps of the code.** Checks inputs; the form above.

**Range and errors.** `InvalidInput` `h` > 1 or any input not > 0. `NotFinite` when the result does not fit the type.

**Derivation.** Start with the three equations of `torsional_load` and put u = U sin(pi x/l), v = V sin(pi x/l), t = T sin(pi x/l). With Py = (pi/l)^2 E Iy, Px = (pi/l)^2 E Ix and Pz = (G J + (pi/l)^2 E Cw)/r0^2, divide each equation by (pi/l)^2 and change the sign: (P - Py) U + P y0 T = 0; (P - Px) V - P x0 T = 0; P y0 U - P x0 V + r0^2 (P - Pz) T = 0. (Third row: (pi/l)^2 E Cw + G J = r0^2 Pz.)
Let the axis of symmetry be the y axis of the section, so x0 = 0 and the offset is y0. The second equation then has only V and gives the flexural load Px. The other two give a 2 by 2 system with the determinant (P - Py) r0^2 (P - Pz) - P^2 y0^2 = 0. Divide by r0^2 and put h = 1 - (y0/r0)^2: h P^2 - (Py + Pz) P + Py Pz = 0.
The roots are P = ((Py + Pz) -/+ sqrt((Py + Pz)^2 - 4 h Py Pz))/(2 h). The smaller one is the load. The product of the roots is Py Pz/h, so the smaller root is 2 Py Pz/(Py + Pz + sqrt((Py + Pz)^2 - 4 h Py Pz)), which has no cancellation. Since (Py + Pz)^2 - 4 h Py Pz = (Py - Pz)^2 + 4 (1 - h) Py Pz, the root is the form of the code, with hypot(Py - Pz, 2 sqrt((1 - h) Py Pz)) as the square root. For h = 1 (no offset) the load is the smaller of Py and Pz.

**Source.** Derived from the stated model above. Unread works in the register are see-also only.

## flexural_torsional_load

**What it calculates.** The lowest flexural-torsional load from Px, Py, Pz and shear-centre offsets x0, y0.

**Equation.** (P - Px)(P - Py)(P - Pz) - P^2 ((x0/r0)^2 (P - Py) + (y0/r0)^2 (P - Px)) = 0.

**Steps of the code.** Scales by m = min(Px, Py, Pz). Bisection of the scaled cubic on [0, 1]; result root times m. Root search: bisection (`solve::bisect`): halve the bracket until no float lies between the ends (at most 2200 halvings); `NotConverged` when the ends show no sign change or `f` gives NaN.

**Range and errors.** `InvalidInput` loads, `r0` not > 0; `x0`, `y0` not finite; `r0^2` <= x0^2 + y0^2. `NotFinite` when the result does not fit the type. `NotConverged`.

**Derivation.** Start with the three equations of `torsional_load` and the system of `flexural_torsional_symmetric`, with the three modes proportional to sin(pi x/l). The coefficient matrix of (U, V, T) is
[P - Py, 0, P y0; 0, P - Px, -P x0; P y0, -P x0, r0^2 (P - Pz)].
The determinant, expanded along the first row, is (P - Py)((P - Px) r0^2 (P - Pz) - P^2 x0^2) + P y0 (0 - (P - Px) P y0) = r0^2 (P - Px)(P - Py)(P - Pz) - P^2 x0^2 (P - Py) - P^2 y0^2 (P - Px). A non-zero mode needs a zero determinant. Divide by r0^2: (P - Px)(P - Py)(P - Pz) - P^2 (x0/r0)^2 (P - Py) - P^2 (y0/r0)^2 (P - Px) = 0. This is the cubic of the code.
The load is the lowest positive root. Let f(P) be the cubic. f(0) = -Px Py Pz < 0. At P = m = min(Px, Py, Pz) one of the three factors is zero, so f(m) is minus m^2 times a sum of non-negative terms: f(m) <= 0 is not what the code needs; the code checks the sign of the scaled cubic on [0, 1] and returns `NotConverged` when it finds no sign change. Because r0^2 > x0^2 + y0^2 the cubic has three real roots, and the lowest one is the physical load, below m.

**Source.** Derived from the stated model above. Unread works in the register are see-also only.
