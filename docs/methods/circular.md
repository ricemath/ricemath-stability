# Methods of the functions of `circular`

What each public function calculates, the steps the code does, the range and the source. Units: lengths in one unit chosen by the caller.

## CircularSector::new

Checks `radius` (finite, greater than 0) and `half_angle` (radians, in `(0, pi]`) and stores them with inner radius 0. The sector is symmetric about the vertical line through its centre.

## CircularSector::annular

Checks like `new`, then finite `0 < inner_radius < radius` (else `InvalidInput` named `inner_radius`). The annular sector is the sector of `radius` minus the concentric sector of `inner_radius` with the same half angle.

## CircularSector accessors

`inner_radius`, `radius` and `half_angle` return the stored checked inputs.

## Semicircle::new

Checks `diameter` (finite, greater than 0). A semicircle is the sector of radius `d/2` with half angle `pi/2`, flat side down.

## Semicircle accessors

`diameter` returns the stored checked input.

