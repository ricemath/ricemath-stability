package main;
use 5.020;
use strict;
use warnings;
use Test2::V0;
use FindBin qw($Bin);
use lib "$Bin/lib";
use Replay ();

my ( $rows,  $end )         = Replay::load_rows();
my ( $count, $differences ) = ( 0, 0 );
my %seen;

# Given native results, when every row is replayed, then bits, status and field match.
for my $row ( @{$rows} ) {
    my $difference = Replay::compare_case($row);
    if ( defined $difference ) {
        note($difference) if $differences < 10;
        $differences++;
    }
    $seen{ $row->{precision} }{ $row->{name} }++;
    $count++;
}
note("Replayed $count R lines; $differences differences; END $end");
is( $differences, 0, 'every fixture row has equal bits, status and detail field' );

# Given the complete file, when counted, then END and both precisions cover every function.
is( $count, $end, 'R count equals END' );
for my $precision (qw(f64 f32)) {
    for my $name ( Replay::function_names() ) {
        ok( $seen{$precision}{$name}, "$precision $name has a fixture row" );
    }
}

# Given no results variable, when loaded, then the failure names the variable.
{
    local $ENV{RICEMATH_STABILITY_RESULTS} = undef;
    delete $ENV{RICEMATH_STABILITY_RESULTS};
    like(
        dies { Replay::load_rows() },
        qr/RICEMATH_STABILITY_RESULTS/xms,
        'missing results variable is a named failure'
    );
}

done_testing;
1;
