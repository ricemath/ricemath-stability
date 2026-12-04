package Math::RiceMath::Stability;

use 5.020;
use strict;
use warnings;
use Exporter qw(import);

our $VERSION   = '0.1.0';
our @EXPORT_OK = ();

1;

__END__

=head1 NAME

Math::RiceMath::Stability - Elastic stability through the RiceMath C library

=head1 SYNOPSIS

    use Math::RiceMath::Stability ();

=head1 DESCRIPTION

This distribution provides the foundation for Perl bindings to the RiceMath
elastic stability C library using FFI::Platypus 2.x. Function bindings are added
separately. No functions are exported by default.

=head1 LICENSE

Copyright Kevin J. Rice.

Licensed under MIT OR Apache-2.0.

=cut
