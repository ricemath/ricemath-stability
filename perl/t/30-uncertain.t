package main;
use 5.020;
use strict;
use warnings;
use Test2::V0;
use FindBin                   qw($Bin);
use autodie                   qw(open close);
use Math::RiceMath::Stability ();

my $reference = "$Bin/../../tests/data/uncertain_reference.tsv";
plan skip_all => 'repository reference required' if !-f $reference;
my $euler = \&Math::RiceMath::Stability::euler_load;

# Given plain numbers, when a function runs, then the result is a plain number.
is( ref $euler->( 200000.0, 1000000.0, 3000.0 ), q{}, 'plain call returns a plain number' );

# Given the reference file, when each function runs with records, then value, std_dev and gradient match.
open my $in, '<', $reference;
my @rows = grep { !/^\#|^function\t/xms } <$in>;
close $in;
my $checked = 0;
for my $line (@rows) {
    chomp $line;
    my ( $name, $values, $devs, $corr, $grad, $sd ) = split /\t/xms, $line;
    next if $corr ne 'identity';
    my $fn   = Math::RiceMath::Stability->can($name) or next;
    my @v    = split /,/xms, $values;
    my @u    = split /,/xms, $devs;
    my @g    = split /,/xms, $grad;
    my @args = map { { value => $v[$_], std_dev => $u[$_] } } 0 .. $#v;
    my $r    = $fn->(@args);
    $r = $r->{k} if exists $r->{k};
    my $plain = $fn->(@v);
    $plain = $plain->{k} if ref $plain;
    is( $r->{value}, $plain, "$name nominal bits match the plain result" );
    my $within = sub { my ( $got, $want ) = @_; abs( $got - $want ) <= 1e-9 * ( abs $want || 1 ) };
    ok( $within->( $r->{std_dev}, $sd ), "$name std_dev" ) or diag "$r->{std_dev} vs $sd";
    ok( ( !grep { !$within->( $r->{gradient}[$_], $g[$_] ) } 0 .. $#g ), "$name gradient" );
    $checked++;
}
ok( $checked > 20, 'many reference rows checked' );

# Given exact inputs, when mixed with measured ones, then they add no variance.
my $exact = $euler->( 200000.0,                            8.0, 4.0 );
my $mixed = $euler->( { value => 200000.0, std_dev => 0 }, 8.0, { value => 4.0, std_dev => 0 } );
is( $mixed->{std_dev}, 0,      'all-exact inputs give zero deviation' );
is( $mixed->{value},   $exact, 'exact nominal' );

# Given bad records, when the call runs, then the error names the cause.
like( dies { $euler->( { value => 1, std_dev => -1 }, 8.0, 4.0 ) }, qr/std_dev/xms, 'bad std_dev' );
like( dies { $euler->( { value => 1, std_dev => 'nan' }, 8.0, 4.0 ) },
    qr/std_dev/xms, 'NaN std_dev' );
like( dies { $euler->( bless( {}, 'RiceMath::Uncertain' ), 8.0, 4.0 ) },
    qr/correlations/xms, 'Uncertain object refused' );
like( dies { $euler->( { value => 'x' },              8.0, 4.0 ) }, qr/record/xms, 'bad record' );
like( dies { $euler->( { value => -1, std_dev => 0 }, 8.0, 4.0 ) },
    qr/invalid_input/xms, 'core error keeps its reason' );

# Given a deviation that reaches its limit, when the call runs, then carp reports near_limit.
my @warned;
{
    local $SIG{__WARN__} = sub { push @warned, @_ };
    my $r = $euler->( { value => 200000.0, std_dev => 1e9 }, 8.0, 4.0 );
    is( $r->{warnings}[0]{input}, 'e', 'warning names the input' );
    ok( defined $r->{value}, 'full result stays available' );
}
like( "@warned", qr/near_limit:\ e/xms, 'carp reports near_limit' );

# Given a seam with an infinite slope, when a deviation sits on it, then the call raises the core error.
my $symmetric = \&Math::RiceMath::Stability::flexural_torsional_symmetric;
ok( dies { $symmetric->( 100.0, 100.0, { value => 1.0, std_dev => 0.01 } ) },
    'no available output raises an error' );

# Given a corner between two branches, when the call runs, then carp reports near_limit and the result stays.
my @corner;
{
    local $SIG{__WARN__} = sub { push @corner, @_ };
    my $moments = \&Math::RiceMath::Stability::amplification_end_moments;
    my $r       = $moments->(
        { value => 0.194013851784509, std_dev => 0.003 },
        { value => 0.2,               std_dev => 0.01 }
    );
    ok( defined $r->{value} && $r->{std_dev} > 0, 'corner result available' );
    is( $r->{warnings}[0]{input}, 'beta', 'corner warning names the input' );
    is( $r->{unavailable},        [],     'nothing unavailable' );
}
like( "@corner", qr/near_limit/xms, 'carp reports the corner' );

# Given float records, when the _f32 call runs, then the result is a record.
my $f32 = Math::RiceMath::Stability->can('euler_load_f32');
if ($f32) {
    my $r = $f32->( { value => 200000.0, std_dev => 1000.0 }, 8.0, 4.0 );
    ok( $r->{std_dev} > 0, 'f32 record call' );
}

# Given the documentation, then the plain text comes first and uncertainty has its own section.
open my $doc, '<', "$Bin/../../docs/perl.md";
my $text = do { local $/ = undef; <$doc> };
close $doc;
my ($intro) = $text =~ /\A(.*?)^\#\#\ Functions/xms;
unlike( $intro, qr/uncertain/xmsi, 'introduction does not mention uncertainty' );
like( $text, qr/^\#\#\ Measured\ inputs/xms,        'separate section' );
like( $text, qr/independent/xms,                    'independence statement' );
like( $text, qr/plain\ calls\ do\ not\ change/xmsi, 'plain calls unchanged statement' );
done_testing;
1;
