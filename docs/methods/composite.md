# Methods of the functions of `composite`

What each public function calculates, the steps the code does, the range and the source. Units: lengths in one unit chosen by the caller.

## Composite::new

Returns an empty accumulator: part count 0 and every sum 0. It allocates nothing.

## Composite::add

Checks `dx`, `dy`, `angle` (finite) and `weight` (finite, not 0). The part is turned by `angle` and moved by `(dx, dy)`; the first part fixes the local origin. The sums `S0 = sum w A`, `S1 = sum w A p` and `S2` (turned moments plus `w A p p^T`) grow by this part, and the bounding box grows by the turned box when `weight > 0`. Weight 1 is solid, -1 a hole, another weight a modular ratio.

## Composite::section

Fails with `ZeroArea` when no part was added or `S0` is not greater than 0. Otherwise the centroid is `S1/S0` and the centroidal moments are `S2 - S0 c c^T`. `zpx` and `zpy` are `None`. The result is finished through `crate::section::finish`.

