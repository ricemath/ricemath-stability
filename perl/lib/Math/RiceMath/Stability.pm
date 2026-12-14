package Math::RiceMath::Stability;
use 5.020;
use strict;
use warnings;
use Exporter       qw(import);
use Symbol         qw(qualify_to_ref);
use File::Basename ();
use File::Spec;
use Math::RiceMath::Stability::FFI;
our $VERSION = 'v0.1.1';
our @EXPORT_OK;

# Discovery is lazy: importing the module does not require a native library.
sub library_names {
    my ($platform) = @_;
    return qw(ricemath_stability_capi.dll libricemath_stability_capi.dll)
        if $platform eq 'MSWin32';
    return ('libricemath_stability_capi.dylib') if $platform eq 'darwin';
    return ('libricemath_stability_capi.so');
}

sub first_library {
    my ( $names, $directories ) = @_;
    for my $directory ( @{$directories} ) {
        next if !defined $directory || ref $directory || !length $directory;
        for my $name ( @{$names} ) {
            my $path = File::Spec->catfile( $directory, $name );
            return $path if -f $path;
        }
    }
    return;
}

sub alien_library {
    my @paths;
    my $loaded = eval { require Alien::RiceMath; @paths = Alien::RiceMath->dynamic_libs(); 1 };
    return if !$loaded;
    return ( grep { defined && !ref && -f } @paths )[0];
}

sub system_library {
    my ($platform) = @_;
    my @paths;
    my $loaded = eval {
        require FFI::CheckLib;
        @paths = FFI::CheckLib::find_lib( lib => 'ricemath_stability_capi' );
        1;
    };
    @paths = () if !$loaded;
    my ($found) = grep { defined && !ref && -f } @paths;
    return $found if defined $found;
    my $variable
        = $platform eq 'MSWin32' ? 'PATH'
        : $platform eq 'darwin'  ? 'DYLD_LIBRARY_PATH'
        :                          'LD_LIBRARY_PATH';
    my $separator   = $platform eq 'MSWin32' ? qr/;/xms : qr/:/xms;
    my @directories = split $separator, $ENV{$variable} // q{};
    push @directories, qw(/usr/local/lib /usr/lib /opt/homebrew/lib);
    return first_library( [ library_names($platform) ], \@directories );
}

sub library_missing {
    my ($override) = @_;
    my $names      = join q{, }, library_names($^O);
    return Math::RiceMath::Stability::Error::LibraryNotFound->throw(
        {   message => "Library not found: RICEMATH_STABILITY_LIB ($override); $names; "
                . 'https://github.com/ricemath/ricemath-stability/releases'
        }
    );
}

sub library {
    my $override = $ENV{RICEMATH_STABILITY_LIB};
    if ( defined $override && length $override ) {
        return $override if -f $override;
        return library_missing($override);
    }
    my $alien = alien_library();
    return $alien if defined $alien;
    my @names  = library_names($^O);
    my @shares = map { File::Spec->catdir( $_, qw(auto share dist Math-RiceMath-Stability) ) }
        grep { !ref } @INC;
    my $share = first_library( \@names, \@shares );
    return $share if defined $share;
    my $system = system_library($^O);
    return $system if defined $system;
    my $root = File::Spec->rel2abs(
        File::Spec->catdir( File::Basename::dirname(__FILE__), qw(.. .. .. ..) ) );
    my $repo = first_library( \@names, [ File::Spec->catdir( $root, qw(target release) ) ] );
    return $repo if defined $repo;
    return library_missing('unset');
}

my @table = (
    [qw(euler_load rm_stability_euler_load e i l_eff)],
    [qw(stepped_column_factor rm_stability_stepped_column_factor e i1 l1 n1 i2 l2 n2)],
    [qw(euler_load_foundation rm_stability_euler_load_foundation e i l k_f)],
    [qw(euler_stress rm_stability_euler_stress e slenderness)],
    [qw(euler_slenderness rm_stability_euler_slenderness e stress)],
    [qw(secant_max_stress rm_stability_secant_max_stress sigma e slenderness ecc)],
    [qw(secant_yield_stress rm_stability_secant_yield_stress yield_stress e slenderness ecc)],
    [   qw(secant_max_stress_unequal rm_stability_secant_max_stress_unequal sigma e slenderness ecc_a ecc_b)
    ],
    [   qw(secant_yield_stress_unequal rm_stability_secant_yield_stress_unequal yield_stress e slenderness ecc_a ecc_b)
    ],
    [qw(k_braced rm_stability_k_braced ga gb)],
    [qw(k_sway rm_stability_k_sway ga gb)],
    [qw(g_for_k_braced rm_stability_g_for_k_braced k gb)],
    [qw(g_for_k_sway rm_stability_g_for_k_sway k gb)],
    [qw(stability_functions rm_stability_stability_functions p)],
    [qw(amplification_uniform_load rm_stability_amplification_uniform_load p)],
    [qw(amplification_point_load rm_stability_amplification_point_load p)],
    [qw(amplification_end_moments rm_stability_amplification_end_moments p beta)],
    [qw(amplification_fixed_uniform_end rm_stability_amplification_fixed_uniform_end p)],
    [qw(amplification_fixed_uniform_mid rm_stability_amplification_fixed_uniform_mid p)],
    [qw(amplification_fixed_point_load rm_stability_amplification_fixed_point_load p)],
    [   qw(deflection_amplification_uniform_load rm_stability_deflection_amplification_uniform_load p)
    ],
    [qw(deflection_amplification_point_load rm_stability_deflection_amplification_point_load p)],
    [   qw(deflection_amplification_fixed_uniform_load rm_stability_deflection_amplification_fixed_uniform_load p)
    ],
    [   qw(deflection_amplification_fixed_point_load rm_stability_deflection_amplification_fixed_point_load p)
    ],
    [qw(johnson_transition rm_stability_johnson_transition yield_stress e)],
    [qw(johnson_stress rm_stability_johnson_stress yield_stress e slenderness)],
    [qw(rankine_stress rm_stability_rankine_stress yield_stress e slenderness)],
    [qw(tangent_modulus rm_stability_tangent_modulus e sigma_02 n sigma)],
    [qw(tangent_modulus_stress rm_stability_tangent_modulus_stress e sigma_02 n slenderness)],
    [qw(ltb_moment rm_stability_ltb_moment e g iy j cw l k kw)],
    [qw(ltb_length rm_stability_ltb_length e g iy j cw m)],
    [qw(ltb_moment_monosymmetric rm_stability_ltb_moment_monosymmetric e g iy j cw beta_x l)],
    [qw(plate_k_compression rm_stability_plate_k_compression alpha)],
    [qw(plate_k_biaxial rm_stability_plate_k_biaxial alpha phi)],
    [qw(plate_critical_stress rm_stability_plate_critical_stress k e nu t b)],
    [qw(plate_k_compression_clamped rm_stability_plate_k_compression_clamped alpha)],
    [qw(plate_k_compression_free_edge rm_stability_plate_k_compression_free_edge alpha nu)],
    [qw(torsional_load rm_stability_torsional_load e g j cw l_z r0)],
    [qw(flexural_torsional_symmetric rm_stability_flexural_torsional_symmetric py pz h)],
    [qw(flexural_torsional_load rm_stability_flexural_torsional_load px py pz x0 y0 r0)],
);

for my $row (@table) {
    my ( $name, $c_name, @args ) = @{$row};
    my $pair
        = $name eq 'euler_load_foundation'
        || $name eq 'stability_functions'
        || $name eq 'plate_k_compression'
        || $name eq 'plate_k_biaxial'
        || $name eq 'plate_k_compression_clamped';
    for my $suffix ( q{}, '_f32' ) {
        my $public = $name . $suffix;
        push @EXPORT_OK, $public;
        *{ qualify_to_ref( $public, __PACKAGE__ ) } = sub {
            state $call = Math::RiceMath::Stability::FFI::binding( $c_name . $suffix,
                \@args, $pair, $suffix ? 'float' : 'double' );
            return $call->(@_);
        };
    }
}
1;
__END__
=head1 NAME

Math::RiceMath::Stability - Elastic stability through the RiceMath C library

=head1 SYNOPSIS

    use Math::RiceMath::Stability qw(euler_load);
    my $load = euler_load(200000, 1, 100);

=head1 DESCRIPTION

Unit-neutral elastic mechanics through FFI::Platypus. No default exports.
Functions use double precision; C<_f32> twins round inputs and results to float.
Use consistent units and radians. Names and argument order match the Rust API.
Set C<RICEMATH_STABILITY_LIB> to select a native library file.
A missing explicit path raises C<LibraryNotFound> immediately.
Otherwise, search Alien::RiceMath, installed distribution share directories,
FFI::CheckLib, platform library paths and standard library directories, in order.
The last search checks C<target/release> under the repository root.
Linux uses C<.so>. macOS uses C<.dylib>. Windows uses C<.dll>.
Alien::RiceMath and FFI::CheckLib are optional.
Get prebuilt C archives from
L<https://github.com/ricemath/ricemath-stability/releases>.

=head1 FUNCTIONS

Scalar functions return a number. C<euler_load_foundation>,
C<stability_functions>, C<plate_k_compression>, C<plate_k_biaxial> and
C<plate_k_compression_clamped> return a hash reference with C output fields
C<k> and C<m>. Plate C<m> is the half-wave count in the selected precision.

=over

=item euler_load(e, i, l_eff), euler_load_f32(e, i, l_eff)

=item stepped_column_factor(e, i1, l1, n1, i2, l2, n2), stepped_column_factor_f32(e, i1, l1, n1, i2, l2, n2)

=item euler_load_foundation(e, i, l, k_f), euler_load_foundation_f32(e, i, l, k_f)

=item euler_stress(e, slenderness), euler_stress_f32(e, slenderness)

=item euler_slenderness(e, stress), euler_slenderness_f32(e, stress)

=item secant_max_stress(sigma, e, slenderness, ecc), secant_max_stress_f32(sigma, e, slenderness, ecc)

=item secant_yield_stress(yield_stress, e, slenderness, ecc), secant_yield_stress_f32(yield_stress, e, slenderness, ecc)

=item secant_max_stress_unequal(sigma, e, slenderness, ecc_a, ecc_b), secant_max_stress_unequal_f32(sigma, e, slenderness, ecc_a, ecc_b)

=item secant_yield_stress_unequal(yield_stress, e, slenderness, ecc_a, ecc_b), secant_yield_stress_unequal_f32(yield_stress, e, slenderness, ecc_a, ecc_b)

=item k_braced(ga, gb), k_braced_f32(ga, gb)

=item k_sway(ga, gb), k_sway_f32(ga, gb)

=item g_for_k_braced(k, gb), g_for_k_braced_f32(k, gb)

=item g_for_k_sway(k, gb), g_for_k_sway_f32(k, gb)

=item stability_functions(p), stability_functions_f32(p)

=item amplification_uniform_load(p), amplification_uniform_load_f32(p)

=item amplification_point_load(p), amplification_point_load_f32(p)

=item amplification_end_moments(p, beta), amplification_end_moments_f32(p, beta)

=item amplification_fixed_uniform_end(p), amplification_fixed_uniform_end_f32(p)

=item amplification_fixed_uniform_mid(p), amplification_fixed_uniform_mid_f32(p)

=item amplification_fixed_point_load(p), amplification_fixed_point_load_f32(p)

=item deflection_amplification_uniform_load(p), deflection_amplification_uniform_load_f32(p)

=item deflection_amplification_point_load(p), deflection_amplification_point_load_f32(p)

=item deflection_amplification_fixed_uniform_load(p), deflection_amplification_fixed_uniform_load_f32(p)

=item deflection_amplification_fixed_point_load(p), deflection_amplification_fixed_point_load_f32(p)

=item johnson_transition(yield_stress, e), johnson_transition_f32(yield_stress, e)

=item johnson_stress(yield_stress, e, slenderness), johnson_stress_f32(yield_stress, e, slenderness)

=item rankine_stress(yield_stress, e, slenderness), rankine_stress_f32(yield_stress, e, slenderness)

=item tangent_modulus(e, sigma_02, n, sigma), tangent_modulus_f32(e, sigma_02, n, sigma)

=item tangent_modulus_stress(e, sigma_02, n, slenderness), tangent_modulus_stress_f32(e, sigma_02, n, slenderness)

=item ltb_moment(e, g, iy, j, cw, l, k, kw), ltb_moment_f32(e, g, iy, j, cw, l, k, kw)

=item ltb_length(e, g, iy, j, cw, m), ltb_length_f32(e, g, iy, j, cw, m)

=item ltb_moment_monosymmetric(e, g, iy, j, cw, beta_x, l), ltb_moment_monosymmetric_f32(e, g, iy, j, cw, beta_x, l)

=item plate_k_compression(alpha), plate_k_compression_f32(alpha)

=item plate_k_biaxial(alpha, phi), plate_k_biaxial_f32(alpha, phi)

=item plate_critical_stress(k, e, nu, t, b), plate_critical_stress_f32(k, e, nu, t, b)

=item plate_k_compression_clamped(alpha), plate_k_compression_clamped_f32(alpha)

=item plate_k_compression_free_edge(alpha, nu), plate_k_compression_free_edge_f32(alpha, nu)

=item torsional_load(e, g, j, cw, l_z, r0), torsional_load_f32(e, g, j, cw, l_z, r0)

=item flexural_torsional_symmetric(py, pz, h), flexural_torsional_symmetric_f32(py, pz, h)

=item flexural_torsional_load(px, py, pz, x0, y0, r0), flexural_torsional_load_f32(px, py, pz, x0, y0, r0)

=back

=head1 ERRORS

Failures throw L<Math::RiceMath::Stability::Error> subclasses. Each exception
owns the C detail, including status, kind, kind_name, field, reason, position
and numeric fields marked by the detail mask. Missing libraries throw
C<Math::RiceMath::Stability::Error::LibraryNotFound> with the platform filename and installation help.

=head1 LICENSE

Copyright Kevin J. Rice. Licensed under MIT OR Apache-2.0.

=cut
