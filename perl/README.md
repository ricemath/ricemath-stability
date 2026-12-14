# Math::RiceMath::Stability v0.1.1

Calculate elastic column loads, beam moments and plate buckling stresses.
Use one consistent unit system.
The module has double and single precision functions.
It calls the RiceMath C library through FFI::Platypus.

Get a native C archive for your platform from
[the releases page](https://github.com/ricemath/ricemath-stability/releases).
Extract the archive.
Set `RICEMATH_STABILITY_LIB` to the absolute path of its shared library.
Use `.so` on Linux, `.dylib` on macOS or `.dll` on Windows.
The Perl distribution does not include this native library.

Install the Perl distribution with your package manager:

```sh
cpanm Math::RiceMath::Stability
```

Run this example after you install the native library:

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Stability qw(euler_load);
printf "critical load = %.1f N\n", euler_load(200_000, 1.0e6, 3000);
```

The example prints `critical load = 219324.5 N`.
See [the Perl guide](https://github.com/ricemath/ricemath-stability/blob/HEAD/docs/perl.md)
for all functions and input limits.
See `LICENSE` for the MIT OR Apache-2.0 terms.
