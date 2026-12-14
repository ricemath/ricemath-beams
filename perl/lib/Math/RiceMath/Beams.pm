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

Math::RiceMath::Beams - beam analysis in Perl: influence lines, moving loads, extreme values and continuous beams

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

The program prints these lines:

    influence moment 1.000000
    moving 70.000000 at 5.000000
    continuous moment 1.125000

=head1 DESCRIPTION

Math::RiceMath::Beams calculates the effect of loads on beams. It has influence-line,
moving-load, extreme-value and continuous-beam functions. Each function has a double
precision form and a single precision form (the name ends in C<_f32>).

The module has no beam formulas of its own. It calls the verified Rust core through
the C<ricemath-beams-capi> C shared library, with L<FFI::Platypus>. Prebuilt binaries
are at L<https://github.com/ricemath/ricemath-beams/releases>. You can also set
C<RICEMATH_BEAMS_LIB> to the full path of the library.

Functions take positional arguments. Arrays are array references. Records are hash
references. Each call returns one scalar, hash reference or array reference. Use one
set of units for all inputs. Positions are measured from the left end. Loads that act
down are positive. A sagging moment is positive. A deflection up is positive.

=head1 INSTALLATION

Download the prebuilt C<ricemath-beams-capi> shared library from
L<https://github.com/ricemath/ricemath-beams/releases>. Set C<RICEMATH_BEAMS_LIB> to its
full path, or install the library where the system loader finds it. Then run:

    cpanm Math::RiceMath::Beams

This module needs Perl 5.20 or later and L<FFI::Platypus> 2.00 or later. The CPAN
tarball does not contain the C library. If the library is missing, a call throws
C<Math::RiceMath::Beams::Error::LibraryNotFound>.

=head1 EXPORTS

The module exports nothing by default. Name each function that you need:

    use Math::RiceMath::Beams qw(influence_moment influence_moment_f32);

Every name in C<@EXPORT_OK> is documented in L</FUNCTIONS>.

=head1 FUNCTIONS

Every function has an C<_f32> twin with the same arguments. The twin rounds the inputs
and the result through a C C<float>. All other forms use a C C<double>. A wrong number
of arguments, or a value that is not an array reference where one is needed, raises
an ordinary Perl error. Other failures throw an object (see L</ERRORS>).


=head2 influence_reaction_a

Gives the share of a unit force that the left support carries.

Call form:

    influence_reaction_a($span, $load_x)

Inputs, in this order:

Input: span (above 0, finite).
Input: load_x (from 0 up to span, from the left support).

Returns: A number. 1 means that the left support carries all the force.

Errors: Throws C<Math::RiceMath::Beams::Error::InvalidInput>, C<LengthMismatch> or C<NoValue> when an input is not valid or a result is not finite. The C<field> method names the wrong input.

Example:

    use Math::RiceMath::Beams qw(influence_reaction_a influence_reaction_a_f32);
    printf "value %.6f\n", influence_reaction_a(6, 2);
    printf "value f32 %.6f\n", influence_reaction_a_f32(6, 2);

Output:

    value 0.666667
    value f32 0.666667

=head2 influence_reaction_a_f32

    influence_reaction_a_f32($span, $load_x)

The single precision twin of L</influence_reaction_a>. It takes the same arguments and gives the same kind of result. It rounds the inputs and the result through a C C<float>.

=head2 influence_reaction_b

Gives the share of a unit force that the right support carries. load_x is measured from the left support.

Call form:

    influence_reaction_b($span, $load_x)

Inputs, in this order:

Input: span (above 0, finite).
Input: load_x (from 0 up to span, from the left support).

Returns: A number.

Errors: Throws C<Math::RiceMath::Beams::Error::InvalidInput>, C<LengthMismatch> or C<NoValue> when an input is not valid or a result is not finite. The C<field> method names the wrong input.

Example:

    use Math::RiceMath::Beams qw(influence_reaction_b influence_reaction_b_f32);
    printf "value %.6f\n", influence_reaction_b(6, 2);
    printf "value f32 %.6f\n", influence_reaction_b_f32(6, 2);

Output:

    value 0.333333
    value f32 0.333333

=head2 influence_reaction_b_f32

    influence_reaction_b_f32($span, $load_x)

The single precision twin of L</influence_reaction_b>. It takes the same arguments and gives the same kind of result. It rounds the inputs and the result through a C C<float>.

=head2 influence_shear

Gives the shear at one section for a unit force. Give section first, then load_x.

Call form:

    influence_shear($span, $section, $load_x)

Inputs, in this order:

Input: span (above 0, finite).
Input: section (from 0 up to span, from the left support).
Input: load_x (from 0 up to span, from the left support).

Returns: A number.

Errors: Throws C<Math::RiceMath::Beams::Error::InvalidInput>, C<LengthMismatch> or C<NoValue> when an input is not valid or a result is not finite. The C<field> method names the wrong input.

Example:

    use Math::RiceMath::Beams qw(influence_shear influence_shear_f32);
    printf "value %.6f\n", influence_shear(6, 3, 2);
    printf "value f32 %.6f\n", influence_shear_f32(6, 3, 2);

Output:

    value -0.333333
    value f32 -0.333333

=head2 influence_shear_f32

    influence_shear_f32($span, $section, $load_x)

The single precision twin of L</influence_shear>. It takes the same arguments and gives the same kind of result. It rounds the inputs and the result through a C C<float>.

=head2 influence_moment

Gives the bending moment at one section for a unit force. Give section first, then load_x.

Call form:

    influence_moment($span, $section, $load_x)

Inputs, in this order:

Input: span (above 0, finite).
Input: section (from 0 up to span, from the left support).
Input: load_x (from 0 up to span, from the left support).

Returns: A number, in length units.

Errors: Throws C<Math::RiceMath::Beams::Error::InvalidInput>, C<LengthMismatch> or C<NoValue> when an input is not valid or a result is not finite. The C<field> method names the wrong input.

Example:

    use Math::RiceMath::Beams qw(influence_moment influence_moment_f32);
    printf "value %.6f\n", influence_moment(6, 3, 2);
    printf "value f32 %.6f\n", influence_moment_f32(6, 3, 2);

Output:

    value 1.000000
    value f32 1.000000

=head2 influence_moment_f32

    influence_moment_f32($span, $section, $load_x)

The single precision twin of L</influence_moment>. It takes the same arguments and gives the same kind of result. It rounds the inputs and the result through a C C<float>.

=head2 influence_deflection

Gives the deflection at one section for a unit force.

Call form:

    influence_deflection($span, $section, $load_x, $e, $i)

Inputs, in this order:

Input: span (above 0, finite).
Input: section (from 0 up to span, from the left support).
Input: load_x (from 0 up to span, from the left support).
Input: e (above 0, finite) and i (above 0, finite).

Returns: A number, in length units. A downward force gives a negative value.

Errors: Throws C<Math::RiceMath::Beams::Error::InvalidInput>, C<LengthMismatch> or C<NoValue> when an input is not valid or a result is not finite. The C<field> method names the wrong input.

Example:

    use Math::RiceMath::Beams qw(influence_deflection);
    printf "value %.6f\n", influence_deflection(6, 3, 2, 210.0e6, 8.0e-5);

Output:

    value -0.000228

=head2 influence_deflection_f32

    influence_deflection_f32($span, $section, $load_x, $e, $i)

The single precision twin of L</influence_deflection>. It takes the same arguments and gives the same kind of result. It rounds the inputs and the result through a C C<float>.

=head2 influence_slope

Gives the slope at one section for a unit force.

Call form:

    influence_slope($span, $section, $load_x, $e, $i)

Inputs, in this order:

Input: span (above 0, finite).
Input: section (from 0 up to span, from the left support).
Input: load_x (from 0 up to span, from the left support).
Input: e (above 0, finite) and i (above 0, finite).

Returns: A number, in radians.

Errors: Throws C<Math::RiceMath::Beams::Error::InvalidInput>, C<LengthMismatch> or C<NoValue> when an input is not valid or a result is not finite. The C<field> method names the wrong input.

Example:

    use Math::RiceMath::Beams qw(influence_slope);
    printf "value %.6f\n", influence_slope(6, 3, 2, 210.0e6, 8.0e-5);

Output:

    value 0.000017

=head2 influence_slope_f32

    influence_slope_f32($span, $section, $load_x, $e, $i)

The single precision twin of L</influence_slope>. It takes the same arguments and gives the same kind of result. It rounds the inputs and the result through a C C<float>.

=head2 moving_max_moment_at

Gives the largest bending moment at one section when a train of wheel loads crosses the span.

Call form:

    moving_max_moment_at($span, $section, $axles, $spacings)

Inputs, in this order:

Input: span (above 0, finite).
Input: section (from 0 up to span, from the left support).
Input: axles (array reference of forces, front axle first, at least one, each 0 or more and finite).
Input: spacings (array reference of distances between axles, one fewer than axles, each above 0 and finite).

Returns: A hash reference with the keys value, section and front. front is the position of the first axle.

Errors: Throws C<Math::RiceMath::Beams::Error::InvalidInput>, C<LengthMismatch> or C<NoValue> when an input is not valid or a result is not finite. The C<field> method names the wrong input.

Example:

    use Math::RiceMath::Beams qw(moving_max_moment_at);
    my $r = moving_max_moment_at(20, 5, [10, 10], [2]);
    printf "value %.6f\n", $r->{value};
    printf "section %.6f\n", $r->{section};
    printf "front %.6f\n", $r->{front};

Output:

    value 70.000000
    section 5.000000
    front 7.000000

=head2 moving_max_moment_at_f32

    moving_max_moment_at_f32($span, $section, $axles, $spacings)

The single precision twin of L</moving_max_moment_at>. It takes the same arguments and gives the same kind of result. It rounds the inputs and the result through a C C<float>.

=head2 moving_max_moment

Gives the largest bending moment anywhere in the span when a train of wheel loads crosses it, and where it is.

Call form:

    moving_max_moment($span, $axles, $spacings)

Inputs, in this order:

Input: span (above 0, finite).
Input: axles (array reference of forces, front axle first, at least one, each 0 or more and finite).
Input: spacings (array reference of distances between axles, one fewer than axles, each above 0 and finite).

Returns: A hash reference with the keys value, section and front.

Errors: Throws C<Math::RiceMath::Beams::Error::InvalidInput>, C<LengthMismatch> or C<NoValue> when an input is not valid or a result is not finite. The C<field> method names the wrong input.

Example:

    use Math::RiceMath::Beams qw(moving_max_moment);
    my $r = moving_max_moment(20, [10, 10], [2]);
    printf "value %.6f\n", $r->{value};
    printf "section %.6f\n", $r->{section};
    printf "front %.6f\n", $r->{front};

Output:

    value 90.250000
    section 10.500000
    front 10.500000

=head2 moving_max_moment_f32

    moving_max_moment_f32($span, $axles, $spacings)

The single precision twin of L</moving_max_moment>. It takes the same arguments and gives the same kind of result. It rounds the inputs and the result through a C C<float>.

=head2 search_extremes

Finds the largest bending moment and the largest deflection of a beam, each with its position.

Call form:

    search_extremes($beam, $e, $i, $couples)

Inputs, in this order:

Input: beam (hash reference with an integer kind and args, an array of four numbers in constructor order, padded with 0; for example { kind = 1, args = [6, 10, 0, 0] } is a simply supported span of length 6 with a full even load of 10; the kind codes are in docs/c-api.md).
Input: e (above 0, finite) and i (above 0, finite).
Input: couples (array reference with the place of each couple, each from 0 up to the beam length; use [] for none).

Returns: A hash reference with the keys moment_value, moment_x, deflection_value and deflection_x.

Errors: Throws C<Math::RiceMath::Beams::Error::InvalidInput>, C<LengthMismatch> or C<NoValue> when an input is not valid or a result is not finite. The C<field> method names the wrong input.

Example:

    use Math::RiceMath::Beams qw(search_extremes);
    my $r = search_extremes( { kind => 1, args => [ 6, 10, 0, 0 ] }, 210.0e6, 8.0e-5, [] );
    printf "moment_value %.6f\n", $r->{moment_value};
    printf "moment_x %.6f\n", $r->{moment_x};
    printf "deflection_value %.6f\n", $r->{deflection_value};
    printf "deflection_x %.6f\n", $r->{deflection_x};

Output:

    moment_value 45.000000
    moment_x 3.000000
    deflection_value -0.010045
    deflection_x 3.000000

=head2 search_extremes_f32

    search_extremes_f32($beam, $e, $i, $couples)

The single precision twin of L</search_extremes>. It takes the same arguments and gives the same kind of result. It rounds the inputs and the result through a C C<float>.

=head2 continuous_span_ends

Gives the bending moments and shear forces at the ends of each span of a beam over several supports. The outer two supports are simple.

Call form:

    continuous_span_ends($spans)

Inputs, in this order:

Input: spans (array reference of hash references with keys length, w, p and a; length above 0, a from 0 up to length, all finite; w and p act down); at least one span.

Returns: An array reference with one hash reference for each span. Keys: moment_left, moment_right, shear_left and shear_right.

Errors: Throws C<Math::RiceMath::Beams::Error::InvalidInput>, C<LengthMismatch> or C<NoValue> when an input is not valid or a result is not finite. The C<field> method names the wrong input.

Example:

    use Math::RiceMath::Beams qw(continuous_span_ends);
    my $r = continuous_span_ends([ { length => 3, w => 2, p => 0, a => 0 }, { length => 3, w => 2, p => 0, a => 0 } ]);
    printf "moment_right of span 0 %.6f\n", $r->[0]{moment_right};
    printf "shear_left of span 0 %.6f\n", $r->[0]{shear_left};
    printf "moment_left of span 1 %.6f\n", $r->[1]{moment_left};

Output:

    moment_right of span 0 -2.250000
    shear_left of span 0 2.250000
    moment_left of span 1 -2.250000

=head2 continuous_span_ends_f32

    continuous_span_ends_f32($spans)

The single precision twin of L</continuous_span_ends>. It takes the same arguments and gives the same kind of result. It rounds the inputs and the result through a C C<float>.

=head2 continuous_at

Gives the shear, moment, slope and deflection at one place of a beam over several supports.

Call form:

    continuous_at($spans, $span, $x, $e, $i)

Inputs, in this order:

Input: spans (array reference of hash references with keys length, w, p and a; length above 0, a from 0 up to length, all finite; w and p act down); at least one span.
Input: span (the span number, from 0, below the number of spans).
Input: x (from 0 up to the length of that span, from its left support).
Input: e (above 0, finite) and i (above 0, finite).

Returns: A hash reference with the keys shear, moment, slope and deflection.

Errors: Throws C<Math::RiceMath::Beams::Error::InvalidInput>, C<LengthMismatch> or C<NoValue> when an input is not valid or a result is not finite. The C<field> method names the wrong input.

Example:

    use Math::RiceMath::Beams qw(continuous_at);
    my $r = continuous_at( [ { length => 3, w => 2, p => 0, a => 0 }, { length => 3, w => 2, p => 0, a => 0 } ], 0, 1.5, 210.0e6, 8.0e-5 );
    printf "shear %.6f\n", $r->{shear};
    printf "moment %.6f\n", $r->{moment};
    printf "slope %.6f\n", $r->{slope};
    printf "deflection %.6f\n", $r->{deflection};

Output:

    shear -0.750000
    moment 1.125000
    slope 0.000017
    deflection -0.000050

=head2 continuous_at_f32

    continuous_at_f32($spans, $span, $x, $e, $i)

The single precision twin of L</continuous_at>. It takes the same arguments and gives the same kind of result. It rounds the inputs and the result through a C C<float>.

=head2 continuous_extremes

Gives the largest bending moment and the largest deflection of each span of a beam over several supports, each with its position.

Call form:

    continuous_extremes($spans, $e, $i)

Inputs, in this order:

Input: spans (array reference of hash references with keys length, w, p and a; length above 0, a from 0 up to length, all finite; w and p act down); from 1 to 16 spans.
Input: e (above 0, finite) and i (above 0, finite).

Returns: An array reference with one hash reference for each span. Keys: moment_value, moment_x, deflection_value and deflection_x.

Errors: Throws C<Math::RiceMath::Beams::Error::InvalidInput>, C<LengthMismatch> or C<NoValue> when an input is not valid or a result is not finite. The C<field> method names the wrong input.

Example:

    use Math::RiceMath::Beams qw(continuous_extremes);
    my $r = continuous_extremes( [ { length => 4, w => 3, p => 0, a => 0 }, { length => 4, w => 3, p => 0, a => 0 } ], 210.0e6, 8.0e-5 );
    printf "moment_value of span 0 %.6f\n", $r->[0]{moment_value};
    printf "moment_x of span 0 %.6f\n", $r->[0]{moment_x};
    printf "deflection_x of span 0 %.6f\n", $r->[0]{deflection_x};

Output:

    moment_value of span 0 -6.000000
    moment_x of span 0 4.000000
    deflection_x of span 0 1.686141

=head2 continuous_extremes_f32

    continuous_extremes_f32($spans, $e, $i)

The single precision twin of L</continuous_extremes>. It takes the same arguments and gives the same kind of result. It rounds the inputs and the result through a C C<float>.

=head1 ERRORS

A failed call throws an object. Its class is under C<Math::RiceMath::Beams::Error>.
All classes inherit from C<Math::RiceMath::Beams::Error>. The object turns into a
message when printed. Catch an error with C<eval>, save C<$@> at once, then test the class:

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

=item C<Math::RiceMath::Beams::Error::NullPointer>

=item C<Math::RiceMath::Beams::Error::Panic>

=item C<Math::RiceMath::Beams::Error::UnknownError>

Thrown for faults of the C layer. They are rare.

=item C<Math::RiceMath::Beams::Error::LibraryNotFound>

Thrown when the shared C library is not found. The message names the path that was tried.

=back

Each error object has these methods: C<status> (the full C code), C<kind> and
C<kind_name>, C<field> (the name of the wrong input), C<reason>, and C<position>
(the zero-based number of the C argument, or -1 when there is none). The methods
C<expected>, C<found>, C<index>, C<expected_value> and C<found_value> give C<undef>
unless the C layer sets them. A value of zero is kept.

=head1 NUMBER TYPES AND ACCURACY

Numbers are Perl numbers. The C<_f32> functions round the inputs and the result through
a C C<float>. The other functions use a C C<double>. Span lengths, C<e> and C<i> must be
above 0 and finite. Positions must be inside the span. Loads must be finite. Shear and
moment at the place of a concentrated action use the right-side value. A slope is in
radians and is positive when it turns counterclockwise.

The double and single precision results have the same bits as the Rust results. The
tests replay reference rows through the binding and compare the results, the status
codes and the error details with the Rust run, in both precisions.

The Rust results were compared with reference results from an 80-digit calculation,
with exact rational statics and with coarse finite differences. The reference data holds
5,489 rows for double precision and 5,374 rows for single precision. The largest error
is 1.135 for double precision and 1.123 for single precision, in units of machine
epsilon times the size of the result. These values were measured on that data. They
are not global limits.

=head1 SEE ALSO

L<Math::RiceMath::Beams::Error>, L<Math::RiceMath::Beams::FFI>, L<Math::RiceMath>,
L<FFI::Platypus>.

L<https://github.com/ricemath/ricemath-beams/blob/HEAD/docs/perl.md>

L<https://ricemath.com/>

=head1 SUPPORT

Report faults and ask questions at
L<https://github.com/ricemath/ricemath-beams/issues>.

The documentation is at L<https://metacpan.org/pod/Math::RiceMath::Beams>.

=head1 AUTHOR

Kevin J. Rice <info@ricemath.com>

=head1 COPYRIGHT AND LICENSE

Copyright (c) Kevin J. Rice. L<https://justanyone.com>

This library is licensed under MIT OR Apache-2.0.

=cut
