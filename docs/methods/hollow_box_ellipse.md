# Methods of the functions of `hollow_box_ellipse`

What each public function calculates, the steps the code does, the range and the source. Units: lengths in one unit chosen by the caller.

## HollowRectangle::new

Checks `width`, `height`, `thickness` (finite, greater than 0, `2 thickness` smaller than both outer sizes). The tube is `[0, width] x [0, height]` minus the centred hole `[t, b-t] x [t, h-t]`; it is the sum of four rectangles.

## HollowRectangle::rounded

Same checks as `new`, then finite `outer_radius` with `0 <= ro` and the inner radius `ri = ro - t >= 0` within the walls. The outer corners are quarter circles of radius `ro` and the inner corners quarter circles of radius `ri`; the section is four straight walls plus four quarter annuli.

## HollowRectangle accessors

The dimension functions return the stored checked inputs. They compute nothing.

## Ellipse::new

Checks `width` and `height` (finite, greater than 0). The ellipse has the semi-axes `a = width/2`, `b = height/2` in `[0, width] x [0, height]`.

## HollowEllipse::new

Checks the outer and inner sizes (finite, greater than 0, each inner size smaller than its outer size). The hole is concentric with the outer ellipse.

