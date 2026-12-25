# Methods of the functions of `torsion`

What each public function calculates, the steps the code does, the range and the source. Units: lengths in one unit chosen by the caller.

## torsion_circle

Definition: `J = int r^2 dA` over the disc of diameter d. With `dA = 2 pi r dr`: `J = 2 pi int_0^(d/2) r^3 dr = pi d^4/32`. The code computes `pi/32 * (d d) * (d d)`. Units: length^4. Errors: `InvalidInput` for a bad diameter; `OutOfRange` named `j` for a non-finite or sub-normal result. For a solid circle the stress function is `phi = G theta (r0^2 - r^2)/2` and the torsion constant equals the polar moment.

## torsion_hollow_circle

From the solid circle: `J = pi/32 (d^4 - di^4)` with `di = d - 2t`. Since `d^2 - di^2 = 4t(d - t)`, `d^4 - di^4 = (d^2 - di^2)(d^2 + di^2) = 4t(d - t)(d^2 + di^2)`, so `J = pi/8 t (d - t)(d^2 + di^2)`, the factored form the code uses (no cancellation for thin walls). Errors: `InvalidInput` for bad inputs or `2t >= d`; `OutOfRange` named `j`.

## torsion_ellipse

Saint-Venant torsion with the Prandtl stress function `phi = k (1 - x^2/a^2 - y^2/b^2)`, zero on the boundary, with `a = width/2`, `b = height/2`. The field equation `laplacian(phi) = -2 G theta` gives `k = G theta a^2 b^2/(a^2 + b^2)`. The torque is `T = 2 int phi dA = 2k (pi a b - pi a b/4 - pi a b/4) = k pi a b`. So `J = T/(G theta) = pi a^3 b^3/(a^2 + b^2)`. The code computes `t = a b`, `J = pi t (t t/(a a + b b))`. Errors as `torsion_circle`.

## torsion_equilateral_triangle

`J = sqrt(3) side^4/80`, evaluated in the caller's type. No derivation is written here. Errors: `InvalidInput` for a bad side; `OutOfRange` named `j`.

## torsion_rectangle

With `big >= small` the code sums the series `J = big small^3 [1/3 - 64/pi^5 (small/big) (lambda5 - tail)]`, where `lambda5` is the sum of `1/n^5` over odd n (stored as a constant) and `tail` is the sum over odd n of `2/((exp(n pi big/(2 small)) ... + 1) n^5)`; terms run over odd n from 1 up to 4001 and stop when a term is below `2^-60 lambda5`. Errors: `InvalidInput`; `OutOfRange` named `j`. Units: length^4.

## torsion_thin_wall_closed

Closed thin tube with wall thickness t(s) and enclosed mid-line area A. Equilibrium of the torque: `T = 2 A q`, with q the constant shear flow. Shear strain `q/(G t)` gives the twist rate `theta = (1/(2 A G)) q sum(l_i/t_i)` (energy or circulation of the strain around the wall). With `J = T/(G theta)`: `J = 4 A^2 / sum(l_i/t_i)`. The code sums `l_i/t_i` over the `[length, thickness]` pairs, then `4 A A / sum`. Errors: `InvalidInput` (bad area, empty or bad segments); `OutOfRange` named `j`.

## torsion_thin_wall_open_approx

`J = sum(length thickness^3)/3` over the segments, the thin-strip limit of the rectangle series. The code sums `l t t t` and divides by 3. Thinness is a caller assumption; it is not checked. Errors: `InvalidInput` named `segments`; `OutOfRange` named `j`.

