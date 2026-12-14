package Math::RiceMath::Beams;
use 5.020;
use strict;
use warnings;
use Exporter              qw(import);
use Carp                  qw(croak);
use FFI::Platypus::Buffer qw(scalar_to_buffer);
use Math::RiceMath::Beams::FFI;
our $VERSION = 'v0.1.1';
our @EXPORT_OK;
#<<< API rows: name, C symbol, argument names, result record.
my @table = (
    ['influence_reaction_a', 'rm_beams_influence_reaction_a', 'span load_x', 'Scalar'],
    ['influence_reaction_b', 'rm_beams_influence_reaction_b', 'span load_x', 'Scalar'],
    ['influence_shear', 'rm_beams_influence_shear', 'span section load_x', 'Scalar'],
    ['influence_moment', 'rm_beams_influence_moment', 'span section load_x', 'Scalar'],
    ['influence_deflection', 'rm_beams_influence_deflection', 'span section load_x e i', 'Scalar'],
    ['influence_slope', 'rm_beams_influence_slope', 'span section load_x e i', 'Scalar'],
    ['moving_max_moment_at', 'rm_beams_moving_max_moment_at', 'span section axles spacings', 'Moving'],
    ['moving_max_moment', 'rm_beams_moving_max_moment', 'span axles spacings', 'Moving'],
    ['search_extremes', 'rm_beams_search_extremes', 'beam e i couples', 'Extremes'],
    ['continuous_span_ends', 'rm_beams_continuous_span_ends', 'spans', 'Ends'],
    ['continuous_at', 'rm_beams_continuous_at', 'spans span x e i', 'Response'],
    ['continuous_extremes', 'rm_beams_continuous_extremes', 'spans e i', 'Extremes'],
);
#>>>

sub _spans_buffer {
    my ( $class, $values ) = @_;
    my $buffer = q{};
    for my $value ( @{$values} ) { my $item = $class->new( %{$value} ); $buffer .= ${$item}; }
    return $buffer;
}
sub _format { my ($precision) = @_; return $precision eq 'float' ? 'f' : 'd'; }

sub _call {
    my ( $row, $precision, @values ) = @_;
    my ( $name, $cname, $arguments, $result ) = @{$row};
    my @names = split /[ ]/xms, $arguments;
    croak "$name expects " . scalar @names . ' arguments' if @values != @names;
    my $ffi = Math::RiceMath::Beams::FFI->instance;
    my ( @types, @args, @keep );
    my $count = 1;
    for my $arg (@names) {
        my $value = shift @values;
        if ( $arg =~ /\A(?:axles|spacings|couples|spans)\z/xms ) {
            croak "$arg must be an array reference" if ref $value ne 'ARRAY';
            my $buffer;
            if ( $arg eq 'spans' ) {
                $count = @{$value};
                my $class = "Math::RiceMath::Beams::FFI::Span_$precision";
                $buffer = _spans_buffer( $class, $value );
            }
            else { $buffer = pack( _format($precision) . '*', @{$value} ); }
            push @keep, $buffer;
            my ($pointer) = scalar_to_buffer( $keep[-1] );
            push @types, 'opaque', 'size_t';
            push @args,  $pointer, scalar @{$value};
        }
        elsif ( $arg eq 'beam' ) {
            my $class = "Math::RiceMath::Beams::FFI::Beam_$precision";
            push @types, "Beam_$precision";
            push @args,  $class->new( %{$value} );
        }
        else {
            push @types, ( $arg eq 'span' && $name eq 'continuous_at' ) ? 'size_t' : $precision;
            push @args, $value;
        }
    }
    my $detail = Math::RiceMath::Beams::FFI::Detail->new;
    my $array  = $name eq 'continuous_span_ends' || $name eq 'continuous_extremes';
    my $size
        = $result eq 'Scalar' ? $ffi->sizeof($precision) : $ffi->sizeof("${result}_$precision");
    my $buffer    = "\0" x ( $size * ( $array ? $count + 1 : 1 ) );
    my ($pointer) = scalar_to_buffer($buffer);
    my $function  = $ffi->function( $cname . ( $precision eq 'float' ? '_f32' : q{} ),
        [ @types, 'opaque', 'Detail' ], 'sint32' );
    my $status = $function->call( @args, $pointer, $detail );
    croak( Math::RiceMath::Beams::Error->from_detail($detail) ) if $status;
    return unpack( _format($precision), $buffer )               if $result eq 'Scalar';
    my $fields = Math::RiceMath::Beams::FFI->fields($result);
    my @out;

    for my $index ( 0 .. ( $array ? $count : 1 ) - 1 ) {
        my @numbers = unpack( _format($precision) . '*', substr $buffer, $index * $size, $size );
        my %response;
        @response{ @{$fields} } = @numbers;
        push @out, \%response;
    }
    return $array ? \@out : $out[0];
}
for my $row (@table) {
    for my $precision (qw(double float)) {
        my $name = $row->[0] . ( $precision eq 'float' ? '_f32' : q{} );
        push @EXPORT_OK, $name;
        ## no critic (TestingAndDebugging::ProhibitNoStrict) -- Public functions are installed from the API table.
        no strict 'refs';
        *{$name} = sub { return _call( $row, $precision, @_ ); };
    }
}
1;
__END__
=head1 NAME

Math::RiceMath::Beams - beam analysis in Perl: influence lines, moving loads, extreme values and continuous
beams

=head1 VERSION

This document describes version v0.1.1 of Math::RiceMath::Beams.

=head1 SYNOPSIS

    use strict;
    use warnings;
    use Math::RiceMath::Beams qw(influence_moment moving_max_moment_at continuous_at);

    # Lengths in m, forces in kN, e in kN/m^2 and i in m^4.
    printf "influence moment %.6f\n", influence_moment( 6, 3, 2 );
    my $moving = moving_max_moment_at( 20, 5, [ 10, 10 ], [2] );
    printf "moving %.6f at %.6f\n", @{$moving}{qw(value section)};
    my $spans = [ { length => 3, w => 2, p => 0, a => 0 }, { length => 3, w => 2, p => 0, a => 0 } ];
    my $response = continuous_at( $spans, 0, 1.5, 210.0e6, 8.0e-5 );
    printf "continuous moment %.6f\n", $response->{moment};

=head1 DESCRIPTION

Math::RiceMath::Beams calculates the effect of loads on beams. It has influence-line, moving-load,
extreme-value and continuous-beam functions. Each function has a double precision form and a single precision
form (the name ends in C<_f32>).

The module has no beam formulas of its own. It calls the verified Rust core through the C<ricemath-beams-capi>
C shared library, with L<FFI::Platypus>. Prebuilt binaries are at
L<https://github.com/ricemath/ricemath-beams/releases>. You can also set C<RICEMATH_BEAMS_LIB> to the full
path of the library.

Functions take positional arguments. Arrays are array references. Records are hash references. Each call
returns one scalar, hash reference or array reference. Use one set of units for all inputs. Positions are
measured from the left end. Loads that act down are positive. A sagging moment is positive. A deflection up is
positive.

=head1 INSTALLATION

Download the prebuilt C<ricemath-beams-capi> shared library from
L<https://github.com/ricemath/ricemath-beams/releases>. Set C<RICEMATH_BEAMS_LIB> to its full path, or install
the library where the system loader finds it. Then run:

    cpanm Math::RiceMath::Beams

This module needs Perl 5.20 or later and L<FFI::Platypus> 2.00 or later. The CPAN tarball does not contain the
C library. If the library is missing, a call throws C<Math::RiceMath::Beams::Error::LibraryNotFound>.

=head1 EXPORTS

The module exports nothing by default. Name each function that you need:

    use Math::RiceMath::Beams qw(influence_moment influence_moment_f32);

Every name in C<@EXPORT_OK> is documented in L</FUNCTIONS>.

=head1 FUNCTIONS

All arguments are positional. C<span> is a finite length above 0.
C<section> and C<load_x> are finite positions from 0 through C<span>.
C<e> is the modulus of elasticity. C<i> is the second moment of area.
Both must be finite and above 0. Arrays are array references. Records are hash references.
Invalid domains throw C<Math::RiceMath::Beams::Error::InvalidInput>.
Non-finite results throw C<Math::RiceMath::Beams::Error::NoValue>.
Other error classes and loading faults are in L</ERRORS>.
Each C<_f32> form has the same contract as its linked double precision form.
It rounds numeric inputs and results through C C<float> instead of C C<double>.
The following examples assume that the named function has been imported (see L</EXPORTS>).

=head2 influence_reaction_a

Gives the share of a unit force carried by the left support.
Call form: C<influence_reaction_a($span, $load_x)>.
Inputs: Use the common span and position limits.
Returns: A scalar number for one unit force. Multiply it by the force.
Errors: C<InvalidInput> for an invalid span or load position.
Example: C<influence_reaction_a(6, 2)>.

=head2 influence_reaction_a_f32

Single precision form of L</influence_reaction_a>.
Call form: C<influence_reaction_a_f32($span, $load_x)>.
Inputs: Same domains as L</influence_reaction_a>; rounded to C C<float>.
Returns: Same type and fields as L</influence_reaction_a>; rounded to C C<float>.
Errors: Same classes and conditions as L</influence_reaction_a> and L</ERRORS>.
Example: C<influence_reaction_a_f32(6, 2)>.

=head2 influence_reaction_b

Gives the share of a unit force carried by the right support.
Call form: C<influence_reaction_b($span, $load_x)>.
Inputs: Use the common limits. Measure load_x from the left support.
Returns: A scalar number for one unit force.
Errors: C<InvalidInput> for an invalid span or load position.
Example: C<influence_reaction_b(6, 2)>.

=head2 influence_reaction_b_f32

Single precision form of L</influence_reaction_b>.
Call form: C<influence_reaction_b_f32($span, $load_x)>.
Inputs: Same domains as L</influence_reaction_b>; rounded to C C<float>.
Returns: Same type and fields as L</influence_reaction_b>; rounded to C C<float>.
Errors: Same classes and conditions as L</influence_reaction_b> and L</ERRORS>.
Example: C<influence_reaction_b_f32(6, 2)>.

=head2 influence_shear

Gives the shear at a section for a unit force.
Call form: C<influence_shear($span, $section, $load_x)>.
Inputs: Use the common limits. Give section before load_x.
Returns: A scalar shear for one unit force.
Errors: C<InvalidInput> for an invalid span or position.
Example: C<influence_shear(6, 3, 2)>.

=head2 influence_shear_f32

Single precision form of L</influence_shear>.
Call form: C<influence_shear_f32($span, $section, $load_x)>.
Inputs: Same domains as L</influence_shear>; rounded to C C<float>.
Returns: Same type and fields as L</influence_shear>; rounded to C C<float>.
Errors: Same classes and conditions as L</influence_shear> and L</ERRORS>.
Example: C<influence_shear_f32(6, 3, 2)>.

=head2 influence_moment

Gives the bending moment at a section for a unit force.
Call form: C<influence_moment($span, $section, $load_x)>.
Inputs: Use the common limits. Give section before load_x.
Returns: A scalar moment in length units for one unit force.
Errors: C<InvalidInput> for an invalid span or position.
Example: C<influence_moment(6, 3, 2)>.

=head2 influence_moment_f32

Single precision form of L</influence_moment>.
Call form: C<influence_moment_f32($span, $section, $load_x)>.
Inputs: Same domains as L</influence_moment>; rounded to C C<float>.
Returns: Same type and fields as L</influence_moment>; rounded to C C<float>.
Errors: Same classes and conditions as L</influence_moment> and L</ERRORS>.
Example: C<influence_moment_f32(6, 3, 2)>.

=head2 influence_deflection

Gives the deflection at a section for a unit force.
Call form: C<influence_deflection($span, $section, $load_x, $e, $i)>.
Inputs: Use the common limits for span, positions, e and i.
Returns: A scalar deflection in length units. A downward force gives a negative value.
Errors: C<InvalidInput> for an invalid span, position, e or i.
Example: C<influence_deflection(6, 3, 2, 210.0e6, 8.0e-5)>.

=head2 influence_deflection_f32

Single precision form of L</influence_deflection>.
Call form: C<influence_deflection_f32($span, $section, $load_x, $e, $i)>.
Inputs: Same domains as L</influence_deflection>; rounded to C C<float>.
Returns: Same type and fields as L</influence_deflection>; rounded to C C<float>.
Errors: Same classes and conditions as L</influence_deflection> and L</ERRORS>.
Example: C<influence_deflection_f32(6, 3, 2, 210.0e6, 8.0e-5)>.

=head2 influence_slope

Gives the slope at a section for a unit force.
Call form: C<influence_slope($span, $section, $load_x, $e, $i)>.
Inputs: Use the common limits for span, positions, e and i.
Returns: A scalar slope in radians. Counterclockwise is positive.
Errors: C<InvalidInput> for an invalid span, position, e or i.
Example: C<influence_slope(6, 3, 2, 210.0e6, 8.0e-5)>.

=head2 influence_slope_f32

Single precision form of L</influence_slope>.
Call form: C<influence_slope_f32($span, $section, $load_x, $e, $i)>.
Inputs: Same domains as L</influence_slope>; rounded to C C<float>.
Returns: Same type and fields as L</influence_slope>; rounded to C C<float>.
Errors: Same classes and conditions as L</influence_slope> and L</ERRORS>.
Example: C<influence_slope_f32(6, 3, 2, 210.0e6, 8.0e-5)>.

=head2 moving_max_moment_at

Gives the largest moment at a section as a train crosses a simple span.
Call form: C<moving_max_moment_at($span, $section, $axles, $spacings)>.
Inputs: Use the common limits. Axles are finite forces, front first, each at least 0.
Supply at least one axle. Spacings are finite distances above 0, one fewer than axles.
Returns: A hash reference with value (moment), section and front (first axle position).
Errors: C<InvalidInput> for invalid inputs; LengthMismatch for the wrong spacing count.
Example: C<moving_max_moment_at(20, 5, [10, 10], [2])>.

=head2 moving_max_moment_at_f32

Single precision form of L</moving_max_moment_at>.
Call form: C<moving_max_moment_at_f32($span, $section, $axles, $spacings)>.
Inputs: Same domains as L</moving_max_moment_at>; rounded to C C<float>.
Returns: Same type and fields as L</moving_max_moment_at>; rounded to C C<float>.
Errors: Same classes and conditions as L</moving_max_moment_at> and L</ERRORS>.
Example: C<moving_max_moment_at_f32(20, 5, [10, 10], [2])>.

=head2 moving_max_moment

Gives the largest moment anywhere on the span as a train crosses it.
Call form: C<moving_max_moment($span, $axles, $spacings)>.
Inputs: Use the span, axle and spacing rules in L</moving_max_moment_at>.
Returns: A hash reference with value, section and front, as in L</moving_max_moment_at>.
Errors: C<InvalidInput> for invalid inputs; LengthMismatch for the wrong spacing count.
Example: C<moving_max_moment(20, [10, 10], [2])>.

=head2 moving_max_moment_f32

Single precision form of L</moving_max_moment>.
Call form: C<moving_max_moment_f32($span, $axles, $spacings)>.
Inputs: Same domains as L</moving_max_moment>; rounded to C C<float>.
Returns: Same type and fields as L</moving_max_moment>; rounded to C C<float>.
Errors: Same classes and conditions as L</moving_max_moment> and L</ERRORS>.
Example: C<moving_max_moment_f32(20, [10, 10], [2])>.

=head2 search_extremes

Finds the largest moment and deflection, each with its position.
Call form: C<search_extremes($beam, $e, $i, $couples)>.
Inputs: Use the common e and i limits. Beam is a hash with integer kind and args.
The args array has four constructor numbers. Pad unused entries with 0.
See the L<kind table|https://github.com/ricemath/ricemath-beams/blob/HEAD/docs/c-api.md#beam-kinds>.
Couples lists every couple position, finite and within the beam. Use [] for none.
Returns: A hash reference with moment_value, moment_x, deflection_value and deflection_x.
Values keep their signs. The bounded search can miss two peaks very close together.
Errors: C<InvalidInput> for invalid beam data, e, i or couple positions; NoValue for overflow.
Example: C<search_extremes({kind => 1, args => [6, 10, 0, 0]}, 210.0e6, 8.0e-5, [])>.

=head2 search_extremes_f32

Single precision form of L</search_extremes>.
Call form: C<search_extremes_f32($beam, $e, $i, $couples)>.
Inputs: Same domains as L</search_extremes>; rounded to C C<float>.
Returns: Same type and fields as L</search_extremes>; rounded to C C<float>.
Errors: Same classes and conditions as L</search_extremes> and L</ERRORS>.
Example: C<search_extremes_f32({kind => 1, args => [6, 10, 0, 0]}, 210.0e6, 8.0e-5, [])>.

=head2 continuous_span_ends

Gives moments and shear forces at the ends of each continuous span.
Call form: C<continuous_span_ends($spans)>.
Inputs: Spans is a non-empty array of hashes with length, w, p and a.
Each length is finite and above 0. All loads are finite. Position a is within its span.
Load w is force per unit length. Load p is a point force at a; use 0 for none.
Both outer supports are simple. The method uses the three-moment equation.
Returns: An array reference of hashes in span order. Keys are moment_left, moment_right,
shear_left and shear_right.
Errors: C<InvalidInput> for empty or invalid spans; NoValue for a non-finite result.
Example: C<continuous_span_ends([{length => 3, w => 2, p => 0, a => 0}])>.

=head2 continuous_span_ends_f32

Single precision form of L</continuous_span_ends>.
Call form: C<continuous_span_ends_f32($spans)>.
Inputs: Same domains as L</continuous_span_ends>; rounded to C C<float>.
Returns: Same type and fields as L</continuous_span_ends>; rounded to C C<float>.
Errors: Same classes and conditions as L</continuous_span_ends> and L</ERRORS>.
Example: C<continuous_span_ends_f32([{length => 3, w => 2, p => 0, a => 0}])>.

=head2 continuous_at

Gives shear, moment, slope and deflection at a position in a continuous span.
Call form: C<continuous_at($spans, $span, $x, $e, $i)>.
Inputs: Use the span records in L</continuous_span_ends> and the common e and i limits.
Here span is an integer index from 0 through the span count minus 1.
Position x is finite and from 0 through the length of that span.
Returns: A hash reference with shear, moment, slope and deflection.
Errors: C<InvalidInput> for invalid spans, index, x, e or i; NoValue for overflow.
Example: C<continuous_at([{length => 3, w => 2, p => 0, a => 0}], 0, 1.5, 210.0e6, 8.0e-5)>.

=head2 continuous_at_f32

Single precision form of L</continuous_at>.
Call form: C<continuous_at_f32($spans, $span, $x, $e, $i)>.
Inputs: Same domains as L</continuous_at>; rounded to C C<float>.
Returns: Same type and fields as L</continuous_at>; rounded to C C<float>.
Errors: Same classes and conditions as L</continuous_at> and L</ERRORS>.
Example: C<continuous_at_f32([{length => 3, w => 2, p => 0, a => 0}], 0, 1.5, 210.0e6, 8.0e-5)>.

=head2 continuous_extremes

Gives the largest moment and deflection of each continuous span.
Call form: C<continuous_extremes($spans, $e, $i)>.
Inputs: Use the span records in L</continuous_span_ends> and the common e and i limits.
Supply from 1 through 16 spans.
Returns: An array reference of hashes in span order. Each has moment_value, moment_x,
deflection_value and deflection_x. Each position is measured within its span.
Errors: C<InvalidInput> for invalid spans, more than 16 spans, e or i; NoValue for overflow.
Example: C<continuous_extremes([{length => 4, w => 3, p => 0, a => 0}], 210.0e6, 8.0e-5)>.

=head2 continuous_extremes_f32

Single precision form of L</continuous_extremes>.
Call form: C<continuous_extremes_f32($spans, $e, $i)>.
Inputs: Same domains as L</continuous_extremes>; rounded to C C<float>.
Returns: Same type and fields as L</continuous_extremes>; rounded to C C<float>.
Errors: Same classes and conditions as L</continuous_extremes> and L</ERRORS>.
Example: C<continuous_extremes_f32([{length => 4, w => 3, p => 0, a => 0}], 210.0e6, 8.0e-5)>.

=head1 ERRORS

A failed call throws an object. Its class is under C<Math::RiceMath::Beams::Error>. All classes inherit from
C<Math::RiceMath::Beams::Error>. The object turns into a message when printed. Catch an error with C<eval>,
save C<$@> at once, then test the class:

    my $ok = eval { influence_moment( 0, 0, 0 ); 1 };
    if ( !$ok ) {
        my $error = $@;
        if ( ref $error && $error->isa('Math::RiceMath::Beams::Error::InvalidInput') ) {
            print $error->field, "\n";
        }
    }

=over 4

=item C<Math::RiceMath::Beams::Error::InvalidInput>

Thrown when an input is not valid.

=item C<Math::RiceMath::Beams::Error::LengthMismatch>

Thrown when a list has the wrong length.

=item C<Math::RiceMath::Beams::Error::NoValue>

Thrown when a result cannot be shown as a finite number.

=item C<Math::RiceMath::Beams::Error::NullPointer>, C<Math::RiceMath::Beams::Error::Panic>, C<Math::RiceMath::Beams::Error::UnknownError>

Thrown for faults of the C layer. They are rare.

=item C<Math::RiceMath::Beams::Error::LibraryNotFound>

Thrown when the shared C library is not found. The message names the path that was tried. This object has only
a message. Its detail accessors return C<undef>.

=item C<Math::RiceMath::Beams::Error::Ok>

Represents a zero C status. A successful call returns its result and does not throw it.

=back

Errors from C details have these methods: C<status> (the full C code), C<kind> and C<kind_name>, C<field> (the
name of the wrong input), C<reason>, and C<position> (the zero-based number of the C argument, or -1 when
there is none). The methods C<expected>, C<found>, C<index>, C<expected_value> and C<found_value> give
C<undef> unless the C layer sets them. A value of zero is kept.

=head1 NUMBER TYPES AND ACCURACY

Numbers are Perl numbers. This API does not provide arbitrary precision arithmetic. Numeric strings and
integers pass through the same FFI numeric conversion as other Perl numbers. Use values that the selected C
type can represent. A string does not preserve extra decimal digits. The C<span> index of C<continuous_at> is
an integer from 0 up to one less than the number of spans. It passes to C as C<size_t>. Other numeric inputs
pass as C<double> or C<float>. The C<_f32> functions round the inputs and the result through a C C<float>. The
other functions use a C C<double>. Span lengths, C<e> and C<i> must be above 0 and finite. Positions must be
inside the span. Loads must be finite. Shear and moment at the place of a concentrated action use the
right-side value. A slope is in radians and is positive when it turns counterclockwise.

The double and single precision results have the same bits as the Rust results. The tests replay reference
rows through the binding and compare the results, the status codes and the error details with the Rust run, in
both precisions.

The Rust results were compared with reference results from an 80-digit calculation, with exact rational
statics and with coarse finite differences. The reference data holds 5,489 rows for double precision and 5,374
rows for single precision. The largest error is 1.135 for double precision and 1.123 for single precision, in
units of machine epsilon times the size of the result. These values were measured on that data. They are not
global limits.

=head1 SEE ALSO

L<Math::RiceMath::Beams::Error>, L<Math::RiceMath::Beams::FFI>, L<Math::RiceMath>, L<FFI::Platypus>.

L<https://github.com/ricemath/ricemath-beams/blob/HEAD/docs/perl.md>

L<https://ricemath.com/>

=head1 SUPPORT

Report faults and ask questions at L<https://github.com/ricemath/ricemath-beams/issues>.

The documentation is at L<https://metacpan.org/pod/Math::RiceMath::Beams>.

=head1 AUTHOR

Kevin J. Rice <info@ricemath.com>

=head1 COPYRIGHT AND LICENSE

Copyright (c) 2026 Kevin J. Rice. L<https://justanyone.com>

This library is licensed under MIT OR Apache-2.0.

=cut
