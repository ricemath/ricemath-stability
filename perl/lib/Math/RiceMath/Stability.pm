package Math::RiceMath::Stability;
use 5.020;
use strict;
use warnings;
use Exporter qw(import);
use Symbol   qw(qualify_to_ref);
use Math::RiceMath::Stability::FFI;
our $VERSION = '0.1.0';
our @EXPORT_OK;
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
);

for my $row (@table) {
    my ( $name, $c_name, @args ) = @{$row};
    my $pair = $name eq 'euler_load_foundation' || $name eq 'stability_functions';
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
Set C<RICEMATH_STABILITY_LIB> to select a library, otherwise the loader uses
C<target/release/libricemath_stability_capi.so> under the repository root
(C<.dylib> on macOS).

=head1 FUNCTIONS

=over

=item euler_load(e, i, l_eff)

=item euler_load_f32(e, i, l_eff)

Returns the scalar elastic result.

=item stepped_column_factor(e, i1, l1, n1, i2, l2, n2)

=item stepped_column_factor_f32(e, i1, l1, n1, i2, l2, n2)

Returns the scalar elastic result.

=item euler_load_foundation(e, i, l, k_f)

=item euler_load_foundation_f32(e, i, l, k_f)

Returns a hash reference with C output fields C<k> and C<m>.

=item euler_stress(e, slenderness)

=item euler_stress_f32(e, slenderness)

Returns the scalar elastic result.

=item euler_slenderness(e, stress)

=item euler_slenderness_f32(e, stress)

Returns the scalar elastic result.

=item secant_max_stress(sigma, e, slenderness, ecc)

=item secant_max_stress_f32(sigma, e, slenderness, ecc)

Returns the scalar elastic result.

=item secant_yield_stress(yield_stress, e, slenderness, ecc)

=item secant_yield_stress_f32(yield_stress, e, slenderness, ecc)

Returns the scalar elastic result.

=item secant_max_stress_unequal(sigma, e, slenderness, ecc_a, ecc_b)

=item secant_max_stress_unequal_f32(sigma, e, slenderness, ecc_a, ecc_b)

Returns the scalar elastic result.

=item secant_yield_stress_unequal(yield_stress, e, slenderness, ecc_a, ecc_b)

=item secant_yield_stress_unequal_f32(yield_stress, e, slenderness, ecc_a, ecc_b)

Returns the scalar elastic result.

=item k_braced(ga, gb)

=item k_braced_f32(ga, gb)

Returns the scalar elastic result.

=item k_sway(ga, gb)

=item k_sway_f32(ga, gb)

Returns the scalar elastic result.

=item g_for_k_braced(k, gb)

=item g_for_k_braced_f32(k, gb)

Returns the scalar elastic result.

=item g_for_k_sway(k, gb)

=item g_for_k_sway_f32(k, gb)

Returns the scalar elastic result.

=item stability_functions(p)

=item stability_functions_f32(p)

Returns a hash reference with C output fields C<k> and C<m>.

=item amplification_uniform_load(p)

=item amplification_uniform_load_f32(p)

Returns the scalar elastic result.

=item amplification_point_load(p)

=item amplification_point_load_f32(p)

Returns the scalar elastic result.

=item amplification_end_moments(p, beta)

=item amplification_end_moments_f32(p, beta)

Returns the scalar elastic result.

=item amplification_fixed_uniform_end(p)

=item amplification_fixed_uniform_end_f32(p)

Returns the scalar elastic result.

=item amplification_fixed_uniform_mid(p)

=item amplification_fixed_uniform_mid_f32(p)

Returns the scalar elastic result.

=item amplification_fixed_point_load(p)

=item amplification_fixed_point_load_f32(p)

Returns the scalar elastic result.

=item deflection_amplification_uniform_load(p)

=item deflection_amplification_uniform_load_f32(p)

Returns the scalar elastic result.

=item deflection_amplification_point_load(p)

=item deflection_amplification_point_load_f32(p)

Returns the scalar elastic result.

=item deflection_amplification_fixed_uniform_load(p)

=item deflection_amplification_fixed_uniform_load_f32(p)

Returns the scalar elastic result.

=item deflection_amplification_fixed_point_load(p)

=item deflection_amplification_fixed_point_load_f32(p)

Returns the scalar elastic result.

=back

=head1 ERRORS

Failures throw L<Math::RiceMath::Stability::Error> subclasses. Each exception
owns the C detail, including status, kind, kind_name, field, reason, position
and numeric fields marked by the detail mask. Missing libraries throw
C<Math::RiceMath::Stability::Error::LibraryNotFound> with both search locations.

=head1 LICENSE

Copyright Kevin J. Rice. Licensed under MIT OR Apache-2.0.

=cut
