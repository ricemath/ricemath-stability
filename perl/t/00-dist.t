package main;

use 5.020;
use strict;
use warnings;

use Test2::V0;
use File::Find qw(find);
use File::Spec;
use FindBin qw($Bin);
use autodie qw(open close);

my $dist = File::Spec->catdir( $Bin,  '..' );
my $root = File::Spec->catdir( $dist, '..' );

# Given the dist, when inspected, then MANIFEST lists exactly its files.
open my $manifest, '<', File::Spec->catfile( $dist, 'MANIFEST' );
my @listed = <$manifest>;
chomp @listed;
@listed = map  { ( split /\s+/xms, $_ )[0] } @listed;
@listed = grep { !/\A(?:MY)?META[.](?:yml|json)\z/xms } @listed;
close $manifest;
my @actual;
find(
    {   no_chdir => 1,
        wanted   => sub {
            return if !-f $File::Find::name;
            return if $File::Find::name =~ m{/(?:MY)?META[.](?:yml|json)\z}xms;
            return if $File::Find::name =~ m{/(?:Makefile(?:[.]old)?|pm_to_blib)\z|/blib/}xms;
            push @actual, File::Spec->abs2rel( $File::Find::name, $dist );
        },
    },
    $dist
);
is( [ sort @listed ], [ sort @actual ], 'MANIFEST lists every distribution file exactly once' );
for my $file (@listed) {
    ok( -f File::Spec->catfile( $dist, $file ), "$file exists" );
}

# Given the module, when loaded, then its version matches the Cargo package.
require Math::RiceMath::Stability;
pass('module loads');
if ( -f File::Spec->catfile( $root, 'Cargo.toml' ) ) {
    open my $cargo, '<', File::Spec->catfile( $root, 'Cargo.toml' );
    my ($version) = map { /\Aversion \s* = \s* "([^"]+)"/xms ? $1 : () } <$cargo>;
    close $cargo;
    ok( defined $version, 'Cargo package version is present' );
    my $perl_version = $Math::RiceMath::Stability::VERSION;
    $perl_version =~ s/\Av//xms;
    is( $perl_version, $version, 'version matches Cargo.toml' );
}

done_testing;

1;
