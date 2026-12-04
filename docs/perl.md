# Perl

## Status

`perl/` contains `Math::RiceMath::Stability` version 0.1.0. It is not on CPAN.
The binding returns elastic mechanics values, with no design-code factors.
Use consistent units and radians; section properties are caller inputs.
See the [function index](../README.md#find-a-function) and
[C library documentation](c-api.md) for input domains and ABI details.

## Why this route

FFI::Platypus calls the existing shared C library without a Perl extension
build or another implementation of the formulas. It is the only runtime
dependency beyond Perl's core modules. Each call owns its output storage and
error detail. The C layer delegates to the Rust core in the chosen precision.

## Setup

Use Perl 5.20 or later, FFI::Platypus 2.00 or later, and Cargo. Install
FFI::Platypus through your usual Perl package manager, then run from the
repository root:

```sh
cargo build --offline --locked -j 2 --release -p ricemath-stability-capi
perl -Iperl/lib perl/examples/example.pl
```

The loader uses `target/release/libricemath_stability_capi.so` under the
repository root (`.dylib` on macOS). To use a different library, set
`RICEMATH_STABILITY_LIB` to its absolute path before the first calculation:

```sh
RICEMATH_STABILITY_LIB="$PWD/target/release/libricemath_stability_capi.so" perl -Iperl/lib perl/examples/example.pl
```

An explicitly selected missing path raises `LibraryNotFound`; it does not fall
back to the default. Native loading happens on the first calculation.
Outside the checkout, supply an absolute `-I` path to `perl/lib` and select the
shared library explicitly. The Perl distribution does not bundle that library.
To prepare and install the Perl files, run `perl Makefile.PL`, `make`, and
`make install` from `perl/` after supplying the runtime dependency.

## API

Nothing is exported by default. Import individual names with, for example,
`use Math::RiceMath::Stability qw(euler_load);`.
Arguments are positional in the order below, without C output pointers or
`detail`. Every scalar result is a Perl number. Unsuffixed functions use C
`double` inputs and outputs; `_f32` functions round inputs and results to C
`float`, then widen the result to a Perl number. The two precisions need not
produce the same result. Use a Perl built with double-precision or wider
numeric values to preserve f64 results.

Both names in each row have the same arguments and result shape. Paired calls
return hash references with keys `k` and `m`, following the C output names.
For a foundation result, `k` is the critical load and `m` the mode; for stability
functions, `k` is `s` and `m` is `c`. Plate `m` is a floating-point half-wave count.

| Functions (f64 / f32) | Arguments in order | Result |
|---|---|---|
| `euler_load`, `euler_load_f32` | `e, i, l_eff` | Critical load (number) |
| `stepped_column_factor`, `stepped_column_factor_f32` | `e, i1, l1, n1, i2, l2, n2` | Stepped-column load factor (number) |
| `euler_load_foundation`, `euler_load_foundation_f32` | `e, i, l, k_f` | `{ k => critical load, m => mode }` |
| `euler_stress`, `euler_stress_f32` | `e, slenderness` | Critical stress (number) |
| `euler_slenderness`, `euler_slenderness_f32` | `e, stress` | Slenderness (number) |
| `secant_max_stress`, `secant_max_stress_f32` | `sigma, e, slenderness, ecc` | Maximum stress (number) |
| `secant_yield_stress`, `secant_yield_stress_f32` | `yield_stress, e, slenderness, ecc` | Mean stress at first yield (number) |
| `secant_max_stress_unequal`, `secant_max_stress_unequal_f32` | `sigma, e, slenderness, ecc_a, ecc_b` | Maximum compressive stress (number) |
| `secant_yield_stress_unequal`, `secant_yield_stress_unequal_f32` | `yield_stress, e, slenderness, ecc_a, ecc_b` | Mean stress at first yield (number) |
| `k_braced`, `k_braced_f32` | `ga, gb` | Effective length factor (number) |
| `k_sway`, `k_sway_f32` | `ga, gb` | Effective length factor (number) |
| `g_for_k_braced`, `g_for_k_braced_f32` | `k, gb` | End stiffness ratio (number) |
| `g_for_k_sway`, `g_for_k_sway_f32` | `k, gb` | End stiffness ratio (number) |
| `stability_functions`, `stability_functions_f32` | `p` | `{ k => s, m => c }` |
| `amplification_uniform_load`, `amplification_uniform_load_f32` | `p` | Moment amplification (number) |
| `amplification_point_load`, `amplification_point_load_f32` | `p` | Moment amplification (number) |
| `amplification_end_moments`, `amplification_end_moments_f32` | `p, beta` | Moment amplification (number) |
| `amplification_fixed_uniform_end`, `amplification_fixed_uniform_end_f32` | `p` | Moment amplification (number) |
| `amplification_fixed_uniform_mid`, `amplification_fixed_uniform_mid_f32` | `p` | Moment amplification (number) |
| `amplification_fixed_point_load`, `amplification_fixed_point_load_f32` | `p` | Moment amplification (number) |
| `deflection_amplification_uniform_load`, `deflection_amplification_uniform_load_f32` | `p` | Deflection amplification (number) |
| `deflection_amplification_point_load`, `deflection_amplification_point_load_f32` | `p` | Deflection amplification (number) |
| `deflection_amplification_fixed_uniform_load`, `deflection_amplification_fixed_uniform_load_f32` | `p` | Deflection amplification (number) |
| `deflection_amplification_fixed_point_load`, `deflection_amplification_fixed_point_load_f32` | `p` | Deflection amplification (number) |
| `johnson_transition`, `johnson_transition_f32` | `yield_stress, e` | Transition slenderness (number) |
| `johnson_stress`, `johnson_stress_f32` | `yield_stress, e, slenderness` | Critical stress (number) |
| `rankine_stress`, `rankine_stress_f32` | `yield_stress, e, slenderness` | Critical stress (number) |
| `tangent_modulus`, `tangent_modulus_f32` | `e, sigma_02, n, sigma` | Tangent modulus (number) |
| `tangent_modulus_stress`, `tangent_modulus_stress_f32` | `e, sigma_02, n, slenderness` | Critical stress (number) |
| `ltb_moment`, `ltb_moment_f32` | `e, g, iy, j, cw, l, k, kw` | Critical moment (number) |
| `ltb_length`, `ltb_length_f32` | `e, g, iy, j, cw, m` | Critical span (number) |
| `ltb_moment_monosymmetric`, `ltb_moment_monosymmetric_f32` | `e, g, iy, j, cw, beta_x, l` | Critical moment (number) |
| `plate_k_compression`, `plate_k_compression_f32` | `alpha` | `{ k => coefficient, m => half-wave count }` |
| `plate_k_biaxial`, `plate_k_biaxial_f32` | `alpha, phi` | `{ k => coefficient, m => half-wave count }` |
| `plate_critical_stress`, `plate_critical_stress_f32` | `k, e, nu, t, b` | Critical stress (number) |
| `plate_k_compression_clamped`, `plate_k_compression_clamped_f32` | `alpha` | `{ k => coefficient, m => half-wave count }` |
| `plate_k_compression_free_edge`, `plate_k_compression_free_edge_f32` | `alpha, nu` | Buckling coefficient (number) |
| `torsional_load`, `torsional_load_f32` | `e, g, j, cw, l_z, r0` | Critical load (number) |
| `flexural_torsional_symmetric`, `flexural_torsional_symmetric_f32` | `py, pz, h` | Smaller coupled load (number) |
| `flexural_torsional_load`, `flexural_torsional_load_f32` | `px, py, pz, x0, y0, r0` | Smallest coupled load (number) |

`$Math::RiceMath::Stability::VERSION` is the Perl distribution version.
The table lists every member of `@Math::RiceMath::Stability::EXPORT_OK`.

## Errors

Wrong argument counts throw a text exception naming the expected arguments.
Native failures throw objects derived from `Math::RiceMath::Stability::Error`.
Catch them with `eval`, save `$@` immediately, and check `ref` before `->isa`
as the example does. Unknown exceptions should be rethrown.

| Exception suffix (under `Math::RiceMath::Stability::Error::`) | Meaning |
|---|---|
| `InvalidInput` | Nonfinite or out-of-domain input |
| `NotFinite` | Result is not finite in the selected precision |
| `NotConverged` | Root search did not converge |
| `NullPointer` | Required C output pointer is null |
| `Panic` | Internal panic caught by the C boundary |
| `UnknownError` | Unrecognized native error kind |
| `LibraryNotFound` | Selected shared library is missing; message names both lookup locations |

Exceptions stringify through `message`. Native errors expose `status`, `kind`,
`kind_name`, `field`, `reason`, and `position` accessors. `field` is the core
input name; `position` is the zero-based C argument position, or `undef` when
no argument is identified. Status is `kind + 256 * (position + 1)` when a
position is present, otherwise the kind alone. Optional numeric accessors
`expected`, `found`, `index`, `expected_value`, and `found_value` return `undef`
unless marked by the C detail mask; `NotConverged` uses `found` for the step
count. Each exception owns its details, so a later call cannot overwrite them.
Loader errors carry a message rather than native status/detail fields.

## Lint and tests

Run `tools/gate.sh` from the repository root. Its Perl steps are:

- `perl -c` on Perl files and `podchecker -warnings -warnings` on modules.
- `perlcritic --profile perl/.perlcriticrc` at severity 3.
- `perltidy --profile=perl/.perltidyrc -st` compared with each source file.
- `prove -I perl/lib -r perl/t`, after building the C library and native
  fixture results. Tests use Test2::V0; the gate reports a skip if it or
  FFI::Platypus is missing. Optional lint tools report a skip when absent.

Lint exceptions use `## no critic (Policy::Name) -- reason`, naming one policy
and explaining the exception. The gate checks this syntax even without
perlcritic. No additional runtime dependency is needed for this document's tests.

`perl/t/20-docs.t` checks the script source, every output line and all exported
names against this document. `perl/t/21-dist.t` copies the distribution into a
system temporary directory, runs `perl Makefile.PL`, `make distcheck`, and
`make dist`, and checks that the tarball includes the example and these tests.
It skips with a reason when `make` is absent and cleans its temporary directory.
The distcheck assertion checks both stdout and stderr for missing-file reports.
No packaging files are written into the checkout.

## Example

The checked script [perl/examples/example.pl](../perl/examples/example.pl)
uses five modules and catches one invalid-input error. Its values use N and mm;
`%.15g` formatting gives fixed text output. Run it with the setup command above.

```perl
#!/usr/bin/env perl

use 5.020;
use strict;
use warnings;
use Carp qw(croak);

use Math::RiceMath::Stability qw(
    euler_load secant_yield_stress plate_k_compression k_sway ltb_moment
);

# N and mm throughout: moduli in N/mm^2, second moments in mm^4.
printf "euler_load: %.15g N\n", euler_load( 200_000, 1.0e6, 3000 ) or croak "print: $!";
printf "secant_yield_stress: %.15g N/mm^2\n", secant_yield_stress( 250, 200_000, 100, 0.2 )
    or croak "print: $!";
my $plate = plate_k_compression(2.4);
printf "plate_k_compression: k=%.15g m=%.15g\n", $plate->{k}, $plate->{m} or croak "print: $!";
printf "k_sway: %.15g\n", k_sway( 1, 1 ) or croak "print: $!";
printf "ltb_moment: %.15g N mm\n", ltb_moment( 200_000, 77_000, 1.0e6, 1.0e4, 1.0e9, 3000, 1, 1 )
    or croak "print: $!";

my $success = eval { euler_load( -1, 1, 1 ); 1; };
if ( !$success ) {
    my $error = $@;
    croak $error if !ref $error || !$error->isa('Math::RiceMath::Stability::Error::InvalidInput');
    printf "error: code=%d kind=%s position=%d field=%s\n",
        $error->status, $error->kind_name, $error->position, $error->field
        or croak "print: $!";
}

1;
```

<!-- expected output of perl/examples/example.pl -->
```text
euler_load: 219324.54224643 N
secant_yield_stress: 138.944935040361 N/mm^2
plate_k_compression: k=4.13444444444444 m=2
k_sway: 1.31727510262891
ltb_moment: 14730348.0054396 N mm
error: code=257 kind=invalid_input position=0 field=e
```
