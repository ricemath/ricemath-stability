# Methods of the functions of `fem`

What each public function calculates, the steps the code does, the range and the source. Units: lengths in one unit chosen by the caller.

## fem_work_len

Returns `nodes * 5` (saturating): the number of work values the torsion functions need for a mesh of `nodes` nodes. A count, without unit. Valid for every `nodes`.

## shear_work_len

Returns `nodes * 7` (saturating): the number of work values the shear-area functions need. A count, without unit.

## torsion_constant_fem

The warping function w satisfies `laplacian(w) = 0` in the section and `dw/dn = y nx - x ny` on every boundary. Linear 3-node triangles are used; the system is solved by conjugate gradients with a diagonal preconditioner, element by element (no matrix, no allocation). `J` is the integral of `(dw/dx - y)^2 + (dw/dy + x)^2`. Errors: bad mesh, a work slice that is too short, no convergence. Units: length^4.

## shear_centre_trefftz

Same warping solve. The shear centre is the pole at which the warping function has no first moment about either centroidal axis (Trefftz's definition; it does not depend on Poisson's ratio). Units: length.

## warping_constant_fem

Same warping solve about the shear centre. `Cw` is the integral of the square of the warping function about that pole, with its mean removed. Units: length^6.

## shear_areas_pilkey

For a unit force through the shear centre the stress is `grad f + nu/(1+nu) h` less its torsion part, with `laplacian(f)` equal to minus the axial stress rate, h a quadratic compatibility field and nu Poisson's ratio. The shear area is taken from the strain energy. Units: length^2.

## shear_areas_cowper

Same stress field as `shear_areas_pilkey`; the shear area is taken from Cowper's mean shear angle. The two agree at `nu = 0` for a section that is symmetric about an axis of the force. Units: length^2.

