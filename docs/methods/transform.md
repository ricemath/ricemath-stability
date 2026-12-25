# Methods of the functions of `transform`

What each public function calculates, the steps the code does, the range and the source. Units: lengths in one unit chosen by the caller.

## shift

Moments are `ixx = int y^2 dA`, `iyy = int x^2 dA`, `ixy = int x y dA`. A new origin moved by `(dx, dy)` relative to the old one, with coordinates `x' = x - dx`, `y' = y - dy`, gives `int y'^2 dA = int y^2 dA - 2 dy int y dA + dy^2 A`. The code takes `m` as moments about the centroid (first moments 0) and adds the terms: `ixx + A dy^2`, `iyy + A dx^2`, `ixy + A dx dy`. A negative area undoes the shift (round-trip tested). No error path.

## rotate

New axes are turned by the angle a (counterclockwise): `u = x c + y s`, `v = -x s + y c`, with `c = cos a`, `s = sin a`. Then `ixx' = int v^2 dA = c^2 ixx + s^2 iyy - 2 s c ixy`, `iyy' = int u^2 dA = s^2 ixx + c^2 iyy + 2 s c ixy`, `ixy' = int u v dA = s c (ixx - iyy) + (c^2 - s^2) ixy`. With the double angle, `mean = (ixx + iyy)/2`, `half = (ixx - iyy)/2`: `ixx' = mean + half cos 2a - ixy sin 2a`, `iyy' = mean - half cos 2a + ixy sin 2a`, `ixy' = half sin 2a + ixy cos 2a`; these are the code's lines. A zero angle returns the input unchanged.

## principal

The principal axes make `ixy' = 0` in the rotation formulas: `tan 2a = -2 ixy/(ixx - iyy)`. The code takes `theta = atan2(-2 ixy, ixx - iyy)/2`, and gives `pi/2` for the rounded end `-pi/2` (the same axis). With `r = hypot((ixx - iyy)/2, ixy)` the moments are `i1 = (ixx + iyy)/2 + r`, `i2 = (ixx + iyy)/2 - r` (the extremes of `ixx'`). When `ixy = 0` the code returns the larger of `ixx`, `iyy` as `i1` with angle 0 (or `pi/2`) and does no trigonometry.

