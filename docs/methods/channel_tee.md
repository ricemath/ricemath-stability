# Methods of the functions of `channel_tee`

What each public function calculates, the steps the code does, the range and the source. Units: lengths in one unit chosen by the caller.

## Channel::new

Checks `depth`, `flange_width`, `flange_thickness` and `web_thickness` (finite, greater than 0, with `2 flange_thickness < depth` and `web_thickness < flange_width`). The channel is the union of the bottom flange `[0, bf] x [0, tf]`, the top flange `[0, bf] x [d-tf, d]` and the web `[0, tw] x [tf, d-tf]`.

## Channel accessors

`depth`, `flange_width`, `flange_thickness` and `web_thickness` return the stored checked inputs.

## Channel::shear_centre_x

Thin-wall midline model with `b = bf - tw/2` and `h = d - tf`: `e = 3 b^2 tf / (6 b tf + h tw)` and `shear_centre_x = tw/2 - e`. An approximation, not the exact solid-section result. Units: length.

## Channel::warping_constant

Same midline model: `Cw = tf b^3 h^2 (3 b tf + 2 h tw) / (12 (6 b tf + h tw))`. Units: length^6. Checked against sectorial quadrature in `tests/channel_warping.rs`.

## Channel::filleted

Sharp dimensions are checked first; then finite `r >= 0`, `r < flange_width - web_thickness` and `2r < depth - 2 flange_thickness`. Four root fillets are added to the sharp section by the parallel-axis rule (fillet area `(1-pi/4) r^2`). Radius 0 gives the sharp result bit for bit. Derivation: `src/fillets.rs`.

## Channel::tapered

Flange thickness grows with a slope from the free edge: `t(x) = flange_thickness + slope x`. The outline is a straight polygon and its integrals are exact (Green). Limits: slope finite and `>= 0`, and the root thickness must leave room in the depth. Derivation: `src/tapered.rs`.

## Tee::new

Checks the four dimensions (finite, greater than 0, `flange_thickness < depth`, `web_thickness < flange_width`). The tee is the flange `[0, bf] x [d-tf, d]` plus the stem `[bf/2 - tw/2, bf/2 + tw/2] x [0, d-tf]`.

## Tee accessors

`depth`, `flange_width`, `flange_thickness` and `web_thickness` return the stored checked inputs.

## Tee::shear_centre_y

Thin-wall model: the shear centre is where the flange and stem midlines meet, `y = d - tf/2` (and `x = bf/2`). Units: length.

## Tee::filleted

Sharp dimensions first; then finite `r >= 0`, `2r < flange_width - web_thickness` and `r < depth - flange_thickness`. Two root fillets are added by the parallel-axis rule. Radius 0 gives the sharp result bit for bit. Derivation: `src/fillets.rs`.

