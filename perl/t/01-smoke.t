package main;
use 5.020;
use strict;
use warnings;
use Test2::V0;
use File::Spec;
use File::Temp                qw(tempdir);
use autodie                   qw(open close);
use version                   ();
use Math::RiceMath::Stability ();

# Given a CPAN version, when checked, then it is strict and matches this release.
is( $Math::RiceMath::Stability::VERSION, 'v0.1.1', 'release version' );
ok( version::is_strict($Math::RiceMath::Stability::VERSION), 'strict version' );

# Given each platform, when names are selected, then native suffixes and order match.
for my $case (
    [ MSWin32 => [qw(ricemath_stability_capi.dll libricemath_stability_capi.dll)] ],
    [ darwin  => ['libricemath_stability_capi.dylib'] ],
    [ linux   => ['libricemath_stability_capi.so'] ],
    )
{
    is( [ Math::RiceMath::Stability::_library_names( $case->[0] ) ],
        $case->[1], "$case->[0] filenames" );
}

# Given a missing override, when resolved, then no fallback hides the typed failure.
{
    local $ENV{RICEMATH_STABILITY_LIB} = File::Spec->catfile( tempdir( CLEANUP => 1 ), 'absent' );
    my $error = dies { Math::RiceMath::Stability::FFI::library() };
    isa_ok( $error, ['Math::RiceMath::Stability::Error::LibraryNotFound'] );
    like( "$error", qr/RICEMATH_STABILITY_LIB.*absent/xms, 'override named' );
    like(
        "$error",
        qr{https://github.com/ricemath/ricemath-stability/releases}xms,
        'prebuilt archive help'
    );
}

# Given a native library, when called, then public functions obey core properties.
my $path;
my $found = eval { $path = Math::RiceMath::Stability::FFI::library(); 1 };
SKIP: {
    diag('No native library installed; live FFI checks skipped') if !$found;
    skip 'native library required', 3 if !$found;
    my $load = Math::RiceMath::Stability::euler_load( 200_000, 1, 100 );
    cmp_ok( $load, '>', 0, 'positive Euler load' );
    my $slenderness = Math::RiceMath::Stability::euler_slenderness( 200_000, $load );
    cmp_ok( abs( $slenderness - 100 ), '<', 1e-10, 'Euler inverse' );
    is( Math::RiceMath::Stability::amplification_point_load(0), 1, 'zero-load limit' );
}
done_testing;
1;
