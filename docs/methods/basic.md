# Methods of the functions of `basic`

What each public function calculates, the steps the code does, the range and the source. Units: lengths in one unit chosen by the caller.

## Rectangle::new

Checks `width` then `height` (finite, greater than 0) and stores them. The rectangle is `[0, width] x [0, height]`.

## Rectangle accessors

`width` and `height` return the stored checked inputs.

## Circle::new

Checks `diameter` (finite, greater than 0) and stores it. The circle has its bounding box `[0, d] x [0, d]`.

## Circle accessors

`diameter` returns the stored checked input.

## HollowCircle::new

Checks `diameter` and `thickness` (finite, greater than 0) and `2 thickness < diameter`. The pipe is the circle of diameter `d` minus the concentric circle of diameter `d - 2t`.

## HollowCircle accessors

`diameter` (outer) and `thickness` return the stored checked inputs.

