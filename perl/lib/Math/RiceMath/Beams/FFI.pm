package Math::RiceMath::Beams::FFI;
use 5.020;
use strict;
use warnings;
use Carp           qw(croak);
use File::Basename qw(dirname);
use File::Spec;
use FFI::Platypus 2.00;
use FFI::Platypus::Record;
use Math::RiceMath::Beams::Error;
my $ffi;
my %fields = (
    Response  => [qw(shear moment slope deflection)],
    Reactions => [qw(force_a force_b moment_a moment_b)],
    Extremes  => [qw(moment_value moment_x deflection_value deflection_x)],
    Moving    => [qw(value section front)],
    Span      => [qw(length w p a)],
    Ends      => [qw(moment_left moment_right shear_left shear_right)],
    Beam      => [ 'kind', 'args' ],
);
sub fields { my ( $class, $name ) = @_; return $fields{$name}; }

sub instance {
    return $ffi if $ffi;
    my $root    = dirname( dirname( dirname( dirname( dirname( dirname(__FILE__) ) ) ) ) );
    my $default = File::Spec->rel2abs(
        "$root/target/release/libricemath_beams_capi" . ( $^O eq 'darwin' ? '.dylib' : '.so' ) );
    my $path = $ENV{RICEMATH_BEAMS_LIB} // $default;
    if ( !-f $path ) {
        Math::RiceMath::Beams::Error::LibraryNotFound->throw(
            {         message => "Cannot find C library: RICEMATH_BEAMS_LIB="
                    . ( $ENV{RICEMATH_BEAMS_LIB} // '(unset)' )
                    . "; repository default=$default"
            }
        );
    }
    my $new = FFI::Platypus->new( api => 2, lib => $path );
    for my $precision (qw(double float)) {
        for my $shape ( sort keys %fields ) {
            my $class  = __PACKAGE__ . "::${shape}_${precision}";
            my @layout = map { ( $precision, $_ ) } @{ $fields{$shape} };
            @layout = ( 'uint32', 'kind', "$precision\[4]", 'args' ) if $shape eq 'Beam';
            _record( $class, @layout );
            $new->type( "record($class)*" => "${shape}_${precision}" );
        }
    }
    _record(
        __PACKAGE__ . '::Detail', 'sint32',      'code',        'uint32',
        'set',                    'uint64',      'expected',    'uint64',
        'found',                  'uint64',      'index',       'double',
        'expected_value',         'double',      'found_value', 'string(32)',
        'field',                  'string(128)', 'reason'
    );
    $new->type( 'record(' . __PACKAGE__ . '::Detail)*' => 'Detail' );
    $ffi = $new;
    return $ffi;
}

sub _record {
    my ( $class, @layout ) = @_;
    my $declare = "package $class; FFI::Platypus::Record::record_layout_1(\@layout); 1;";
    ## no critic (BuiltinFunctions::ProhibitStringyEval) -- Record layouts require their caller package.
    eval $declare or croak $@;
    return;
}
1;
__END__
=head1 NAME

Math::RiceMath::Beams::FFI - internal C library loader and ABI records

=head1 DESCRIPTION

Uses RICEMATH_BEAMS_LIB when set, otherwise the repository target/release
shared library. Records follow ricemath_beams.h in both precisions.

=cut
