package Math::RiceMath::Stability::FFI;
## no critic (Modules::ProhibitMultiplePackages) -- The header detail record stays with its internal loader.
package Math::RiceMath::Stability::FFI::Detail;
use 5.020;
use strict;
use warnings;
use FFI::Platypus::Record;
record_layout_1(
    qw(sint32 code uint32 set uint64 expected uint64 found uint64 index
        double expected_value double found_value),
    'string(32)'  => 'field',
    'string(128)' => 'reason'
);

package Math::RiceMath::Stability::FFI;
use FFI::Platypus 2.00;
use Math::RiceMath::Stability::Error;

sub library { return Math::RiceMath::Stability::library(); }

sub ffi {
    state $ffi = do {
        my $instance = FFI::Platypus->new( api => 2 );
        $instance->lib( library() );
        $instance->type( 'record(Math::RiceMath::Stability::FFI::Detail)*' => 'detail' );
        $instance;
    };
    return $ffi;
}

sub text { my ($text) = @_; $text =~ s/\x00.*\z//xms; return $text; }

sub failure {
    my ( $status, $detail ) = @_;
    my $kind = ffi()->function( 'rm_stability_error_kind', ['sint32'] => 'sint32' )->call($status);
    my $name
        = ffi()->function( 'rm_stability_error_kind_name', ['sint32'] => 'string' )->call($status);
    my @classes
        = qw(UnknownError InvalidInput NotFinite NotConverged NullPointer Panic UnknownError);
    my %fields = (
        status    => $status,
        kind      => $kind,
        kind_name => $name,
        field     => text( $detail->field ),
        reason    => text( $detail->reason ),
        position  => $status >= 256 ? int( $status / 256 ) - 1 : undef
    );
    my $bit = 1;
    for my $field (qw(expected found index expected_value found_value)) {
        $fields{$field} = $detail->$field() if $detail->set & $bit;
        $bit *= 2;
    }
    my $class = 'Math::RiceMath::Stability::Error::' . ( $classes[$kind] // 'UnknownError' );
    $class->throw( \%fields );
    return;
}

sub bad_record {
    my ( $field, $reason ) = @_;
    return Math::RiceMath::Stability::Error::InvalidInput->throw(
        {   kind_name => 'invalid_input',
            field     => $field,
            reason    => $reason,
            message   => "invalid_input: $field: $reason"
        }
    );
}

# One argument of an uncertain call: a plain number or a { value, std_dev } record.
sub measured {
    my ( $argument, $field ) = @_;
    return ( $argument, 0 ) if !ref $argument;
    my $class = Scalar::Util::blessed($argument);
    bad_record( $field,
        'a RiceMath Uncertain object is not accepted: conversion would lose correlations; '
            . 'pass { value => ..., std_dev => ... } records' )
        if defined $class
        && ( $class =~ /Uncertain/xms
        || $argument->can('correlation')
        || $argument->can('covariance') );
    bad_record( $field, 'an argument is a number or a { value => ..., std_dev => ... } record' )
        if ref $argument ne 'HASH'
        || !defined $argument->{value}
        || !defined $argument->{std_dev}
        || ref $argument->{value}
        || ref $argument->{std_dev};
    return ( $argument->{value}, $argument->{std_dev} );
}

# Reads the outputs of an uncertain call: one record for each output.
sub propagated {
    my ( $count, $size, $buffers, $arguments ) = @_;
    my ( $value, $dev, $note, $grad ) = map { unpack $_->[0], ${ $_->[1] } } (
        [ "(a$size)*", $buffers->[0] ],
        [ "(a$size)*", $buffers->[1] ],
        [ 'l*',        $buffers->[2] ],
        [ "(a$size)*", $buffers->[3] ],
    );
    return ( $value, $dev, $note, $grad );
}

sub uncertain_binding {
    my ( $name, $arguments, $pair, $type ) = @_;
    my $count    = $pair ? 2 : 1;
    my $inputs   = scalar @{$arguments};
    my $letter   = $type eq 'float' ? 'f' : 'd';
    my $size     = $type eq 'float' ? 4   : 8;
    my @types    = ('opaque') x 7;
    my $function = ffi()->function( $name, [ @types, 'detail' ] => 'sint32' );
    my $text     = ffi()->function( 'rm_stability_note_text', ['sint32'] => 'string' );
    return sub {
        my @pairs = map { [ measured( $_[$_], $arguments->[$_] ) ] } 0 .. $#_;
        my @value = map { $_->[0] } @pairs;
        my @dev   = map { $_->[1] } @pairs;
        my $in    = pack "${letter}*", @value;
        my $sd    = pack "${letter}*", @dev;
        my $ov    = pack "${letter}*", (0) x $count;
        my $os    = $ov;
        my $on    = pack 'l*', (0) x $count;
        my $og    = pack "${letter}*", (0) x ( $count * $inputs );
        my $point = sub { return scalar_to_pointer( ${ $_[0] } ) };
        my $detail = Math::RiceMath::Stability::FFI::Detail->new;
        my $status = $function->call(
            ( map { scalar_to_pointer($_) } $in, $sd ),
            undef, ( map { scalar_to_pointer($_) } $ov, $os, $on, $og ), $detail
        );
        failure( $status, $detail, $arguments ) if $status;
        my @out  = unpack "${letter}*", $ov;
        my @sd   = unpack "${letter}*", $os;
        my @note = unpack 'l*',         $on;
        my @grad = unpack "${letter}*", $og;
        my ( @record, @unavailable, @warning, %seen );

        for my $j ( 0 .. $count - 1 ) {
            my $kind = $note[$j] & 255;
            if ( $kind == 2 ) {
                push @unavailable,
                    { output => $j, reason => $text->call(2) // 'unavailable' };
                push @record, undef;
                next;
            }
            if ( $kind == 1 ) {
                my $field = $arguments->[ ( $note[$j] >> 8 ) - 1 ] // q{};
                push @warning, { type => 'near_limit', input => $field } if !$seen{$field}++;
            }
            push @record,
                {
                value    => $out[$j],
                std_dev  => $sd[$j],
                gradient => [ @grad[ $j * $inputs .. ( $j + 1 ) * $inputs - 1 ] ]
                };
        }
        for my $item (@warning) {
            Carp::carp(
                "near_limit: $item->{input} is within two standard deviations of its range limit");
        }
        my $result = $pair ? { k => $record[0], m => $record[1] } : $record[0];
        $result = {} if !$pair && !defined $result;
        $result->{unavailable} = \@unavailable;
        $result->{warnings}    = \@warning;
        return $result;
    };
}

sub binding {
    my ( $name, $arguments, $pair, $type ) = @_;
    my @types = map {$type} @{$arguments};
    push @types, "$type*";
    push @types, "$type*" if $pair;
    push @types, 'detail';
    my $function = ffi()->function( $name, \@types => 'sint32' );
    my $uncertain
        = ( $name =~ /_f32\z/xms ? 1 : 0 )
        ? 1
        : 1;
    my $propagate;
    return sub {
        die "Expected arguments: @{$arguments}\n" if @_ != @{$arguments};
        if ( grep { ref } @_ ) {
            $propagate //= uncertain_binding( $name . '_propagate', $arguments, $pair, $type );
            return $propagate->(@_);
        }
        my $detail = Math::RiceMath::Stability::FFI::Detail->new;
        my ( $first, $other ) = ( 0, 0 );
        my $status = $function->call( @_, \$first, ( $pair ? ( \$other ) : () ), $detail );
        failure( $status, $detail ) if $status;
        return $pair ? { k => $first, m => $other } : $first;
    };
}
1;
__END__
=head1 NAME

Math::RiceMath::Stability::FFI - Internal RiceMath loader and C detail record

=head1 DESCRIPTION

Uses the lazy native library discovery in Math::RiceMath::Stability.
Each call owns its detail record. Pair results use the header's two output pointers.

=cut
