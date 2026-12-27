# Math::RiceMath::Stability, for Perl

**Languages:** [Rust](https://github.com/ricemath/ricemath-stability/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-stability/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-stability/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-stability/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-stability/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-stability/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-stability/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-stability/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-stability/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-stability/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-stability/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-stability/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-stability/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-stability/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-stability/blob/main/docs/excel-xll.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-stability/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-stability/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-stability/blob/main/docs/pages/under-construction.md#vb)

ricemath-stability is a library of small calculations for slim parts that can bend, twist or buckle. Buckling means that a part under push suddenly bends away, even when the material is still strong. A thin ruler that you push on its ends does this. Engineers who design columns, beams, steel frames and thin plates need these numbers. So do students and people who write tools for them. You give the library sizes, material values and loads, and it gives back a force, a stress or a length. For example, you give the stiffness of a steel column and its length, and `euler_load` tells you the force at which the column starts to bend sideways. The library has no design rules and no safety factors: it gives the pure physical values.

The Perl module is `Math::RiceMath::Stability`, version 0.1.2. It is on CPAN. It calls the C library of this repository through FFI::Platypus. It has every function, for double and single precision.

## Install

### Install from CPAN

The module is on CPAN as `Math::RiceMath::Stability`. The module needs the C library. Get the library first:

1. Download the prebuilt C library from the [GitHub releases page](https://github.com/ricemath/ricemath-stability/releases). Choose the file for your system.
2. Set `RICEMATH_STABILITY_LIB` to the absolute path of the library. Or install the library in a system library path.

Then install the module:

```sh
cpanm Math::RiceMath::Stability
```

- The module page is on [MetaCPAN](https://metacpan.org/pod/Math::RiceMath::Stability).
- Use Perl 5.20 or later.

### Build from a checkout

Build the module from a checkout when you want the source:

- Use Perl 5.20 or later.
- Install FFI::Platypus 2.00 or later with your usual Perl package manager.
- Install Cargo (the Rust build tool). It builds the C library.

Run these commands from the root of the checkout:

```sh
git clone https://github.com/ricemath/ricemath-stability.git
cd ricemath-stability
cargo build --offline --locked -j 2 --release -p ricemath-stability-capi
perl -Iperl/lib perl/examples/example.pl
```

- The module loads `target/release/libricemath_stability_capi.so` below the root of the checkout (`.dylib` on macOS).
- To use another library, set `RICEMATH_STABILITY_LIB` to its absolute path before the first calculation.
- An explicit path that does not exist raises `LibraryNotFound`. There is no fall back to the default.
- Outside the checkout, give an absolute `-I` path to `perl/lib` and select the shared library. The Perl files do not contain the library.
- To install the Perl files, run `perl Makefile.PL`, `make` and `make install` in `perl/`.

The module exports nothing by default. Import only the names that you need:

```text
use Math::RiceMath::Stability qw(euler_load);
```

## Quick start

This program gets five results and then shows an error. It is the file `perl/examples/example.pl`. Run it with the last command of the Install section:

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

This program shows an error. A zero elastic modulus is not allowed. `eval` catches the exception object:

```perl
use 5.020;
use strict;
use warnings;
use Math::RiceMath::Stability qw(euler_load);

my $ok = eval { euler_load( 0, 1, 1 ); 1 };
if ( !$ok ) {
    my $error = $@;
    die $error if !ref $error;
    print "kind: ", $error->kind_name, "\n";
    print "field: ", $error->field, "\n";
    print "status: ", $error->status, "\n";
}
```

```text
kind: invalid_input
field: e
status: 257
```

## Functions

Use one set of units for all inputs, for example N and mm. Angles are in radians. Arguments are positional, in the order of the Inputs table. The table is the index; each name links to its section.

Every function has a single-precision twin with the suffix `_f32`, for example `euler_load_f32`. It has the same arguments and the same result shape.

| Function | What it gives |
|---|---|
| [`euler_load`](#euler_load) | Tells you the force at which a long, thin, straight column starts to bend sideways. |
| [`euler_stress`](#euler_stress) | Tells you the stress at which a column of a given slenderness starts to bend sideways. |
| [`euler_slenderness`](#euler_slenderness) | Tells you how slim a column may be before a given stress makes it bend sideways. |
| [`euler_load_foundation`](#euler_load_foundation) | Tells you the force at which a column that rests on an elastic bed starts to bend, and how many half waves the bent shape has. |
| [`stepped_column_factor`](#stepped_column_factor) | Tells you by what factor you must multiply the force pattern of a column made of two segments of different stiffness to reach its buckling load. |
| [`secant_max_stress`](#secant_max_stress) | Tells you the largest stress in a column when the load does not push exactly on the centre line. |
| [`secant_yield_stress`](#secant_yield_stress) | Tells you the average stress at which an offset column first starts to yield (the material starts to deform for good). |
| [`secant_max_stress_unequal`](#secant_max_stress_unequal) | Tells you the largest stress in a column when the load is offset by different amounts at the two ends. |
| [`secant_yield_stress_unequal`](#secant_yield_stress_unequal) | Tells you the average stress at which the largest stress of a column with different end offsets reaches the yield stress. |
| [`johnson_transition`](#johnson_transition) | Tells you the slenderness where two column rules meet. |
| [`johnson_stress`](#johnson_stress) | Tells you the failure stress of a column of a given slenderness, for short and long columns with one rule. |
| [`rankine_stress`](#rankine_stress) | Tells you the failure stress of a column by a second rule. |
| [`tangent_modulus`](#tangent_modulus) | Tells you how stiff a material is at a given stress, when its stress-strain curve bends. |
| [`tangent_modulus_stress`](#tangent_modulus_stress) | Tells you the stress at which a column of a given slenderness starts to bend sideways, when the material stiffness falls as the stress grows. |
| [`k_braced`](#k_braced) | Tells you how long a column behaves, as a share of its real length, when the frame cannot sway. |
| [`k_sway`](#k_sway) | Tells you how long a column behaves, as a share of its real length, when the frame can sway. |
| [`g_for_k_braced`](#g_for_k_braced) | Tells you what end stiffness ratio one end of a braced frame column needs to reach a target effective length factor. |
| [`g_for_k_sway`](#g_for_k_sway) | Tells you what end stiffness ratio one end of a sway frame column needs to reach a target effective length factor. |
| [`stability_functions`](#stability_functions) | Tells you the two stiffness numbers of a beam that carries a compression force. |
| [`amplification_uniform_load`](#amplification_uniform_load) | Tells you by how much a compression force makes the bending of a column grow, when the sideways load is spread along the column. |
| [`amplification_point_load`](#amplification_point_load) | Tells you by how much a compression force makes the bending of a column grow, when one sideways load acts at mid-span. |
| [`amplification_end_moments`](#amplification_end_moments) | Tells you by how much a compression force makes the bending of a column grow, when moments act at the two ends. |
| [`amplification_fixed_uniform_end`](#amplification_fixed_uniform_end) | Tells you by how much a compression force makes the bending at the ends of a column grow, when both ends are fixed and the sideways load is spread along the column. |
| [`amplification_fixed_uniform_mid`](#amplification_fixed_uniform_mid) | Tells you by how much a compression force makes the bending at mid-span of a column grow, when both ends are fixed and the sideways load is spread along the column. |
| [`amplification_fixed_point_load`](#amplification_fixed_point_load) | Tells you by how much a compression force makes the bending of a column grow, when both ends are fixed and one sideways load acts at mid-span. |
| [`deflection_amplification_uniform_load`](#deflection_amplification_uniform_load) | Tells you by how much a compression force makes the sideways deflection of a column grow, when the ends are pinned and the sideways load is spread along the column. |
| [`deflection_amplification_point_load`](#deflection_amplification_point_load) | Tells you by how much a compression force makes the sideways deflection of a column grow, when the ends are pinned and one sideways load acts at mid-span. |
| [`deflection_amplification_fixed_uniform_load`](#deflection_amplification_fixed_uniform_load) | Tells you by how much a compression force makes the sideways deflection of a column grow, when both ends are fixed and the sideways load is spread along the column. |
| [`deflection_amplification_fixed_point_load`](#deflection_amplification_fixed_point_load) | Tells you by how much a compression force makes the sideways deflection of a column grow, when both ends are fixed and one sideways load acts at mid-span. |
| [`ltb_moment`](#ltb_moment) | Tells you the bending moment at which a deep, narrow beam twists and falls sideways. |
| [`ltb_length`](#ltb_length) | Tells you how long a beam may span between side supports before a given moment makes it fall sideways. |
| [`ltb_moment_monosymmetric`](#ltb_moment_monosymmetric) | Tells you the bending moment at which a beam with unequal flanges twists and falls sideways. |
| [`plate_k_compression`](#plate_k_compression) | Tells you the buckling coefficient of a flat rectangular plate that is pushed along its length. |
| [`plate_k_biaxial`](#plate_k_biaxial) | Tells you the buckling coefficient of a flat plate that is pushed along its length and also pushed or pulled across its width. |
| [`plate_critical_stress`](#plate_critical_stress) | Tells you the stress at which a flat plate starts to buckle, when you know its coefficient, material, thickness and width. |
| [`plate_k_compression_clamped`](#plate_k_compression_clamped) | Tells you the buckling coefficient of a plate that is pressed on two opposite edges and clamped on its long sides, and the number of half waves. |
| [`plate_k_compression_free_edge`](#plate_k_compression_free_edge) | Tells you the buckling coefficient of a plate that is pressed on two opposite edges, held on one long side and free on the other. |
| [`torsional_load`](#torsional_load) | Tells you the force at which a thin open section, such as an angle or a channel, starts to twist along its length. |
| [`flexural_torsional_symmetric`](#flexural_torsional_symmetric) | Tells you the buckling force of a column that bends and twists together, when the section has one line of symmetry. |
| [`flexural_torsional_load`](#flexural_torsional_load) | Tells you the buckling force of a column that bends and twists together, when the section has no line of symmetry. |

Each example below imports one function and prints a result with `printf`. A test runs every example and compares its output with the page.

### `euler_load`

- **In plain words:** Tells you the force at which a long, thin, straight column starts to bend sideways. You need it when you check that a column is not too slim for its load.
- **Call:** `euler_load($e, $i, $l_eff)` and `euler_load_f32(...)`, after `use Math::RiceMath::Stability qw(euler_load);`. The `_f32` call has the same arguments. It rounds the inputs and the result to single precision (C `float`).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `e` | number | e.g. Pa | elastic modulus of the material, a stress | Finite, above 0. |
  | `i` | number | length to the power 4 | second moment of area of the cross-section | Finite, above 0. |
  | `l_eff` | number | length | effective length of the column | Finite, above 0. |

- **Result:** A number. The critical force, in the force unit that fits `e` and the lengths.
- **Errors:**
  - `Math::RiceMath::Stability::Error::InvalidInput`: `e`, `i` or `l_eff` is not finite or is 0 or less. Method `field` gives the first input that fails. Correct that input.
  - `Math::RiceMath::Stability::Error::NotFinite`: the result is too large for the type. Use smaller values.
- **Example:**

  ```perl
  use Math::RiceMath::Stability qw(euler_load);
  printf "euler_load: %.10g N\n", euler_load(200000.0, 1000000.0, 3000.0);
  ```

  ```text
  euler_load: 219324.5422 N
  ```
- **Method:** Euler's elastic buckling formula: pi squared times stiffness over effective length squared.

### `euler_stress`

- **In plain words:** Tells you the stress at which a column of a given slenderness starts to bend sideways. Use it when you know the slenderness and not the section.
- **Call:** `euler_stress($e, $slenderness)` and `euler_stress_f32(...)`, after `use Math::RiceMath::Stability qw(euler_stress);`. The `_f32` call has the same arguments. It rounds the inputs and the result to single precision (C `float`).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `e` | number | stress | elastic modulus | Finite, above 0. |
  | `slenderness` | number | no unit | effective length divided by radius of gyration | Finite, above 0. |

- **Result:** A number. The critical stress, in the unit of `e`.
- **Errors:**
  - `Math::RiceMath::Stability::Error::InvalidInput`: `e` or `slenderness` is not finite or is 0 or less. Method `field` gives the first input that fails. Correct that input.
  - `Math::RiceMath::Stability::Error::NotFinite`: the result is too large for the type. Use smaller values.
- **Example:**

  ```perl
  use Math::RiceMath::Stability qw(euler_stress);
  printf "euler_stress: %.10g N/mm^2\n", euler_stress(200000.0, 100.0);
  ```

  ```text
  euler_stress: 197.392088 N/mm^2
  ```
- **Method:** Euler stress: pi squared times `e` over slenderness squared.

### `euler_slenderness`

- **In plain words:** Tells you how slim a column may be before a given stress makes it bend sideways. It is the reverse of `euler_stress`.
- **Call:** `euler_slenderness($e, $stress)` and `euler_slenderness_f32(...)`, after `use Math::RiceMath::Stability qw(euler_slenderness);`. The `_f32` call has the same arguments. It rounds the inputs and the result to single precision (C `float`).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `e` | number | stress | elastic modulus | Finite, above 0. |
  | `stress` | number | see meaning | target stress, same unit as `e` | Finite, above 0. |

- **Result:** A number. The slenderness (no unit).
- **Errors:**
  - `Math::RiceMath::Stability::Error::InvalidInput`: `e` or `stress` is not finite or is 0 or less. Method `field` gives the first input that fails. Correct that input.
  - `Math::RiceMath::Stability::Error::NotFinite`: the result is too large for the type. Use smaller values.
- **Example:**

  ```perl
  use Math::RiceMath::Stability qw(euler_slenderness);
  printf "euler_slenderness: %.10g\n", euler_slenderness(200000.0, 150.0);
  ```

  ```text
  euler_slenderness: 114.7147442
  ```
- **Method:** Solves the Euler stress formula for the slenderness.

### `euler_load_foundation`

- **In plain words:** Tells you the force at which a column that rests on an elastic bed starts to bend, and how many half waves the bent shape has. The bed can be soil or a row of springs along the column.
- **Call:** `euler_load_foundation($e, $i, $l, $k_f)` and `euler_load_foundation_f32(...)`, after `use Math::RiceMath::Stability qw(euler_load_foundation);`. The `_f32` call has the same arguments. It rounds the inputs and the result to single precision (C `float`).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `e` | number | stress | elastic modulus | Finite, above 0. |
  | `i` | number | length to the power 4 | second moment of area | Finite, above 0. |
  | `l` | number | length | length of the column | Finite, above 0. |
  | `k_f` | number | force per length squared | stiffness of the bed | Finite, 0 or more. |

- **Result:** A hash reference. Key `k` is the critical force (force). Key `m` is the number of half waves (no unit).
- **Errors:**
  - `Math::RiceMath::Stability::Error::InvalidInput`: `e`, `i` or `l` is 0 or less; `k_f` is below 0; an input is not finite. Method `field` gives the first input that fails. Correct that input.
  - `Math::RiceMath::Stability::Error::NotFinite`: the result is too large for the type. Use smaller values.
- **Example:**

  ```perl
  use Math::RiceMath::Stability qw(euler_load_foundation);
  my $r = euler_load_foundation(200000.0, 1000000.0, 3000.0, 0.5);
  printf "euler_load_foundation: load=%.10g m=%.10g\n", $r->{k}, $r->{m};
  ```

  ```text
  euler_load_foundation: load=675269.8686 m=1
  ```
- **Method:** Tries whole numbers of half waves and takes the one with the lowest force.

### `stepped_column_factor`

- **In plain words:** Tells you by what factor you must multiply the force pattern of a column made of two segments of different stiffness to reach its buckling load. Use it for a column that has a thicker part and a thinner part.
- **Call:** `stepped_column_factor($e, $i1, $l1, $n1, $i2, $l2, $n2)` and `stepped_column_factor_f32(...)`, after `use Math::RiceMath::Stability qw(stepped_column_factor);`. The `_f32` call has the same arguments. It rounds the inputs and the result to single precision (C `float`).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `e` | number | stress | elastic modulus | Finite, above 0. |
  | `i1` | number | length to the power 4 | second moment of area of segment 1 | Finite, above 0. |
  | `l1` | number | length | length of segment 1 | Finite, above 0. |
  | `n1` | number | force | axial force in segment 1 | Finite, above 0. |
  | `i2` | number | length to the power 4 | second moment of area of segment 2 | Finite, above 0. |
  | `l2` | number | length | length of segment 2 | Finite, above 0. |
  | `n2` | number | force | axial force in segment 2 | Finite, above 0. |

- **Result:** A number. The factor (no unit). Multiply `n1` and `n2` by it to get the buckling forces.
- **Errors:**
  - `Math::RiceMath::Stability::Error::InvalidInput`: An input is 0 or less or is not finite. Method `field` gives the first input that fails. Correct that input.
  - `Math::RiceMath::Stability::Error::NotFinite`: the result is too large for the type. Use smaller values.
  - `Math::RiceMath::Stability::Error::NotConverged`: the root search ended before it found a result. Check the inputs; they may be extreme.
- **Example:**

  ```perl
  use Math::RiceMath::Stability qw(stepped_column_factor);
  printf "stepped_column_factor: %.10g\n", stepped_column_factor(200000.0, 1000000.0, 1500.0, 1000.0, 500000.0, 1500.0, 1000.0);
  ```

  ```text
  stepped_column_factor: 45.93850882
  ```
- **Method:** Finds the first root of the buckling condition of the two segments by a root search.

### `secant_max_stress`

- **In plain words:** Tells you the largest stress in a column when the load does not push exactly on the centre line. Use it to see how much a small offset adds to the stress.
- **Call:** `secant_max_stress($sigma, $e, $slenderness, $ecc)` and `secant_max_stress_f32(...)`, after `use Math::RiceMath::Stability qw(secant_max_stress);`. The `_f32` call has the same arguments. It rounds the inputs and the result to single precision (C `float`).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sigma` | number | stress | average stress, force over area | Finite, 0 or more, and below the Euler stress of the column. |
  | `e` | number | see meaning | elastic modulus, same unit | Finite, above 0. |
  | `slenderness` | number | no unit | effective length over radius of gyration | Finite, above 0. |
  | `ecc` | number | no unit | offset ratio, offset times distance to the edge over radius of gyration squared | Finite, 0 or more. |

- **Result:** A number. The largest stress, in the unit of `sigma`.
- **Errors:**
  - `Math::RiceMath::Stability::Error::InvalidInput`: `sigma` is below 0, or is at or above the Euler stress; `e` or `slenderness` is 0 or less; `ecc` is below 0; an input is not finite. Method `field` gives the first input that fails. Correct that input.
  - `Math::RiceMath::Stability::Error::NotFinite`: the result is too large for the type. Use smaller values.
- **Example:**

  ```perl
  use Math::RiceMath::Stability qw(secant_max_stress);
  printf "secant_max_stress: %.10g N/mm^2\n", secant_max_stress(100.0, 200000.0, 100.0, 0.2);
  ```

  ```text
  secant_max_stress: 145.7193843 N/mm^2
  ```
- **Method:** The secant formula of a column with pinned ends and an offset load.

### `secant_yield_stress`

- **In plain words:** Tells you the average stress at which an offset column first starts to yield (the material starts to deform for good). It is the reverse of `secant_max_stress`.
- **Call:** `secant_yield_stress($yield_stress, $e, $slenderness, $ecc)` and `secant_yield_stress_f32(...)`, after `use Math::RiceMath::Stability qw(secant_yield_stress);`. The `_f32` call has the same arguments. It rounds the inputs and the result to single precision (C `float`).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `yield_stress` | number | stress | yield stress of the material | Finite, above 0. |
  | `e` | number | see meaning | elastic modulus, same unit | Finite, above 0. |
  | `slenderness` | number | see meaning | no unit | Finite, above 0. |
  | `ecc` | number | no unit | offset ratio, as for `secant_max_stress` | Finite, above 0. |

- **Result:** A number. The average stress at first yield, in the unit of `yield_stress`.
- **Errors:**
  - `Math::RiceMath::Stability::Error::InvalidInput`: An input is not finite or is 0 or less. Method `field` gives the first input that fails. Correct that input.
  - `Math::RiceMath::Stability::Error::NotFinite`: the result is too large for the type. Use smaller values.
  - `Math::RiceMath::Stability::Error::NotConverged`: the root search ended before it found a result. Check the inputs; they may be extreme.
- **Example:**

  ```perl
  use Math::RiceMath::Stability qw(secant_yield_stress);
  printf "secant_yield_stress: %.10g N/mm^2\n", secant_yield_stress(250.0, 200000.0, 100.0, 0.2);
  ```

  ```text
  secant_yield_stress: 138.944935 N/mm^2
  ```
- **Method:** Searches by bisection for the stress at which the largest stress equals the yield stress.

### `secant_max_stress_unequal`

- **In plain words:** Tells you the largest stress in a column when the load is offset by different amounts at the two ends. Use it when the load does not push at the same distance from the centre line at both ends.
- **Call:** `secant_max_stress_unequal($sigma, $e, $slenderness, $ecc_a, $ecc_b)` and `secant_max_stress_unequal_f32(...)`, after `use Math::RiceMath::Stability qw(secant_max_stress_unequal);`. The `_f32` call has the same arguments. It rounds the inputs and the result to single precision (C `float`).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sigma` | number | stress | average stress, force over area | Finite, 0 or more, and below the Euler stress. |
  | `e` | number | stress | elastic modulus | Finite, above 0. |
  | `slenderness` | number | no unit | effective length over radius of gyration | Finite, above 0. |
  | `ecc_a` | number | no unit | offset ratio at end A | Finite; its size is at most `ecc_b`; it may be negative. |
  | `ecc_b` | number | no unit | offset ratio at end B | Finite, 0 or more. |

- **Result:** A number. The largest compressive stress, in the unit of `sigma`.
- **Errors:**
  - `Math::RiceMath::Stability::Error::InvalidInput`: `sigma` is below 0 or not below the Euler stress; `e` or `slenderness` is 0 or less; `ecc_b` is below 0; the size of `ecc_a` is above `ecc_b`; an input is not finite. Method `field` gives the first input that fails. Correct that input.
  - `Math::RiceMath::Stability::Error::NotFinite`: the result is too large for the type. Use smaller values.
- **Example:**

  ```perl
  use Math::RiceMath::Stability qw(secant_max_stress_unequal);
  printf "secant_max_stress_unequal: %.10g N/mm^2\n", secant_max_stress_unequal(100.0, 200000.0, 100.0, 0.1, 0.2);
  ```

  ```text
  secant_max_stress_unequal: 134.7374247 N/mm^2
  ```
- **Method:** The secant formula with a different offset at each end. It uses the plain secant formula when the two offsets are equal.

### `secant_yield_stress_unequal`

- **In plain words:** Tells you the average stress at which the largest stress of a column with different end offsets reaches the yield stress.
- **Call:** `secant_yield_stress_unequal($yield_stress, $e, $slenderness, $ecc_a, $ecc_b)` and `secant_yield_stress_unequal_f32(...)`, after `use Math::RiceMath::Stability qw(secant_yield_stress_unequal);`. The `_f32` call has the same arguments. It rounds the inputs and the result to single precision (C `float`).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `yield_stress` | number | stress | yield stress | Finite, above 0. |
  | `e` | number | stress | elastic modulus | Finite, above 0. |
  | `slenderness` | number | no unit | effective length over radius of gyration | Finite, above 0. |
  | `ecc_a` | number | no unit | offset ratio at end A | Finite; its size is at most `ecc_b`; it may be negative. |
  | `ecc_b` | number | no unit | offset ratio at end B | Finite, 0 or more. |

- **Result:** A number. The average stress at first yield, in the unit of `yield_stress`.
- **Errors:**
  - `Math::RiceMath::Stability::Error::InvalidInput`: `yield_stress`, `e` or `slenderness` is 0 or less; `ecc_b` is below 0; the size of `ecc_a` is above `ecc_b`; an input is not finite. Method `field` gives the first input that fails. Correct that input.
  - `Math::RiceMath::Stability::Error::NotFinite`: the result is too large for the type. Use smaller values.
  - `Math::RiceMath::Stability::Error::NotConverged`: the root search ended before it found a result. Check the inputs; they may be extreme.
- **Example:**

  ```perl
  use Math::RiceMath::Stability qw(secant_yield_stress_unequal);
  printf "secant_yield_stress_unequal: %.10g N/mm^2\n", secant_yield_stress_unequal(250.0, 200000.0, 100.0, 0.1, 0.2);
  ```

  ```text
  secant_yield_stress_unequal: 146.8688607 N/mm^2
  ```
- **Method:** Searches by bisection for the average stress at which the largest stress equals the yield stress.

### `johnson_transition`

- **In plain words:** Tells you the slenderness where two column rules meet. Below it the column fails by yielding. Above it the column bends sideways.
- **Call:** `johnson_transition($yield_stress, $e)` and `johnson_transition_f32(...)`, after `use Math::RiceMath::Stability qw(johnson_transition);`. The `_f32` call has the same arguments. It rounds the inputs and the result to single precision (C `float`).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `yield_stress` | number | stress | yield stress | Finite, above 0. |
  | `e` | number | see meaning | elastic modulus, same unit | Finite, above 0. |

- **Result:** A number. The transition slenderness (no unit).
- **Errors:**
  - `Math::RiceMath::Stability::Error::InvalidInput`: `yield_stress` or `e` is not finite or is 0 or less. Method `field` gives the first input that fails. Correct that input.
  - `Math::RiceMath::Stability::Error::NotFinite`: the result is too large for the type. Use smaller values.
- **Example:**

  ```perl
  use Math::RiceMath::Stability qw(johnson_transition);
  printf "johnson_transition: %.10g\n", johnson_transition(250.0, 200000.0);
  ```

  ```text
  johnson_transition: 125.6637061
  ```
- **Method:** Makes the parabola and the Euler curve meet with the same slope, and gives the slenderness at that point.

### `johnson_stress`

- **In plain words:** Tells you the failure stress of a column of a given slenderness, for short and long columns with one rule. Use it when a column may yield before it bends.
- **Call:** `johnson_stress($yield_stress, $e, $slenderness)` and `johnson_stress_f32(...)`, after `use Math::RiceMath::Stability qw(johnson_stress);`. The `_f32` call has the same arguments. It rounds the inputs and the result to single precision (C `float`).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `yield_stress` | number | stress | yield stress | Finite, above 0. |
  | `e` | number | see meaning | elastic modulus, same unit | Finite, above 0. |
  | `slenderness` | number | see meaning | no unit | Finite, 0 or more. |

- **Result:** A number. The stress, in the unit of `yield_stress`. A slenderness of 0 gives the yield stress.
- **Errors:**
  - `Math::RiceMath::Stability::Error::InvalidInput`: `yield_stress` or `e` is 0 or less; `slenderness` is below 0; an input is not finite. Method `field` gives the first input that fails. Correct that input.
  - `Math::RiceMath::Stability::Error::NotFinite`: the result is too large for the type. Use smaller values.
- **Example:**

  ```perl
  use Math::RiceMath::Stability qw(johnson_stress);
  printf "johnson_stress: %.10g N/mm^2\n", johnson_stress(250.0, 200000.0, 60.0);
  ```

  ```text
  johnson_stress: 221.5034171 N/mm^2
  ```
- **Method:** A parabola below the transition slenderness, and the Euler stress above it.

### `rankine_stress`

- **In plain words:** Tells you the failure stress of a column by a second rule. This rule blends yielding and sideways bending in one smooth curve.
- **Call:** `rankine_stress($yield_stress, $e, $slenderness)` and `rankine_stress_f32(...)`, after `use Math::RiceMath::Stability qw(rankine_stress);`. The `_f32` call has the same arguments. It rounds the inputs and the result to single precision (C `float`).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `yield_stress` | number | stress | yield stress | Finite, above 0. |
  | `e` | number | see meaning | elastic modulus, same unit | Finite, above 0. |
  | `slenderness` | number | see meaning | no unit | Finite, 0 or more. |

- **Result:** A number. The stress, in the unit of `yield_stress`. A slenderness of 0 gives the yield stress.
- **Errors:**
  - `Math::RiceMath::Stability::Error::InvalidInput`: `yield_stress` or `e` is 0 or less; `slenderness` is below 0; an input is not finite. Method `field` gives the first input that fails. Correct that input.
  - `Math::RiceMath::Stability::Error::NotFinite`: the result is too large for the type. Use smaller values.
- **Example:**

  ```perl
  use Math::RiceMath::Stability qw(rankine_stress);
  printf "rankine_stress: %.10g N/mm^2\n", rankine_stress(250.0, 200000.0, 100.0);
  ```

  ```text
  rankine_stress: 110.3015081 N/mm^2
  ```
- **Method:** Combines the yield stress and the Euler stress as the reverse of the sum of their reverses.

### `tangent_modulus`

- **In plain words:** Tells you how stiff a material is at a given stress, when its stress-strain curve bends. Steel and aluminium without a clear yield point behave like this.
- **Call:** `tangent_modulus($e, $sigma_02, $n, $sigma)` and `tangent_modulus_f32(...)`, after `use Math::RiceMath::Stability qw(tangent_modulus);`. The `_f32` call has the same arguments. It rounds the inputs and the result to single precision (C `float`).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `e` | number | stress | elastic modulus | Finite, above 0. |
  | `sigma_02` | number | stress | stress at 0.2 percent permanent strain | Finite, above 0. |
  | `n` | number | no unit | shape number of the curve | Finite, above 1. |
  | `sigma` | number | stress | stress at which you want the stiffness | Finite, 0 or more. |

- **Result:** A number. The tangent modulus, in the unit of `e`. At `sigma` = 0 it equals `e`.
- **Errors:**
  - `Math::RiceMath::Stability::Error::InvalidInput`: `e` or `sigma_02` is 0 or less; `n` is 1 or less; `sigma` is below 0; an input is not finite. Method `field` gives the first input that fails. Correct that input.
  - `Math::RiceMath::Stability::Error::NotFinite`: the result is too large for the type. Use smaller values.
- **Example:**

  ```perl
  use Math::RiceMath::Stability qw(tangent_modulus);
  printf "tangent_modulus: %.10g N/mm^2\n", tangent_modulus(200000.0, 250.0, 10.0, 200.0);
  ```

  ```text
  tangent_modulus: 63542.82416 N/mm^2
  ```
- **Method:** The tangent of a Ramberg-Osgood stress-strain curve.

### `tangent_modulus_stress`

- **In plain words:** Tells you the stress at which a column of a given slenderness starts to bend sideways, when the material stiffness falls as the stress grows.
- **Call:** `tangent_modulus_stress($e, $sigma_02, $n, $slenderness)` and `tangent_modulus_stress_f32(...)`, after `use Math::RiceMath::Stability qw(tangent_modulus_stress);`. The `_f32` call has the same arguments. It rounds the inputs and the result to single precision (C `float`).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `e` | number | stress | elastic modulus | Finite, above 0. |
  | `sigma_02` | number | stress | stress at 0.2 percent permanent strain | Finite, above 0. |
  | `n` | number | no unit | shape number of the curve | Finite, above 1. |
  | `slenderness` | number | no unit | effective length over radius of gyration | Finite, above 0. |

- **Result:** A number. The critical stress, in the unit of `e`.
- **Errors:**
  - `Math::RiceMath::Stability::Error::InvalidInput`: `e`, `sigma_02` or `slenderness` is 0 or less; `n` is 1 or less; an input is not finite. Method `field` gives the first input that fails. Correct that input.
  - `Math::RiceMath::Stability::Error::NotFinite`: the result is too large for the type. Use smaller values.
  - `Math::RiceMath::Stability::Error::NotConverged`: the root search ended before it found a result. Check the inputs; they may be extreme.
- **Example:**

  ```perl
  use Math::RiceMath::Stability qw(tangent_modulus_stress);
  printf "tangent_modulus_stress: %.10g N/mm^2\n", tangent_modulus_stress(200000.0, 250.0, 10.0, 60.0);
  ```

  ```text
  tangent_modulus_stress: 196.0729488 N/mm^2
  ```
- **Method:** Searches by bisection for the stress at which the Euler stress with the tangent modulus equals the stress.

### `k_braced`

- **In plain words:** Tells you how long a column behaves, as a share of its real length, when the frame cannot sway. Use the answer with `euler_load`.
- **Call:** `k_braced($ga, $gb)` and `k_braced_f32(...)`, after `use Math::RiceMath::Stability qw(k_braced);`. The `_f32` call has the same arguments. It rounds the inputs and the result to single precision (C `float`).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ga` | number | no unit | stiffness ratio at one end, the sum of column stiffness over the sum of beam stiffness | Finite, above 0. Tested from 0.000001 to 1000000. |
  | `gb` | number | see meaning | same ratio at the other end | Finite, above 0. |

- **Result:** A number. The effective length factor K (no unit).
- **Errors:**
  - `Math::RiceMath::Stability::Error::InvalidInput`: `ga` or `gb` is not finite or is 0 or less; or the result is not finite. Method `field` gives the first input that fails. Correct that input.
  - `Math::RiceMath::Stability::Error::NotConverged`: the root search ended before it found a result. Check the inputs; they may be extreme.
- **Example:**

  ```perl
  use Math::RiceMath::Stability qw(k_braced);
  printf "k_braced: %.10g\n", k_braced(1.0, 1.0);
  ```

  ```text
  k_braced: 0.7742650686
  ```
- **Method:** Solves the alignment chart equation for a frame that cannot sway, by a root search.

### `k_sway`

- **In plain words:** Tells you how long a column behaves, as a share of its real length, when the frame can sway. The answer is more than 1.
- **Call:** `k_sway($ga, $gb)` and `k_sway_f32(...)`, after `use Math::RiceMath::Stability qw(k_sway);`. The `_f32` call has the same arguments. It rounds the inputs and the result to single precision (C `float`).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ga` | number | no unit | stiffness ratio at one end | Finite, above 0. Tested from 0.000001 to 1000000. |
  | `gb` | number | see meaning | same ratio at the other end | Finite, above 0. |

- **Result:** A number. The effective length factor K (no unit), above 1.
- **Errors:**
  - `Math::RiceMath::Stability::Error::InvalidInput`: `ga` or `gb` is not finite or is 0 or less; or the result is not finite. Method `field` gives the first input that fails. Correct that input.
  - `Math::RiceMath::Stability::Error::NotConverged`: the root search ended before it found a result. Check the inputs; they may be extreme.
- **Example:**

  ```perl
  use Math::RiceMath::Stability qw(k_sway);
  printf "k_sway: %.10g\n", k_sway(1.0, 1.0);
  ```

  ```text
  k_sway: 1.317275103
  ```
- **Method:** Solves the alignment chart equation for a frame that can sway, by a root search.

### `g_for_k_braced`

- **In plain words:** Tells you what end stiffness ratio one end of a braced frame column needs to reach a target effective length factor. It is the reverse of `k_braced`.
- **Call:** `g_for_k_braced($k, $gb)` and `g_for_k_braced_f32(...)`, after `use Math::RiceMath::Stability qw(g_for_k_braced);`. The `_f32` call has the same arguments. It rounds the inputs and the result to single precision (C `float`).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `k` | number | no unit | target effective length factor | Finite, above 0.5 and below 1. |
  | `gb` | number | no unit | end stiffness ratio of the other end | Finite, above 0. |

- **Result:** A number. The end stiffness ratio of the first end (no unit).
- **Errors:**
  - `Math::RiceMath::Stability::Error::InvalidInput`: `k` is not above 0.5 and below 1; `gb` is 0 or less; an input is not finite; the target cannot be reached with this `gb`. Method `field` gives the first input that fails. Correct that input.
  - `Math::RiceMath::Stability::Error::NotFinite`: the result is too large for the type. Use smaller values.
- **Example:**

  ```perl
  use Math::RiceMath::Stability qw(g_for_k_braced);
  printf "g_for_k_braced: %.10g\n", g_for_k_braced(0.8, 1.0);
  ```

  ```text
  g_for_k_braced: 1.54403179
  ```
- **Method:** Solves the alignment equation of the braced frame for the stiffness ratio of one end.

### `g_for_k_sway`

- **In plain words:** Tells you what end stiffness ratio one end of a sway frame column needs to reach a target effective length factor. It is the reverse of `k_sway`.
- **Call:** `g_for_k_sway($k, $gb)` and `g_for_k_sway_f32(...)`, after `use Math::RiceMath::Stability qw(g_for_k_sway);`. The `_f32` call has the same arguments. It rounds the inputs and the result to single precision (C `float`).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `k` | number | no unit | target effective length factor | Finite, above 1. |
  | `gb` | number | no unit | end stiffness ratio of the other end | Finite, above 0. |

- **Result:** A number. The end stiffness ratio of the first end (no unit).
- **Errors:**
  - `Math::RiceMath::Stability::Error::InvalidInput`: `k` is not above 1; `gb` is 0 or less; an input is not finite; the target cannot be reached with this `gb`. Method `field` gives the first input that fails. Correct that input.
  - `Math::RiceMath::Stability::Error::NotFinite`: the result is too large for the type. Use smaller values.
- **Example:**

  ```perl
  use Math::RiceMath::Stability qw(g_for_k_sway);
  printf "g_for_k_sway: %.10g\n", g_for_k_sway(1.5, 1.0);
  ```

  ```text
  g_for_k_sway: 2.469126625
  ```
- **Method:** Solves the alignment equation of the sway frame for the stiffness ratio of one end.

### `stability_functions`

- **In plain words:** Tells you the two stiffness numbers of a beam that carries a compression force. They change the stiffness of a member in a frame analysis when it is loaded in compression.
- **Call:** `stability_functions($p)` and `stability_functions_f32(...)`, after `use Math::RiceMath::Stability qw(stability_functions);`. The `_f32` call has the same arguments. It rounds the inputs and the result to single precision (C `float`).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | number | no unit | compression force over the Euler force | Finite, 0 or more, and below 4. |

- **Result:** A hash reference. Key `k` is `s`, the first stability function. Key `m` is `c`, the second one (no unit).
- **Errors:**
  - `Math::RiceMath::Stability::Error::InvalidInput`: `p` is below 0, is 4 or more, or is not finite; or a result is not finite. Method `field` gives the first input that fails. Correct that input.
- **Example:**

  ```perl
  use Math::RiceMath::Stability qw(stability_functions);
  my $r = stability_functions(0.5);
  printf "stability_functions: s=%.10g\n", $r->{k};
  ```

  ```text
  stability_functions: s=3.294465474
  ```
- **Method:** Closed formulas with sine and cosine of the load ratio; a series avoids loss of digits for small arguments.

### `amplification_uniform_load`

- **In plain words:** Tells you by how much a compression force makes the bending of a column grow, when the sideways load is spread along the column.
- **Call:** `amplification_uniform_load($p)` and `amplification_uniform_load_f32(...)`, after `use Math::RiceMath::Stability qw(amplification_uniform_load);`. The `_f32` call has the same arguments. It rounds the inputs and the result to single precision (C `float`).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | number | no unit | compression force over the Euler force of the column | Finite, 0 or more, and below 1. |

- **Result:** A number. The factor by which the bending grows (no unit).
- **Errors:**
  - `Math::RiceMath::Stability::Error::InvalidInput`: `p` is below 0, is 1 or more, or is not finite. Method `field` gives the first input that fails. Correct that input.
  - `Math::RiceMath::Stability::Error::NotFinite`: the result is too large for the type. Use smaller values.
- **Example:**

  ```perl
  use Math::RiceMath::Stability qw(amplification_uniform_load);
  printf "amplification_uniform_load: %.10g\n", amplification_uniform_load(0.5);
  ```

  ```text
  amplification_uniform_load: 2.029944629
  ```
- **Method:** A closed formula from the beam-column equation for pinned ends.

### `amplification_point_load`

- **In plain words:** Tells you by how much a compression force makes the bending of a column grow, when one sideways load acts at mid-span.
- **Call:** `amplification_point_load($p)` and `amplification_point_load_f32(...)`, after `use Math::RiceMath::Stability qw(amplification_point_load);`. The `_f32` call has the same arguments. It rounds the inputs and the result to single precision (C `float`).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | number | no unit | compression force over the Euler force | Finite, 0 or more, and below 1. |

- **Result:** A number. The factor by which the bending grows (no unit).
- **Errors:**
  - `Math::RiceMath::Stability::Error::InvalidInput`: `p` is below 0, is 1 or more, or is not finite. Method `field` gives the first input that fails. Correct that input.
  - `Math::RiceMath::Stability::Error::NotFinite`: the result is too large for the type. Use smaller values.
- **Example:**

  ```perl
  use Math::RiceMath::Stability qw(amplification_point_load);
  printf "amplification_point_load: %.10g\n", amplification_point_load(0.5);
  ```

  ```text
  amplification_point_load: 1.816828127
  ```
- **Method:** A closed formula from the beam-column equation for pinned ends.

### `amplification_end_moments`

- **In plain words:** Tells you by how much a compression force makes the bending of a column grow, when moments act at the two ends.
- **Call:** `amplification_end_moments($p, $beta)` and `amplification_end_moments_f32(...)`, after `use Math::RiceMath::Stability qw(amplification_end_moments);`. The `_f32` call has the same arguments. It rounds the inputs and the result to single precision (C `float`).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | number | no unit | compression force over the Euler force | Finite, 0 or more, and below 1. |
  | `beta` | number | no unit | ratio of the two end moments | Finite, from -1 to 1. |

- **Result:** A number. The factor by which the bending grows (no unit).
- **Errors:**
  - `Math::RiceMath::Stability::Error::InvalidInput`: `p` is below 0, is 1 or more, or is not finite; `beta` is outside -1 to 1 or not finite. Method `field` gives the first input that fails. Correct that input.
  - `Math::RiceMath::Stability::Error::NotFinite`: the result is too large for the type. Use smaller values.
- **Example:**

  ```perl
  use Math::RiceMath::Stability qw(amplification_end_moments);
  printf "amplification_end_moments: %.10g\n", amplification_end_moments(0.5, 0.5);
  ```

  ```text
  amplification_end_moments: 1.712017584
  ```
- **Method:** A closed formula from the beam-column equation for pinned ends.

### `amplification_fixed_uniform_end`

- **In plain words:** Tells you by how much a compression force makes the bending at the ends of a column grow, when both ends are fixed and the sideways load is spread along the column.
- **Call:** `amplification_fixed_uniform_end($p)` and `amplification_fixed_uniform_end_f32(...)`, after `use Math::RiceMath::Stability qw(amplification_fixed_uniform_end);`. The `_f32` call has the same arguments. It rounds the inputs and the result to single precision (C `float`).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | number | no unit | compression force over the Euler force of the column | Finite, 0 or more, and below 4. |

- **Result:** A number. The factor by which the bending at the ends grows (no unit).
- **Errors:**
  - `Math::RiceMath::Stability::Error::InvalidInput`: `p` is below 0, is 4 or more, or is not finite. Method `field` gives the first input that fails. Correct that input.
  - `Math::RiceMath::Stability::Error::NotFinite`: the result is too large for the type. Use smaller values.
- **Example:**

  ```perl
  use Math::RiceMath::Stability qw(amplification_fixed_uniform_end);
  printf "amplification_fixed_uniform_end: %.10g\n", amplification_fixed_uniform_end(1.0);
  ```

  ```text
  amplification_fixed_uniform_end: 1.215854204
  ```
- **Method:** A closed formula from the beam-column equation.

### `amplification_fixed_uniform_mid`

- **In plain words:** Tells you by how much a compression force makes the bending at mid-span of a column grow, when both ends are fixed and the sideways load is spread along the column.
- **Call:** `amplification_fixed_uniform_mid($p)` and `amplification_fixed_uniform_mid_f32(...)`, after `use Math::RiceMath::Stability qw(amplification_fixed_uniform_mid);`. The `_f32` call has the same arguments. It rounds the inputs and the result to single precision (C `float`).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | number | no unit | compression force over the Euler force of the column | Finite, 0 or more, and below 4. |

- **Result:** A number. The factor by which the bending at mid-span grows (no unit).
- **Errors:**
  - `Math::RiceMath::Stability::Error::InvalidInput`: `p` is below 0, is 4 or more, or is not finite. Method `field` gives the first input that fails. Correct that input.
  - `Math::RiceMath::Stability::Error::NotFinite`: the result is too large for the type. Use smaller values.
- **Example:**

  ```perl
  use Math::RiceMath::Stability qw(amplification_fixed_uniform_mid);
  printf "amplification_fixed_uniform_mid: %.10g\n", amplification_fixed_uniform_mid(1.0);
  ```

  ```text
  amplification_fixed_uniform_mid: 1.388010227
  ```
- **Method:** A closed formula from the beam-column equation.

### `amplification_fixed_point_load`

- **In plain words:** Tells you by how much a compression force makes the bending of a column grow, when both ends are fixed and one sideways load acts at mid-span.
- **Call:** `amplification_fixed_point_load($p)` and `amplification_fixed_point_load_f32(...)`, after `use Math::RiceMath::Stability qw(amplification_fixed_point_load);`. The `_f32` call has the same arguments. It rounds the inputs and the result to single precision (C `float`).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | number | no unit | compression force over the Euler force of the column | Finite, 0 or more, and below 4. |

- **Result:** A number. The factor by which the bending grows (no unit).
- **Errors:**
  - `Math::RiceMath::Stability::Error::InvalidInput`: `p` is below 0, is 4 or more, or is not finite. Method `field` gives the first input that fails. Correct that input.
  - `Math::RiceMath::Stability::Error::NotFinite`: the result is too large for the type. Use smaller values.
- **Example:**

  ```perl
  use Math::RiceMath::Stability qw(amplification_fixed_point_load);
  printf "amplification_fixed_point_load: %.10g\n", amplification_fixed_point_load(1.0);
  ```

  ```text
  amplification_fixed_point_load: 1.273239545
  ```
- **Method:** A closed formula from the beam-column equation.

### `deflection_amplification_uniform_load`

- **In plain words:** Tells you by how much a compression force makes the sideways deflection of a column grow, when the ends are pinned and the sideways load is spread along the column.
- **Call:** `deflection_amplification_uniform_load($p)` and `deflection_amplification_uniform_load_f32(...)`, after `use Math::RiceMath::Stability qw(deflection_amplification_uniform_load);`. The `_f32` call has the same arguments. It rounds the inputs and the result to single precision (C `float`).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | number | no unit | compression force over the Euler force of the column | Finite, 0 or more, and below 1. |

- **Result:** A number. The factor by which the sideways deflection grows (no unit).
- **Errors:**
  - `Math::RiceMath::Stability::Error::InvalidInput`: `p` is below 0, is 1 or more, or is not finite. Method `field` gives the first input that fails. Correct that input.
  - `Math::RiceMath::Stability::Error::NotFinite`: the result is too large for the type. Use smaller values.
- **Example:**

  ```perl
  use Math::RiceMath::Stability qw(deflection_amplification_uniform_load);
  printf "deflection_amplification_uniform_load: %.10g\n", deflection_amplification_uniform_load(0.5);
  ```

  ```text
  deflection_amplification_uniform_load: 2.003620011
  ```
- **Method:** A closed formula from the beam-column equation.

### `deflection_amplification_point_load`

- **In plain words:** Tells you by how much a compression force makes the sideways deflection of a column grow, when the ends are pinned and one sideways load acts at mid-span.
- **Call:** `deflection_amplification_point_load($p)` and `deflection_amplification_point_load_f32(...)`, after `use Math::RiceMath::Stability qw(deflection_amplification_point_load);`. The `_f32` call has the same arguments. It rounds the inputs and the result to single precision (C `float`).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | number | no unit | compression force over the Euler force of the column | Finite, 0 or more, and below 1. |

- **Result:** A number. The factor by which the sideways deflection grows (no unit).
- **Errors:**
  - `Math::RiceMath::Stability::Error::InvalidInput`: `p` is below 0, is 1 or more, or is not finite. Method `field` gives the first input that fails. Correct that input.
  - `Math::RiceMath::Stability::Error::NotFinite`: the result is too large for the type. Use smaller values.
- **Example:**

  ```perl
  use Math::RiceMath::Stability qw(deflection_amplification_point_load);
  printf "deflection_amplification_point_load: %.10g\n", deflection_amplification_point_load(0.5);
  ```

  ```text
  deflection_amplification_point_load: 1.986287824
  ```
- **Method:** A closed formula from the beam-column equation.

### `deflection_amplification_fixed_uniform_load`

- **In plain words:** Tells you by how much a compression force makes the sideways deflection of a column grow, when both ends are fixed and the sideways load is spread along the column.
- **Call:** `deflection_amplification_fixed_uniform_load($p)` and `deflection_amplification_fixed_uniform_load_f32(...)`, after `use Math::RiceMath::Stability qw(deflection_amplification_fixed_uniform_load);`. The `_f32` call has the same arguments. It rounds the inputs and the result to single precision (C `float`).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | number | no unit | compression force over the Euler force of the column | Finite, 0 or more, and below 4. |

- **Result:** A number. The factor by which the sideways deflection grows (no unit).
- **Errors:**
  - `Math::RiceMath::Stability::Error::InvalidInput`: `p` is below 0, is 4 or more, or is not finite. Method `field` gives the first input that fails. Correct that input.
  - `Math::RiceMath::Stability::Error::NotFinite`: the result is too large for the type. Use smaller values.
- **Example:**

  ```perl
  use Math::RiceMath::Stability qw(deflection_amplification_fixed_uniform_load);
  printf "deflection_amplification_fixed_uniform_load: %.10g\n", deflection_amplification_fixed_uniform_load(1.0);
  ```

  ```text
  deflection_amplification_fixed_uniform_load: 1.328877796
  ```
- **Method:** A closed formula from the beam-column equation.

### `deflection_amplification_fixed_point_load`

- **In plain words:** Tells you by how much a compression force makes the sideways deflection of a column grow, when both ends are fixed and one sideways load acts at mid-span.
- **Call:** `deflection_amplification_fixed_point_load($p)` and `deflection_amplification_fixed_point_load_f32(...)`, after `use Math::RiceMath::Stability qw(deflection_amplification_fixed_point_load);`. The `_f32` call has the same arguments. It rounds the inputs and the result to single precision (C `float`).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | number | no unit | compression force over the Euler force of the column | Finite, 0 or more, and below 4. |

- **Result:** A number. The factor by which the sideways deflection grows (no unit).
- **Errors:**
  - `Math::RiceMath::Stability::Error::InvalidInput`: `p` is below 0, is 4 or more, or is not finite. Method `field` gives the first input that fails. Correct that input.
  - `Math::RiceMath::Stability::Error::NotFinite`: the result is too large for the type. Use smaller values.
- **Example:**

  ```perl
  use Math::RiceMath::Stability qw(deflection_amplification_fixed_point_load);
  printf "deflection_amplification_fixed_point_load: %.10g\n", deflection_amplification_fixed_point_load(1.0);
  ```

  ```text
  deflection_amplification_fixed_point_load: 1.328877796
  ```
- **Method:** A closed formula from the beam-column equation.

### `ltb_moment`

- **In plain words:** Tells you the bending moment at which a deep, narrow beam twists and falls sideways. You need it when a beam has no side support along its span.
- **Call:** `ltb_moment($e, $g, $iy, $j, $cw, $l, $k, $kw)` and `ltb_moment_f32(...)`, after `use Math::RiceMath::Stability qw(ltb_moment);`. The `_f32` call has the same arguments. It rounds the inputs and the result to single precision (C `float`).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `e` | number | stress | elastic modulus | Finite, above 0. |
  | `g` | number | stress | shear modulus | Finite, above 0. |
  | `iy` | number | length to the power 4 | second moment of area about the weak axis | Finite, above 0. |
  | `j` | number | length to the power 4 | torsion constant | Finite, above 0. |
  | `cw` | number | length to the power 6 | warping constant | Finite, 0 or more. |
  | `l` | number | length | span between side supports | Finite, above 0. |
  | `k` | number | no unit | effective length factor for sideways bending | Finite, above 0. |
  | `kw` | number | no unit | effective length factor for warping | Finite, above 0. |

- **Result:** A number. The critical moment (force times length).
- **Errors:**
  - `Math::RiceMath::Stability::Error::InvalidInput`: `cw` is below 0; any other input is 0 or less; an input is not finite. Method `field` gives the first input that fails. Correct that input.
  - `Math::RiceMath::Stability::Error::NotFinite`: the result is too large for the type. Use smaller values.
- **Example:**

  ```perl
  use Math::RiceMath::Stability qw(ltb_moment);
  printf "ltb_moment: %.10g N mm\n", ltb_moment(200000.0, 77000.0, 1000000.0, 10000.0, 1000000000.0, 3000.0, 1.0, 1.0);
  ```

  ```text
  ltb_moment: 14730348.01 N mm
  ```
- **Method:** The elastic formula for a beam with equal end moments, with one term for twisting and one for warping.

### `ltb_length`

- **In plain words:** Tells you how long a beam may span between side supports before a given moment makes it fall sideways. It is the reverse of `ltb_moment` with both factors at 1.
- **Call:** `ltb_length($e, $g, $iy, $j, $cw, $m)` and `ltb_length_f32(...)`, after `use Math::RiceMath::Stability qw(ltb_length);`. The `_f32` call has the same arguments. It rounds the inputs and the result to single precision (C `float`).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `e` | number | stress | elastic modulus | Finite, above 0. |
  | `g` | number | stress | shear modulus | Finite, above 0. |
  | `iy` | number | length to the power 4 | weak axis second moment of area | Finite, above 0. |
  | `j` | number | length to the power 4 | torsion constant | Finite, above 0. |
  | `cw` | number | length to the power 6 | warping constant | Finite, 0 or more. |
  | `m` | number | force times length | target moment | Finite, above 0. |

- **Result:** A number. The span (length).
- **Errors:**
  - `Math::RiceMath::Stability::Error::InvalidInput`: `cw` is below 0; any other input is 0 or less; an input is not finite. Method `field` gives the first input that fails. Correct that input.
  - `Math::RiceMath::Stability::Error::NotFinite`: the result is too large for the type. Use smaller values.
- **Example:**

  ```perl
  use Math::RiceMath::Stability qw(ltb_length);
  printf "ltb_length: %.10g mm\n", ltb_length(200000.0, 77000.0, 1000000.0, 10000.0, 1000000000.0, 10000000.0);
  ```

  ```text
  ltb_length: 4175.416181 mm
  ```
- **Method:** Solves the critical moment formula for the span.

### `ltb_moment_monosymmetric`

- **In plain words:** Tells you the bending moment at which a beam with unequal flanges twists and falls sideways. Use it when the section has one line of symmetry.
- **Call:** `ltb_moment_monosymmetric($e, $g, $iy, $j, $cw, $beta_x, $l)` and `ltb_moment_monosymmetric_f32(...)`, after `use Math::RiceMath::Stability qw(ltb_moment_monosymmetric);`. The `_f32` call has the same arguments. It rounds the inputs and the result to single precision (C `float`).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `e` | number | stress | elastic modulus | Finite, above 0. |
  | `g` | number | stress | shear modulus | Finite, above 0. |
  | `iy` | number | length to the power 4 | second moment of area about the weak axis | Finite, above 0. |
  | `j` | number | length to the power 4 | torsion constant | Finite, above 0. |
  | `cw` | number | length to the power 6 | warping constant | Finite, 0 or more. |
  | `beta_x` | number | length | asymmetry length of the section | Finite; it may be negative. A positive value puts the larger flange in compression. |
  | `l` | number | length | span between side supports | Finite, above 0. |

- **Result:** A number. The critical moment (force times length).
- **Errors:**
  - `Math::RiceMath::Stability::Error::InvalidInput`: `cw` is below 0; `e`, `g`, `iy`, `j` or `l` is 0 or less; an input is not finite. Method `field` gives the first input that fails. Correct that input.
  - `Math::RiceMath::Stability::Error::NotFinite`: the result is too large for the type. Use smaller values.
- **Example:**

  ```perl
  use Math::RiceMath::Stability qw(ltb_moment_monosymmetric);
  printf "ltb_moment_monosymmetric: %.10g N mm\n", ltb_moment_monosymmetric(200000.0, 77000.0, 1000000.0, 10000.0, 1000000000.0, 50.0, 3000.0);
  ```

  ```text
  ltb_moment_monosymmetric: 21200864.24 N mm
  ```
- **Method:** The elastic formula for a beam with one line of symmetry, with a term for the asymmetry of the section.

### `plate_k_compression`

- **In plain words:** Tells you the buckling coefficient of a flat rectangular plate that is pushed along its length. Use it before `plate_critical_stress`.
- **Call:** `plate_k_compression($alpha)` and `plate_k_compression_f32(...)`, after `use Math::RiceMath::Stability qw(plate_k_compression);`. The `_f32` call has the same arguments. It rounds the inputs and the result to single precision (C `float`).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `alpha` | number | no unit | length over width of the plate | Finite, above 0. Tested from 0.1 to 1000000. |

- **Result:** A hash reference. Key `k` is the buckling coefficient (no unit). Key `m` is the number of half waves, as a number (no unit).
- **Errors:**
  - `Math::RiceMath::Stability::Error::InvalidInput`: `alpha` is not finite or is 0 or less. Method `field` gives the first input that fails. Correct that input.
  - `Math::RiceMath::Stability::Error::NotFinite`: the result is too large for the type. Use smaller values.
- **Example:**

  ```perl
  use Math::RiceMath::Stability qw(plate_k_compression);
  my $r = plate_k_compression(2.4);
  printf "plate_k_compression: k=%.10g m=%.10g\n", $r->{k}, $r->{m};
  ```

  ```text
  plate_k_compression: k=4.134444444 m=2
  ```
- **Method:** Takes the lowest coefficient over the whole numbers of half waves, for a plate with simply supported edges.

### `plate_k_biaxial`

- **In plain words:** Tells you the buckling coefficient of a flat plate that is pushed along its length and also pushed or pulled across its width.
- **Call:** `plate_k_biaxial($alpha, $phi)` and `plate_k_biaxial_f32(...)`, after `use Math::RiceMath::Stability qw(plate_k_biaxial);`. The `_f32` call has the same arguments. It rounds the inputs and the result to single precision (C `float`).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `alpha` | number | no unit | length over width | Finite, above 0. Tested from 0.1 to 1000000. |
  | `phi` | number | no unit | cross stress over length stress | Finite, at most 2. A negative value means a pull. |

- **Result:** A hash reference. Key `k` is the buckling coefficient (no unit). Key `m` is the number of half waves, as a number (no unit).
- **Errors:**
  - `Math::RiceMath::Stability::Error::InvalidInput`: `alpha` is 0 or less; `phi` is above 2; an input is not finite. Method `field` gives the first input that fails. Correct that input.
  - `Math::RiceMath::Stability::Error::NotFinite`: the result is too large for the type. Use smaller values.
- **Example:**

  ```perl
  use Math::RiceMath::Stability qw(plate_k_biaxial);
  my $r = plate_k_biaxial(2.4, 0.5);
  printf "plate_k_biaxial: k=%.10g m=%.10g\n", $r->{k}, $r->{m};
  ```

  ```text
  plate_k_biaxial: k=2.044745132 m=1
  ```
- **Method:** Takes the lowest coefficient over the whole numbers of half waves, with the cross stress added.

### `plate_critical_stress`

- **In plain words:** Tells you the stress at which a flat plate starts to buckle, when you know its coefficient, material, thickness and width.
- **Call:** `plate_critical_stress($k, $e, $nu, $t, $b)` and `plate_critical_stress_f32(...)`, after `use Math::RiceMath::Stability qw(plate_critical_stress);`. The `_f32` call has the same arguments. It rounds the inputs and the result to single precision (C `float`).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `k` | number | no unit | buckling coefficient | Finite, above 0. |
  | `e` | number | stress | elastic modulus | Finite, above 0. |
  | `nu` | number | no unit | Poisson's ratio of the material, how much it gets thinner when you stretch it | Finite, above -1 and at most 0.5. |
  | `t` | number | length | plate thickness | Finite, above 0. |
  | `b` | number | length, same unit as `t` | plate width | Finite, above 0. |

- **Result:** A number. The critical stress, in the unit of `e`.
- **Errors:**
  - `Math::RiceMath::Stability::Error::InvalidInput`: `k`, `e`, `t` or `b` is 0 or less; `nu` is outside its range; an input is not finite. Method `field` gives the first input that fails. Correct that input.
  - `Math::RiceMath::Stability::Error::NotFinite`: the result is too large for the type. Use smaller values.
- **Example:**

  ```perl
  use Math::RiceMath::Stability qw(plate_critical_stress);
  printf "plate_critical_stress: %.10g N/mm^2\n", plate_critical_stress(4.0, 200000.0, 0.3, 10.0, 200.0);
  ```

  ```text
  plate_critical_stress: 1807.619854 N/mm^2
  ```
- **Method:** The classic plate buckling formula: `k` times a stiffness term times thickness over width, squared.

### `plate_k_compression_clamped`

- **In plain words:** Tells you the buckling coefficient of a plate that is pressed on two opposite edges and clamped on its long sides, and the number of half waves.
- **Call:** `plate_k_compression_clamped($alpha)` and `plate_k_compression_clamped_f32(...)`, after `use Math::RiceMath::Stability qw(plate_k_compression_clamped);`. The `_f32` call has the same arguments. It rounds the inputs and the result to single precision (C `float`).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `alpha` | number | no unit | plate length over plate width | Finite, above 0. |

- **Result:** A hash reference. Key `k` is the buckling coefficient (no unit). Key `m` is the number of half waves, as a number (no unit).
- **Errors:**
  - `Math::RiceMath::Stability::Error::InvalidInput`: `alpha` is 0 or less or is not finite. Method `field` gives the first input that fails. Correct that input.
  - `Math::RiceMath::Stability::Error::NotFinite`: the result is too large for the type. Use smaller values.
  - `Math::RiceMath::Stability::Error::NotConverged`: the root search ended before it found a result. Check the inputs; they may be extreme.
- **Example:**

  ```perl
  use Math::RiceMath::Stability qw(plate_k_compression_clamped);
  my $r = plate_k_compression_clamped(2.4);
  printf "plate_k_compression_clamped: k=%.10g m=%.10g\n", $r->{k}, $r->{m};
  ```

  ```text
  plate_k_compression_clamped: k=7.055214638 m=4
  ```
- **Method:** Solves the buckling equation of the clamped plate for each half-wave count and takes the lowest coefficient.

### `plate_k_compression_free_edge`

- **In plain words:** Tells you the buckling coefficient of a plate that is pressed on two opposite edges, held on one long side and free on the other.
- **Call:** `plate_k_compression_free_edge($alpha, $nu)` and `plate_k_compression_free_edge_f32(...)`, after `use Math::RiceMath::Stability qw(plate_k_compression_free_edge);`. The `_f32` call has the same arguments. It rounds the inputs and the result to single precision (C `float`).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `alpha` | number | no unit | plate length over plate width | Finite, above 0. |
  | `nu` | number | no unit | Poisson's ratio | Finite, 0 or more and at most 0.5. |

- **Result:** A number. The buckling coefficient `k` (no unit).
- **Errors:**
  - `Math::RiceMath::Stability::Error::InvalidInput`: `alpha` is 0 or less; `nu` is outside 0 to 0.5; an input is not finite. Method `field` gives the first input that fails. Correct that input.
  - `Math::RiceMath::Stability::Error::NotFinite`: the result is too large for the type. Use smaller values.
  - `Math::RiceMath::Stability::Error::NotConverged`: the root search ended before it found a result. Check the inputs; they may be extreme.
- **Example:**

  ```perl
  use Math::RiceMath::Stability qw(plate_k_compression_free_edge);
  printf "plate_k_compression_free_edge: %.10g\n", plate_k_compression_free_edge(2.4, 0.3);
  ```

  ```text
  plate_k_compression_free_edge: 0.5938289385
  ```
- **Method:** Finds the lowest root of the buckling equation of the plate with one free edge.

### `torsional_load`

- **In plain words:** Tells you the force at which a thin open section, such as an angle or a channel, starts to twist along its length.
- **Call:** `torsional_load($e, $g, $j, $cw, $l_z, $r0)` and `torsional_load_f32(...)`, after `use Math::RiceMath::Stability qw(torsional_load);`. The `_f32` call has the same arguments. It rounds the inputs and the result to single precision (C `float`).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `e` | number | stress | elastic modulus | Finite, above 0. |
  | `g` | number | stress | shear modulus | Finite, above 0. |
  | `j` | number | length to the power 4 | torsion constant | Finite, above 0. |
  | `cw` | number | length to the power 6 | warping constant | Finite, 0 or more. |
  | `l_z` | number | length | effective length for twisting | Finite, above 0. |
  | `r0` | number | length | polar radius of gyration about the shear centre | Finite, above 0. |

- **Result:** A number. The force at which twisting starts.
- **Errors:**
  - `Math::RiceMath::Stability::Error::InvalidInput`: `cw` is below 0; any other input is 0 or less; an input is not finite. Method `field` gives the first input that fails. Correct that input.
  - `Math::RiceMath::Stability::Error::NotFinite`: the result is too large for the type. Use smaller values.
- **Example:**

  ```perl
  use Math::RiceMath::Stability qw(torsional_load);
  printf "torsional_load: %.10g N\n", torsional_load(200000.0, 77000.0, 10000.0, 1000000000.0, 3000.0, 100.0);
  ```

  ```text
  torsional_load: 98932.45422 N
  ```
- **Method:** Adds the twist stiffness of the section and its warping stiffness, then divides by the polar radius squared.

### `flexural_torsional_symmetric`

- **In plain words:** Tells you the buckling force of a column that bends and twists together, when the section has one line of symmetry.
- **Call:** `flexural_torsional_symmetric($py, $pz, $h)` and `flexural_torsional_symmetric_f32(...)`, after `use Math::RiceMath::Stability qw(flexural_torsional_symmetric);`. The `_f32` call has the same arguments. It rounds the inputs and the result to single precision (C `float`).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `py` | number | force | Euler force for bending | Finite, above 0. |
  | `pz` | number | force | force for pure twisting | Finite, above 0. |
  | `h` | number | no unit | shape factor | Above 0 and at most 1. |

- **Result:** A number. The smaller force at which bending and twisting buckle together.
- **Errors:**
  - `Math::RiceMath::Stability::Error::InvalidInput`: `py`, `pz` or `h` is 0 or less; `h` is above 1; an input is not finite. Method `field` gives the first input that fails. Correct that input.
  - `Math::RiceMath::Stability::Error::NotFinite`: the result is too large for the type. Use smaller values.
- **Example:**

  ```perl
  use Math::RiceMath::Stability qw(flexural_torsional_symmetric);
  printf "flexural_torsional_symmetric: %.10g N\n", flexural_torsional_symmetric(1000.0, 800.0, 0.8);
  ```

  ```text
  flexural_torsional_symmetric: 609.6117968 N
  ```
- **Method:** Solves a quadratic equation and takes the smaller root.

### `flexural_torsional_load`

- **In plain words:** Tells you the buckling force of a column that bends and twists together, when the section has no line of symmetry.
- **Call:** `flexural_torsional_load($px, $py, $pz, $x0, $y0, $r0)` and `flexural_torsional_load_f32(...)`, after `use Math::RiceMath::Stability qw(flexural_torsional_load);`. The `_f32` call has the same arguments. It rounds the inputs and the result to single precision (C `float`).
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `px` | number | force | Euler force about the first axis | Finite, above 0. |
  | `py` | number | force | Euler force about the second axis | Finite, above 0. |
  | `pz` | number | force | force for pure twisting | Finite, above 0. |
  | `x0` | number | length | shear centre offset in the first direction | Finite; it may be negative. |
  | `y0` | number | length | shear centre offset in the second direction | Finite; it may be negative. |
  | `r0` | number | length | polar radius about the shear centre | Finite, above 0. Its square must be above `x0` squared plus `y0` squared. |

- **Result:** A number. The smallest force at which bending and twisting buckle together.
- **Errors:**
  - `Math::RiceMath::Stability::Error::InvalidInput`: A force or `r0` is 0 or less; an offset is not finite. Method `field` gives the first input that fails. Correct that input.
  - `Math::RiceMath::Stability::Error::NotFinite`: the result is too large for the type. Use smaller values.
  - `Math::RiceMath::Stability::Error::NotConverged`: the root search ended before it found a result. Check the inputs; they may be extreme.
- **Example:**

  ```perl
  use Math::RiceMath::Stability qw(flexural_torsional_load);
  printf "flexural_torsional_load: %.10g N\n", flexural_torsional_load(1000.0, 900.0, 800.0, 10.0, 5.0, 100.0);
  ```

  ```text
  flexural_torsional_load: 764.4207776 N
  ```
- **Method:** Finds the lowest root of the coupled cubic equation by a root search.

## Measured inputs

The [guide on numbers with an uncertainty](https://github.com/ricemath/ricemath-stability/blob/main/docs/guide/numbers-with-an-uncertainty.md) shows the plain call and the uncertain call side by side. The plain call does not change.

A function that has a plain call also takes measured inputs. Pass a record `{ value => ..., std_dev => ... }` in place of a number, in the same argument position. Numbers and records can be mixed. A plain number is exact and adds no uncertainty. The function name does not change.

Plain calls do not change: a call with numbers only returns the same number, with the same errors, as before. The module looks at the arguments for records only when it finds a value that is not a number.

```perl
use Math::RiceMath::Stability qw(euler_load);

# Plain call: a number.
my $plain = euler_load( 200000.0, 1000000.0, 3000.0 );

# Measured call: e and l_eff have a standard deviation, i is exact.
my $r = euler_load(
    { value => 200000.0, std_dev => 2000.0 },
    1000000.0,
    { value => 3000.0, std_dev => 15.0 },
);
printf "%.10g N, std_dev %.6g N\n", $r->{value}, $r->{std_dev};
```

```text
219324.5422 N, std_dev 3101.72 N
```

The result of a measured call is a hash reference with `value`, `std_dev` and `gradient` (one partial derivative for each input, in argument order), and the lists `warnings` and `unavailable`. A function with two results (for example `plate_k_compression`) gives `k` and `m`, each with `value`, `std_dev` and `gradient`.

The inputs are treated as independent: the module assumes that no input is correlated with another. If your inputs are correlated, use the `gradient` to combine the variances yourself: the variance of the result is the sum over all input pairs of `gradient[i] * gradient[j] * cov(i, j)`.

An error in `std_dev` (negative, infinite or not a number) names `std_dev`. A RiceMath Uncertain object is refused, because a conversion would lose its correlations. Pass records instead. When the interval of two standard deviations around an input leaves the valid range of that input, the call still returns the full result and reports `near_limit` with `carp`. Near a formula seam, an output that cannot be given has `undef` in place of its record and a reason in `unavailable`. A call with no available output dies.

## Errors

A call with the wrong number of arguments dies with a text message that names the expected arguments. A native failure dies with an object. Its class derives from `Math::RiceMath::Stability::Error`. Catch it with `eval`, save `$@` at once, and test `ref` before `->isa`:

```text
my $ok = eval { euler_load( 0, 1, 1 ); 1 };
if ( !$ok ) {
    my $error = $@;
    die $error if !ref $error || !$error->isa('Math::RiceMath::Stability::Error');
    print $error->kind_name, "\n";
}
```

Rethrow an exception that you do not know.

| Class (below `Math::RiceMath::Stability::Error::`) | Cause |
|---|---|
| `InvalidInput` | An input is not finite or is outside its limits. |
| `NotFinite` | The result is not finite in the chosen precision. |
| `NotConverged` | A root search did not converge. |
| `NullPointer` | The C layer got a null output pointer. |
| `Panic` | The C layer caught an internal panic. |
| `UnknownError` | The C layer gave an error kind that the module does not know. |
| `LibraryNotFound` | The shared library is missing. The message names both places that were tried. |

Fields (methods) of an exception object:

- `message`: the text. The object gives this text when you print it.
- `status`: the status code. It is `kind + 256 * (position + 1)` when a position is present, otherwise `kind`.
- `kind` and `kind_name`: the number and the name of the error kind, for example `invalid_input`.
- `field`: the name of the input that failed, for example `e`.
- `position`: the zero-based position of that argument, or `undef`.
- `reason`: the reason text of the C layer.
- `expected`, `found`, `index`, `expected_value`, `found_value`: details, or `undef` when the C layer gives none. `NotConverged` uses `found` for the number of steps.
- Each exception owns its details. A later call cannot change them.
- `LibraryNotFound` has a message and no status or detail fields.

## Number types

- A result is a Perl number. A pair function gives a hash reference with the keys `k` and `m`.
- A function without a suffix works in double precision (C `double`).
- A function with the suffix `_f32` rounds the inputs and the result to single precision (C `float`). It then widens the result to a Perl number.
- The two precisions can give different results.
- Use a Perl with double-precision or wider numbers to keep the double results.
- `$Math::RiceMath::Stability::VERSION` is the version of the Perl module.

## Accuracy

The library checks its results against an independent reference. The reference is mpmath, a Python library that works with 60 digits. For many rows, numpy and scipy give a second check.

- The [validation report](https://github.com/ricemath/ricemath-stability/blob/main/docs/validation-report.json) records 656 rows for `float64` (double precision) and 655 rows for `float32` (single precision).
- Of these rows, 72 and 76 check that the function gives an error for bad input.
- Each row has its own bound: the result may differ from the reference by `k * eps * scale`. Here `eps` is the smallest step between two numbers of the type, and `scale` is the size of the expected result.
- The largest error is 4709 times `eps * scale` for `float64` (function `secant_max_stress`) and 4991 times `eps * scale` for `float32` (function `secant_max_stress`).
- Near a critical load, a small change of an input can change the result a lot. The error then grows.
- The report is evidence for the tested cases. It is not a promise for every input.
- The Perl module calls the C library. The C library calls the Rust core in the chosen precision. The Perl module has no formulas of its own.

The batch functions are in the Rust library only.

Not in this language: euler_load_batch, euler_stress_batch, euler_slenderness_batch, batch_kernel, batch_force_scalar

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-stability/blob/main/CHANGELOG.md).

### Unreleased

- The Perl module `Math::RiceMath::Stability` is in this repository. It wraps the C library and has every function, for double and single precision. It is on CPAN as version 0.1.2: `cpanm Math::RiceMath::Stability` installs it. Or build it from a checkout, as the Install section shows.
- New plain-language pages explain each function, its inputs, its result and when it gives an error.

### 0.1.1 (Rust, 2026-12-08)

- The Rust crate `ricemath-stability` 0.1.1 has the same functions as 0.1.0. The Perl module has the version 0.1.1.

### 0.1.0 (Rust, 2026-12-08)

- First release of the Rust crate that the C library and the Perl module wrap. It has every function, for `f32` and `f64`.

## Help

To report a fault or to ask a question, open an issue on the [issues page](https://github.com/ricemath/ricemath-stability/issues).



## Technical notes

For maintainers of the Perl module.

- FFI::Platypus calls the shared C library. The module needs no Perl extension build and has no second copy of the formulas. FFI::Platypus is the only runtime dependency beyond the core modules of Perl. Each call owns its output storage and error detail. Native loading happens on the first calculation.
- Each function has the same arguments as the C function, without the output pointers and without the `detail` argument.
- `tools/gate.sh` runs these Perl steps: `perl -c` on the Perl files, `podchecker -warnings -warnings` on the modules, `perlcritic --profile perl/.perlcriticrc` at severity 3, `perltidy --profile=perl/.perltidyrc -st` compared with each source file, and `prove -I perl/lib -r perl/t` after it builds the C library. The tests use Test2::V0. The gate reports a skip when Test2::V0 or FFI::Platypus is missing. Optional lint tools report a skip when absent.
- A lint exception uses `## no critic (Policy::Name) -- reason`. It names one policy and gives the reason.
- `perl/t/20-docs.t` checks that the first Perl block of this page is `perl/examples/example.pl`, that each output line matches, that every exported name has a section, and that every example block of a function prints the text block that follows it.
- `perl/t/21-dist.t` copies the distribution into a temporary directory, runs `perl Makefile.PL`, `make distcheck` and `make dist`, and checks that the tarball has the example and the tests. It skips with a reason when `make` is absent.
- More detail on the C library: [docs/c-api.md](https://github.com/ricemath/ricemath-stability/blob/main/docs/c-api.md).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-stability/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-stability/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
