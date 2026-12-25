# Methods of the functions of `batch`

What each public function calculates, the steps the code does, the range and the source. Units: lengths in one unit chosen by the caller.

## rectangle_batch

Bulk form: for each rectangle it gives the width and height to the same checked arithmetic as `Rectangle::new` and its section, and stores one `Result` for each rectangle in `out`. It allocates nothing. The result of each item is the same as the scalar call. The scalar section is a trait method (`Shape::section`) that is outside this register, so this entry stays a gap.

## batch_kernel

Returns the name of the loop that the batch functions use. With the feature `simd` it returns the name given by `crate::simd::kernel_name()`; without it a fixed name of the scalar loop. It calculates nothing from a section.

