# Methods of the functions of `angle_z`

What each public function calculates, the steps the code does, the range and the source. Units: lengths in one unit chosen by the caller.

## Angle::new

Checks `leg_x`, `leg_y` and `thickness` (each finite and greater than 0, in that order) and stores them. Valid range: the thickness must be smaller than both legs, else `InvalidInput`. The angle is the union of the horizontal leg `[0, leg_x] x [0, t]` and the vertical leg `[0, t] x [t, leg_y]`.

## Angle::equal

Same as `Angle::new(leg, leg, thickness)`: both legs have the length `leg`. Errors are those of `Angle::new`.

## Angle accessors

`leg_x`, `leg_y` and `thickness` return the checked value that `new` or `equal` stored. They compute nothing.

## Angle::shear_centre

Thin-wall model: the shear centre is the meeting point of the two leg midlines, `[t/2, t/2]` in the frame of the angle. The code returns that pair. This is an approximation for thin legs; it is not the exact solid-section result.

## Angle::filleted

Checks the sharp dimensions first, then finite `r >= 0`, `r < leg_x - t` and `r < leg_y - t`. The sharp section gets one root fillet: area `(1-pi/4) r^2`, first moment `q = r - r/(6 (1-pi/4))` and the moments `J`, `K` of the fillet, moved to the centroid by the parallel-axis rule. A radius of 0 gives the sharp result bit for bit. The derivation is in `src/fillets.rs` and is not repeated here.

## ZShape::new

Checks `depth`, `flange_width`, `flange_thickness` and `web_thickness` (finite, greater than 0; `2 flange_thickness < depth`, `web_thickness < flange_width`) and stores them. The Z is the union of three rectangles: bottom flange `[0, bf] x [0, tf]`, web `[bf-tw, bf] x [tf, d-tf]`, top flange `[bf-tw, 2bf-tw] x [d-tf, d]`.

## ZShape accessors

`depth`, `flange_width`, `flange_thickness` and `web_thickness` return the stored checked inputs. They compute nothing.

## ZShape::shear_centre

The thin-wall midline shape is point symmetric, so the shear centre is its centre `[xw, d/2]` with `xw = bf - tw/2`. The code returns that pair.

## ZShape::warping_constant

Thin-wall model with the pole at the shear centre. The normalised sectorial coordinate omega starts at 0 at the bottom free end and is linear on each of the three midline segments. Its weighted mean `int omega t ds / int t ds` is subtracted, and `Cw = sum t L (a^2 + a b + b^2)/3` over the segments for the end values a, b. Units: length^6. It is validated against quadrature in `tests/angle_z.rs`.

