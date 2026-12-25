# Methods of the functions of `i_shape`

What each public function calculates, the steps the code does, the range and the source. Units: lengths in one unit chosen by the caller.

## IShape::new

Checks the six dimensions (depth, top width and thickness, bottom width and thickness, web thickness: finite, greater than 0, web thinner than both flanges, `top_thickness + bottom_thickness < depth`). The I is three rectangles on one vertical centreline: bottom flange, web, top flange.

## IShape::symmetric

Same as `IShape::new` with one flange width and one flange thickness for both flanges.

## IShape::symmetric_filleted

Checks the symmetric shape first, then finite `r > 0`, `2r < d - 2tf` and `2r < bf - tw` (else `InvalidInput` named `root_radius`). Four circular root fillets join the web and the inner flange faces; they change no bounding box.

## IShape accessors

`root_radius`, `depth`, `top_width`, `top_thickness`, `bottom_width`, `bottom_thickness` and `web_thickness` return the stored checked inputs.

## IShape::shear_centre_y

Thin-wall midlines: `h = d - tt/2 - tb/2`, `I1 = tt bt^3/12`, `I2 = tb bb^3/12`, `y_sc = tb/2 + h I1/(I1 + I2)`. Units: length.

## IShape::warping_constant

Same midline model: `Cw = h^2 I1 I2/(I1 + I2)`; for equal flanges `Cw = tf bf^3 h^2/24`. Units: length^6.

## IShape::symmetric_tapered

Flange thickness `t(x) = tf + slope x` from the free edge; the outline is a straight polygon with exact Green integrals. Slope finite and `>= 0`; the root thickness must leave room in the depth. Derivation: `src/tapered.rs`.

