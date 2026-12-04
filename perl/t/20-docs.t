package main;

use 5.020;
use strict;
use warnings;

use Test2::V0;
use File::Spec;
use FindBin                   qw($Bin);
use autodie                   qw(open close);
use Math::RiceMath::Stability ();

sub contents {
    my ($path) = @_;
    open my $file, '<', $path;
    my $text = do { local $/ = undef; <$file> };
    close $file;
    return $text;
}

my $dist   = File::Spec->rel2abs( File::Spec->catdir( $Bin, '..' ) );
my $root   = File::Spec->catdir( $dist, '..' );
my $doc    = contents( File::Spec->catfile( $root, 'docs', 'perl.md' ) );
my $script = File::Spec->catfile( $dist, 'examples', 'example.pl' );

# Given the document, when checked, then its Perl block is the executable example.
my ($source) = $doc =~ /^```perl\n(.*?)^```/xmsg;
is( $source, contents($script), 'document Perl block equals example.pl' );

# Given the example, when run, then each documented output line matches.
open my $child, '-|', $^X, '-I' . File::Spec->catdir( $dist, 'lib' ), $script;
my $output = do { local $/ = undef; <$child> };
close $child;
is( $?, 0, 'example exits successfully' );
my $marker = '<!-- expected output of perl/examples/example.pl -->';
my ($expected) = $doc =~ /\Q$marker\E \s* ```text\n(.*?)^```/xms;
ok( defined $expected, 'expected output marker and text block exist' );
my @expected = split /\n/xms, $expected // q{}, -1;
my @actual   = split /\n/xms, $output, -1;
is( scalar @actual, scalar @expected, 'output line count matches' );

for my $index ( 0 .. $#expected ) {
    is( $actual[$index], $expected[$index], 'example output line ' . ( $index + 1 ) );
}

# Given the exports, when documented, then every exact name appears in the API table.
my ($api) = $doc =~ /^ [#]{2} [ ] API \n (.*?) ^ [#]{2} [ ] Errors $/xms;
ok( defined $api, 'API section exists' );
for my $name (@Math::RiceMath::Stability::EXPORT_OK) {
    like( $api // q{}, qr/^[|][^\n]*`\Q$name\E`/xms, "$name is documented in the API table" );
}

done_testing;

1;
