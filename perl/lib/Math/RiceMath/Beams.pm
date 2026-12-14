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
and the result through a C C<float>. Other forms use a C C<double>. A wrong number of
arguments, or a non-reference where an array reference is needed, raises an ordinary
Perl error. Every function can also throw C<Math::RiceMath::Beams::Error::InvalidInput>,
C<LengthMismatch> or C<NoValue> when an input is not valid or a result is not finite.
The C<field> method names the wrong input (see L</ERRORS>).

=head2 influence_reaction_a

Gives the share of a unit force that the left support carries.

Call form: C<influence_reaction_a($span, $load_x)>.

Inputs:

C<span> (number): length of the simple span. Above 0, finite.

C<load_x> (number): where the unit force is, measured from the left support. From 0 up to the
span.

Returns: A number (a Perl scalar). A number for one unit force. 1 means the left support carries
all of it.

Errors: C<span> is 0 or less or not finite; C<load_x> is outside the span or not finite.

Invalid inputs throw C<Math::RiceMath::Beams::Error::InvalidInput>. A list length
mismatch throws C<Math::RiceMath::Beams::Error::LengthMismatch>. A non-finite
result throws C<Math::RiceMath::Beams::Error::NoValue>. See L</ERRORS> for loader
errors and Perl argument errors.

Example:

    use Math::RiceMath::Beams qw(influence_reaction_a);
    printf "value %.6f\n", influence_reaction_a(6, 2);

Uses the statics of a simple span: the two supports share the force by the distance to the
force.

=head2 influence_reaction_a_f32

Gives the share of a unit force that the left support carries.

Call form: C<influence_reaction_a_f32($span, $load_x)>.

Inputs:

C<span> (number): length of the simple span. Above 0, finite.

C<load_x> (number): where the unit force is, measured from the left support. From 0 up to the
span.

Returns: A number (a Perl scalar). A number for one unit force. 1 means the left support carries
all of it.

Inputs and results use C C<float> precision. See L</NUMBER TYPES AND ACCURACY>.

Errors: C<span> is 0 or less or not finite; C<load_x> is outside the span or not finite.

Invalid inputs throw C<Math::RiceMath::Beams::Error::InvalidInput>. A list length
mismatch throws C<Math::RiceMath::Beams::Error::LengthMismatch>. A non-finite
result throws C<Math::RiceMath::Beams::Error::NoValue>. See L</ERRORS> for loader
errors and Perl argument errors.

Example:

    use Math::RiceMath::Beams qw(influence_reaction_a_f32);
    printf "value %.6f\n", influence_reaction_a_f32(6, 2);

Uses the statics of a simple span: the two supports share the force by the distance to the
force.

=head2 influence_reaction_b

Gives the share of a unit force that the right support carries. load_x is measured from the left
support.

Call form: C<influence_reaction_b($span, $load_x)>.

Inputs:

C<span> (number): length of the simple span. Above 0, finite.

C<load_x> (number): where the unit force is, measured from the left support (not from the right
one). From 0 up to the span.

Returns: A number (a Perl scalar). A number for one unit force.

Errors: C<span> is 0 or less or not finite; C<load_x> is outside the span or not finite.

Invalid inputs throw C<Math::RiceMath::Beams::Error::InvalidInput>. A list length
mismatch throws C<Math::RiceMath::Beams::Error::LengthMismatch>. A non-finite
result throws C<Math::RiceMath::Beams::Error::NoValue>. See L</ERRORS> for loader
errors and Perl argument errors.

Example:

    use Math::RiceMath::Beams qw(influence_reaction_b);
    printf "value %.6f\n", influence_reaction_b(6, 2);

Uses the statics of a simple span: the two supports share the force by the distance to the
force.

=head2 influence_reaction_b_f32

Gives the share of a unit force that the right support carries. load_x is measured from the left
support.

Call form: C<influence_reaction_b_f32($span, $load_x)>.

Inputs:

C<span> (number): length of the simple span. Above 0, finite.

C<load_x> (number): where the unit force is, measured from the left support (not from the right
one). From 0 up to the span.

Returns: A number (a Perl scalar). A number for one unit force.

Inputs and results use C C<float> precision. See L</NUMBER TYPES AND ACCURACY>.

Errors: C<span> is 0 or less or not finite; C<load_x> is outside the span or not finite.

Invalid inputs throw C<Math::RiceMath::Beams::Error::InvalidInput>. A list length
mismatch throws C<Math::RiceMath::Beams::Error::LengthMismatch>. A non-finite
result throws C<Math::RiceMath::Beams::Error::NoValue>. See L</ERRORS> for loader
errors and Perl argument errors.

Example:

    use Math::RiceMath::Beams qw(influence_reaction_b_f32);
    printf "value %.6f\n", influence_reaction_b_f32(6, 2);

Uses the statics of a simple span: the two supports share the force by the distance to the
force.

=head2 influence_shear

Gives the shear at one section for a unit force. Give section first, then load_x.

Call form: C<influence_shear($span, $section, $load_x)>.

Inputs:

C<span> (number): length of the simple span. Above 0, finite.

C<section> (number): the place that you look at, measured from the left support. From 0 up to
the span.

C<load_x> (number): where the unit force is, measured from the left support. From 0 up to the
span. Give C<section> first, then C<load_x>.

Returns: A number (a Perl scalar). The shear at the section for one unit force.

Errors: C<span> is 0 or less or not finite; C<section> or C<load_x> is outside the span or not
finite.

Invalid inputs throw C<Math::RiceMath::Beams::Error::InvalidInput>. A list length
mismatch throws C<Math::RiceMath::Beams::Error::LengthMismatch>. A non-finite
result throws C<Math::RiceMath::Beams::Error::NoValue>. See L</ERRORS> for loader
errors and Perl argument errors.

Example:

    use Math::RiceMath::Beams qw(influence_shear);
    printf "value %.6f\n", influence_shear(6, 3, 2);

Uses the statics of a simple span: the shear is the left support force, less the unit force when
it is left of the section.

=head2 influence_shear_f32

Gives the shear at one section for a unit force. Give section first, then load_x.

Call form: C<influence_shear_f32($span, $section, $load_x)>.

Inputs:

C<span> (number): length of the simple span. Above 0, finite.

C<section> (number): the place that you look at, measured from the left support. From 0 up to
the span.

C<load_x> (number): where the unit force is, measured from the left support. From 0 up to the
span. Give C<section> first, then C<load_x>.

Returns: A number (a Perl scalar). The shear at the section for one unit force.

Inputs and results use C C<float> precision. See L</NUMBER TYPES AND ACCURACY>.

Errors: C<span> is 0 or less or not finite; C<section> or C<load_x> is outside the span or not
finite.

Invalid inputs throw C<Math::RiceMath::Beams::Error::InvalidInput>. A list length
mismatch throws C<Math::RiceMath::Beams::Error::LengthMismatch>. A non-finite
result throws C<Math::RiceMath::Beams::Error::NoValue>. See L</ERRORS> for loader
errors and Perl argument errors.

Example:

    use Math::RiceMath::Beams qw(influence_shear_f32);
    printf "value %.6f\n", influence_shear_f32(6, 3, 2);

Uses the statics of a simple span: the shear is the left support force, less the unit force when
it is left of the section.

=head2 influence_moment

Gives the bending moment at one section for a unit force. Give section first, then load_x.

Call form: C<influence_moment($span, $section, $load_x)>.

Inputs:

C<span> (number): length of the simple span. Above 0, finite.

C<section> (number): the place that you look at, measured from the left support. From 0 up to
the span.

C<load_x> (number): where the unit force is, measured from the left support. From 0 up to the
span. Give C<section> first, then C<load_x>.

Returns: A number (a Perl scalar). The bending moment at the section for one unit force, in
length units.

Errors: C<span> is 0 or less or not finite; C<section> or C<load_x> is outside the span or not
finite.

Invalid inputs throw C<Math::RiceMath::Beams::Error::InvalidInput>. A list length
mismatch throws C<Math::RiceMath::Beams::Error::LengthMismatch>. A non-finite
result throws C<Math::RiceMath::Beams::Error::NoValue>. See L</ERRORS> for loader
errors and Perl argument errors.

Example:

    use Math::RiceMath::Beams qw(influence_moment);
    printf "value %.6f\n", influence_moment(6, 3, 2);

Uses the statics of a simple span: the moment is the moment of the forces on one side of the
section.

=head2 influence_moment_f32

Gives the bending moment at one section for a unit force. Give section first, then load_x.

Call form: C<influence_moment_f32($span, $section, $load_x)>.

Inputs:

C<span> (number): length of the simple span. Above 0, finite.

C<section> (number): the place that you look at, measured from the left support. From 0 up to
the span.

C<load_x> (number): where the unit force is, measured from the left support. From 0 up to the
span. Give C<section> first, then C<load_x>.

Returns: A number (a Perl scalar). The bending moment at the section for one unit force, in
length units.

Inputs and results use C C<float> precision. See L</NUMBER TYPES AND ACCURACY>.

Errors: C<span> is 0 or less or not finite; C<section> or C<load_x> is outside the span or not
finite.

Invalid inputs throw C<Math::RiceMath::Beams::Error::InvalidInput>. A list length
mismatch throws C<Math::RiceMath::Beams::Error::LengthMismatch>. A non-finite
result throws C<Math::RiceMath::Beams::Error::NoValue>. See L</ERRORS> for loader
errors and Perl argument errors.

Example:

    use Math::RiceMath::Beams qw(influence_moment_f32);
    printf "value %.6f\n", influence_moment_f32(6, 3, 2);

Uses the statics of a simple span: the moment is the moment of the forces on one side of the
section.

=head2 influence_deflection

Gives the deflection at one section for a unit force.

Call form: C<influence_deflection($span, $section, $load_x, $e, $i)>.

Inputs:

C<span> (number): length of the simple span. Above 0, finite.

C<section> (number): the place that you look at, measured from the left support. From 0 up to
the span.

C<load_x> (number): where the unit force is, measured from the left support. From 0 up to the
span.

C<e> (number): modulus of elasticity of the material (its stiffness). Above 0, finite.

C<i> (number): second moment of area of the cross section (how stiff its shape is). Above 0,
finite.

Returns: A number (a Perl scalar). The deflection at the section for one unit force, in length
units. A downward force gives a negative value.

Errors: C<span> is 0 or less or not finite; C<section> or C<load_x> is outside the span or not
finite; C<e> or C<i> is 0 or less or not finite.

Invalid inputs throw C<Math::RiceMath::Beams::Error::InvalidInput>. A list length
mismatch throws C<Math::RiceMath::Beams::Error::LengthMismatch>. A non-finite
result throws C<Math::RiceMath::Beams::Error::NoValue>. See L</ERRORS> for loader
errors and Perl argument errors.

Example:

    use Math::RiceMath::Beams qw(influence_deflection);
    printf "value %.6f\n", influence_deflection(6, 3, 2, 210.0e6, 8.0e-5);

Uses the textbook equations of a simply supported beam with one point force.

=head2 influence_deflection_f32

Gives the deflection at one section for a unit force.

Call form: C<influence_deflection_f32($span, $section, $load_x, $e, $i)>.

Inputs:

C<span> (number): length of the simple span. Above 0, finite.

C<section> (number): the place that you look at, measured from the left support. From 0 up to
the span.

C<load_x> (number): where the unit force is, measured from the left support. From 0 up to the
span.

C<e> (number): modulus of elasticity of the material (its stiffness). Above 0, finite.

C<i> (number): second moment of area of the cross section (how stiff its shape is). Above 0,
finite.

Returns: A number (a Perl scalar). The deflection at the section for one unit force, in length
units. A downward force gives a negative value.

Inputs and results use C C<float> precision. See L</NUMBER TYPES AND ACCURACY>.

Errors: C<span> is 0 or less or not finite; C<section> or C<load_x> is outside the span or not
finite; C<e> or C<i> is 0 or less or not finite.

Invalid inputs throw C<Math::RiceMath::Beams::Error::InvalidInput>. A list length
mismatch throws C<Math::RiceMath::Beams::Error::LengthMismatch>. A non-finite
result throws C<Math::RiceMath::Beams::Error::NoValue>. See L</ERRORS> for loader
errors and Perl argument errors.

Example:

    use Math::RiceMath::Beams qw(influence_deflection_f32);
    printf "value %.6f\n", influence_deflection_f32(6, 3, 2, 210.0e6, 8.0e-5);

Uses the textbook equations of a simply supported beam with one point force.

=head2 influence_slope

Gives the slope at one section for a unit force.

Call form: C<influence_slope($span, $section, $load_x, $e, $i)>.

Inputs:

C<span> (number): length of the simple span. Above 0, finite.

C<section> (number): the place that you look at, measured from the left support. From 0 up to
the span.

C<load_x> (number): where the unit force is, measured from the left support. From 0 up to the
span.

C<e> (number): modulus of elasticity of the material (its stiffness). Above 0, finite.

C<i> (number): second moment of area of the cross section (how stiff its shape is). Above 0,
finite.

Returns: A number (a Perl scalar). The slope at the section for one unit force, in radians.

Errors: C<span> is 0 or less or not finite; C<section> or C<load_x> is outside the span or not
finite; C<e> or C<i> is 0 or less or not finite.

Invalid inputs throw C<Math::RiceMath::Beams::Error::InvalidInput>. A list length
mismatch throws C<Math::RiceMath::Beams::Error::LengthMismatch>. A non-finite
result throws C<Math::RiceMath::Beams::Error::NoValue>. See L</ERRORS> for loader
errors and Perl argument errors.

Example:

    use Math::RiceMath::Beams qw(influence_slope);
    printf "value %.6f\n", influence_slope(6, 3, 2, 210.0e6, 8.0e-5);

Uses the textbook equations of a simply supported beam with one point force.

=head2 influence_slope_f32

Gives the slope at one section for a unit force.

Call form: C<influence_slope_f32($span, $section, $load_x, $e, $i)>.

Inputs:

C<span> (number): length of the simple span. Above 0, finite.

C<section> (number): the place that you look at, measured from the left support. From 0 up to
the span.

C<load_x> (number): where the unit force is, measured from the left support. From 0 up to the
span.

C<e> (number): modulus of elasticity of the material (its stiffness). Above 0, finite.

C<i> (number): second moment of area of the cross section (how stiff its shape is). Above 0,
finite.

Returns: A number (a Perl scalar). The slope at the section for one unit force, in radians.

Inputs and results use C C<float> precision. See L</NUMBER TYPES AND ACCURACY>.

Errors: C<span> is 0 or less or not finite; C<section> or C<load_x> is outside the span or not
finite; C<e> or C<i> is 0 or less or not finite.

Invalid inputs throw C<Math::RiceMath::Beams::Error::InvalidInput>. A list length
mismatch throws C<Math::RiceMath::Beams::Error::LengthMismatch>. A non-finite
result throws C<Math::RiceMath::Beams::Error::NoValue>. See L</ERRORS> for loader
errors and Perl argument errors.

Example:

    use Math::RiceMath::Beams qw(influence_slope_f32);
    printf "value %.6f\n", influence_slope_f32(6, 3, 2, 210.0e6, 8.0e-5);

Uses the textbook equations of a simply supported beam with one point force.

=head2 moving_max_moment_at

Gives the largest bending moment at one section when a train of wheel loads crosses the span.

Call form: C<moving_max_moment_at($span, $section, $axles, $spacings)>.

Inputs:

C<span> (number): length of the simple span. Above 0, finite.

C<section> (number): the place that you look at, measured from the left support. From 0 up to
the span.

C<axles> (array ref of numbers): the forces of the axles, front axle first. At least one axle.
Each is 0 or more, finite.

C<spacings> (array ref of numbers): the distances between neighbouring axles. One fewer than the
axles. Each is above 0, finite. They are not positions.

Returns: A hash ref. Keys: C<value>, C<section>, C<front>. A C<MovingMoment> with the largest
C<value>, the C<section> and the position of the first axle (C<front>).

Errors: An input is not valid or the train is empty; the number of spacings is not one fewer
than the axles (a length mismatch error); or the result is not finite.

Invalid inputs throw C<Math::RiceMath::Beams::Error::InvalidInput>. A list length
mismatch throws C<Math::RiceMath::Beams::Error::LengthMismatch>. A non-finite
result throws C<Math::RiceMath::Beams::Error::NoValue>. See L</ERRORS> for loader
errors and Perl argument errors.

Example:

    use Math::RiceMath::Beams qw(moving_max_moment_at);
    my $r = moving_max_moment_at(20, 5, [10, 10], [2]);
    printf "value %.6f\n", $r->{value};
    printf "section %.6f\n", $r->{section};
    printf "front %.6f\n", $r->{front};

Tries the train at the places where an axle is at the section or at a support, and keeps the
largest moment.

=head2 moving_max_moment_at_f32

Gives the largest bending moment at one section when a train of wheel loads crosses the span.

Call form: C<moving_max_moment_at_f32($span, $section, $axles, $spacings)>.

Inputs:

C<span> (number): length of the simple span. Above 0, finite.

C<section> (number): the place that you look at, measured from the left support. From 0 up to
the span.

C<axles> (array ref of numbers): the forces of the axles, front axle first. At least one axle.
Each is 0 or more, finite.

C<spacings> (array ref of numbers): the distances between neighbouring axles. One fewer than the
axles. Each is above 0, finite. They are not positions.

Returns: A hash ref. Keys: C<value>, C<section>, C<front>. A C<MovingMoment> with the largest
C<value>, the C<section> and the position of the first axle (C<front>).

Inputs and results use C C<float> precision. See L</NUMBER TYPES AND ACCURACY>.

Errors: An input is not valid or the train is empty; the number of spacings is not one fewer
than the axles (a length mismatch error); or the result is not finite.

Invalid inputs throw C<Math::RiceMath::Beams::Error::InvalidInput>. A list length
mismatch throws C<Math::RiceMath::Beams::Error::LengthMismatch>. A non-finite
result throws C<Math::RiceMath::Beams::Error::NoValue>. See L</ERRORS> for loader
errors and Perl argument errors.

Example:

    use Math::RiceMath::Beams qw(moving_max_moment_at_f32);
    my $r = moving_max_moment_at_f32(20, 5, [10, 10], [2]);
    printf "value %.6f\n", $r->{value};
    printf "section %.6f\n", $r->{section};
    printf "front %.6f\n", $r->{front};

Tries the train at the places where an axle is at the section or at a support, and keeps the
largest moment.

=head2 moving_max_moment

Gives the largest bending moment anywhere in the span when a train of wheel loads crosses it,
and where it is.

Call form: C<moving_max_moment($span, $axles, $spacings)>.

Inputs:

C<span> (number): length of the simple span. Above 0, finite.

C<axles> (array ref of numbers): the forces of the axles, front axle first. At least one axle.
Each is 0 or more, finite.

C<spacings> (array ref of numbers): the distances between neighbouring axles. One fewer than the
axles. Each is above 0, finite. They are not positions.

Returns: A hash ref. Keys: C<value>, C<section>, C<front>. A C<MovingMoment> with the largest
C<value>, its C<section> and the position of the first axle (C<front>).

Errors: An input is not valid or the train is empty; the number of spacings is not one fewer
than the axles (a length mismatch error); or the result is not finite.

Invalid inputs throw C<Math::RiceMath::Beams::Error::InvalidInput>. A list length
mismatch throws C<Math::RiceMath::Beams::Error::LengthMismatch>. A non-finite
result throws C<Math::RiceMath::Beams::Error::NoValue>. See L</ERRORS> for loader
errors and Perl argument errors.

Example:

    use Math::RiceMath::Beams qw(moving_max_moment);
    my $r = moving_max_moment(20, [10, 10], [2]);
    printf "value %.6f\n", $r->{value};
    printf "section %.6f\n", $r->{section};
    printf "front %.6f\n", $r->{front};

Searches the places of the train that can give the largest moment and keeps the largest one.

=head2 moving_max_moment_f32

Gives the largest bending moment anywhere in the span when a train of wheel loads crosses it,
and where it is.

Call form: C<moving_max_moment_f32($span, $axles, $spacings)>.

Inputs:

C<span> (number): length of the simple span. Above 0, finite.

C<axles> (array ref of numbers): the forces of the axles, front axle first. At least one axle.
Each is 0 or more, finite.

C<spacings> (array ref of numbers): the distances between neighbouring axles. One fewer than the
axles. Each is above 0, finite. They are not positions.

Returns: A hash ref. Keys: C<value>, C<section>, C<front>. A C<MovingMoment> with the largest
C<value>, its C<section> and the position of the first axle (C<front>).

Inputs and results use C C<float> precision. See L</NUMBER TYPES AND ACCURACY>.

Errors: An input is not valid or the train is empty; the number of spacings is not one fewer
than the axles (a length mismatch error); or the result is not finite.

Invalid inputs throw C<Math::RiceMath::Beams::Error::InvalidInput>. A list length
mismatch throws C<Math::RiceMath::Beams::Error::LengthMismatch>. A non-finite
result throws C<Math::RiceMath::Beams::Error::NoValue>. See L</ERRORS> for loader
errors and Perl argument errors.

Example:

    use Math::RiceMath::Beams qw(moving_max_moment_f32);
    my $r = moving_max_moment_f32(20, [10, 10], [2]);
    printf "value %.6f\n", $r->{value};
    printf "section %.6f\n", $r->{section};
    printf "front %.6f\n", $r->{front};

Searches the places of the train that can give the largest moment and keeps the largest one.

=head2 search_extremes

Finds the largest bending moment and the largest deflection of a beam, each with its position.

Call form: C<search_extremes($beam, $e, $i, $couples)>.

Inputs:

C<beam> (hash ref): hash ref with an integer C<kind> and C<args>, an array of four numbers in
constructor order (pad unused entries with 0). For example C<{ kind => 1, args => [6, 10, 0, 0]
}> is a simply supported span of length 6 with a full even load of 10. The C library page has
the table of all kind codes. A kind that exists; C<args> valid for that kind.

C<e> (number): modulus of elasticity (stiffness of the material). Above 0, finite.

C<i> (number): second moment of area (stiffness of the cross-section shape). Above 0, finite.

C<couples> (array ref of numbers): array ref with the place of every couple on the beam. Use
C<[]> when there is none. Each from 0 up to the length of the beam.

Returns: A hash ref. Keys: C<moment_value>, C<moment_x>, C<deflection_value>, C<deflection_x>.
An C<Extremes> value: the largest moment and the largest deflection, each with its position.

Errors: C<e> or C<i> is not above 0 or not finite; a couple position is outside the beam; the
beam gives an error; or a result is not finite.

Invalid inputs throw C<Math::RiceMath::Beams::Error::InvalidInput>. A list length
mismatch throws C<Math::RiceMath::Beams::Error::LengthMismatch>. A non-finite
result throws C<Math::RiceMath::Beams::Error::NoValue>. See L</ERRORS> for loader
errors and Perl argument errors.

Example:

    use Math::RiceMath::Beams qw(search_extremes);
    my $r = search_extremes( { kind => 1, args => [ 6, 10, 0, 0 ] }, 210.0e6, 8.0e-5, [] );
    printf "moment_value %.6f\n", $r->{moment_value};
    printf "moment_x %.6f\n", $r->{moment_x};
    printf "deflection_value %.6f\n", $r->{deflection_value};
    printf "deflection_x %.6f\n", $r->{deflection_x};

Looks at many points of the beam and refines the best ones. It can miss two peaks very close
together.

=head2 search_extremes_f32

Finds the largest bending moment and the largest deflection of a beam, each with its position.

Call form: C<search_extremes_f32($beam, $e, $i, $couples)>.

Inputs:

C<beam> (hash ref): hash ref with an integer C<kind> and C<args>, an array of four numbers in
constructor order (pad unused entries with 0). For example C<{ kind => 1, args => [6, 10, 0, 0]
}> is a simply supported span of length 6 with a full even load of 10. The C library page has
the table of all kind codes. A kind that exists; C<args> valid for that kind.

C<e> (number): modulus of elasticity (stiffness of the material). Above 0, finite.

C<i> (number): second moment of area (stiffness of the cross-section shape). Above 0, finite.

C<couples> (array ref of numbers): array ref with the place of every couple on the beam. Use
C<[]> when there is none. Each from 0 up to the length of the beam.

Returns: A hash ref. Keys: C<moment_value>, C<moment_x>, C<deflection_value>, C<deflection_x>.
An C<Extremes> value: the largest moment and the largest deflection, each with its position.

Inputs and results use C C<float> precision. See L</NUMBER TYPES AND ACCURACY>.

Errors: C<e> or C<i> is not above 0 or not finite; a couple position is outside the beam; the
beam gives an error; or a result is not finite.

Invalid inputs throw C<Math::RiceMath::Beams::Error::InvalidInput>. A list length
mismatch throws C<Math::RiceMath::Beams::Error::LengthMismatch>. A non-finite
result throws C<Math::RiceMath::Beams::Error::NoValue>. See L</ERRORS> for loader
errors and Perl argument errors.

Example:

    use Math::RiceMath::Beams qw(search_extremes_f32);
    my $r = search_extremes_f32( { kind => 1, args => [ 6, 10, 0, 0 ] }, 210.0e6, 8.0e-5, [] );
    printf "moment_value %.6f\n", $r->{moment_value};
    printf "moment_x %.6f\n", $r->{moment_x};
    printf "deflection_value %.6f\n", $r->{deflection_value};
    printf "deflection_x %.6f\n", $r->{deflection_x};

Looks at many points of the beam and refines the best ones. It can miss two peaks very close
together.

=head2 continuous_span_ends

Gives the bending moments and shear forces at the ends of each span of a beam over several
supports. The outer two supports are simple.

Call form: C<continuous_span_ends($spans)>.

Inputs:

C<spans> (array ref of hash refs): array ref with one hash ref for each span. A span hash has
C<length>, C<w> (even load for each unit of length, positive down), C<p> (one point force,
positive down, 0 for none) and C<a> (where C<p> acts, from the left support of that span). The
outer two supports are simple. At least one span; C<length> above 0; C<a> from 0 up to
C<length>; all finite.

Returns: An array ref with one hash ref for each span, in order. Keys: C<moment_left>,
C<moment_right>, C<shear_left>, C<shear_right>. One C<SpanEnds> for each span: bending moments
and shear forces at its left and right ends.

Errors: The list is empty; a length is 0 or less; a number is not finite; C<a> is outside its
span; or a result is not finite.

Invalid inputs throw C<Math::RiceMath::Beams::Error::InvalidInput>. A list length
mismatch throws C<Math::RiceMath::Beams::Error::LengthMismatch>. A non-finite
result throws C<Math::RiceMath::Beams::Error::NoValue>. See L</ERRORS> for loader
errors and Perl argument errors.

Example:

    use Math::RiceMath::Beams qw(continuous_span_ends);
    my $r = continuous_span_ends([ { length => 3, w => 2, p => 0, a => 0 }, { length => 3, w => 2, p => 0, a => 0 } ]);
    printf "moment_right of span 0 %.6f\n", $r->[0]{moment_right};
    printf "shear_left of span 0 %.6f\n", $r->[0]{shear_left};
    printf "moment_left of span 1 %.6f\n", $r->[1]{moment_left};

Uses the three-moment equation: a set of equations that links the moments at neighbouring
supports.

=head2 continuous_span_ends_f32

Gives the bending moments and shear forces at the ends of each span of a beam over several
supports. The outer two supports are simple.

Call form: C<continuous_span_ends_f32($spans)>.

Inputs:

C<spans> (array ref of hash refs): array ref with one hash ref for each span. A span hash has
C<length>, C<w> (even load for each unit of length, positive down), C<p> (one point force,
positive down, 0 for none) and C<a> (where C<p> acts, from the left support of that span). The
outer two supports are simple. At least one span; C<length> above 0; C<a> from 0 up to
C<length>; all finite.

Returns: An array ref with one hash ref for each span, in order. Keys: C<moment_left>,
C<moment_right>, C<shear_left>, C<shear_right>. One C<SpanEnds> for each span: bending moments
and shear forces at its left and right ends.

Inputs and results use C C<float> precision. See L</NUMBER TYPES AND ACCURACY>.

Errors: The list is empty; a length is 0 or less; a number is not finite; C<a> is outside its
span; or a result is not finite.

Invalid inputs throw C<Math::RiceMath::Beams::Error::InvalidInput>. A list length
mismatch throws C<Math::RiceMath::Beams::Error::LengthMismatch>. A non-finite
result throws C<Math::RiceMath::Beams::Error::NoValue>. See L</ERRORS> for loader
errors and Perl argument errors.

Example:

    use Math::RiceMath::Beams qw(continuous_span_ends_f32);
    my $r = continuous_span_ends_f32([ { length => 3, w => 2, p => 0, a => 0 }, { length => 3, w => 2, p => 0, a => 0 } ]);
    printf "moment_right of span 0 %.6f\n", $r->[0]{moment_right};
    printf "shear_left of span 0 %.6f\n", $r->[0]{shear_left};
    printf "moment_left of span 1 %.6f\n", $r->[1]{moment_left};

Uses the three-moment equation: a set of equations that links the moments at neighbouring
supports.

=head2 continuous_at

Gives the shear, moment, slope and deflection at one place of a beam over several supports.

Call form: C<continuous_at($spans, $span, $x, $e, $i)>.

Inputs:

C<spans> (array ref of hash refs): array ref with one hash ref for each span. A span hash has
C<length>, C<w> (even load for each unit of length, positive down), C<p> (one point force,
positive down, 0 for none) and C<a> (where C<p> acts, from the left support of that span). The
outer two supports are simple. At least one span; C<length> above 0; C<a> from 0 up to
C<length>; all finite.

C<span> (integer): the number of the span, counted from 0 (a zero-based index). Below the number
of spans.

C<x> (number): the place, measured from the left support of that span. From 0 up to its length.

C<e> (number): modulus of elasticity of the material (its stiffness). Above 0, finite.

C<i> (number): second moment of area of the cross section (how stiff its shape is). Use units
that match the loads and lengths. Above 0, finite.

Returns: A hash ref. Keys: C<shear>, C<moment>, C<slope>, C<deflection>. A C<Response> with
C<shear>, C<moment>, C<slope> and C<deflection>.

Errors: The spans are not valid (as for C<continuous_span_ends>); C<span> is not below the
number of spans; C<x> is outside the span; or C<e> or C<i> is not above 0 or not finite.

Invalid inputs throw C<Math::RiceMath::Beams::Error::InvalidInput>. A list length
mismatch throws C<Math::RiceMath::Beams::Error::LengthMismatch>. A non-finite
result throws C<Math::RiceMath::Beams::Error::NoValue>. See L</ERRORS> for loader
errors and Perl argument errors.

Example:

    use Math::RiceMath::Beams qw(continuous_at);
    my $r = continuous_at( [ { length => 3, w => 2, p => 0, a => 0 }, { length => 3, w => 2, p => 0, a => 0 } ], 0, 1.5, 210.0e6, 8.0e-5 );
    printf "shear %.6f\n", $r->{shear};
    printf "moment %.6f\n", $r->{moment};
    printf "slope %.6f\n", $r->{slope};
    printf "deflection %.6f\n", $r->{deflection};

Solves the three-moment equation for all spans, then adds the effect of the loads on the chosen
span.

=head2 continuous_at_f32

Gives the shear, moment, slope and deflection at one place of a beam over several supports.

Call form: C<continuous_at_f32($spans, $span, $x, $e, $i)>.

Inputs:

C<spans> (array ref of hash refs): array ref with one hash ref for each span. A span hash has
C<length>, C<w> (even load for each unit of length, positive down), C<p> (one point force,
positive down, 0 for none) and C<a> (where C<p> acts, from the left support of that span). The
outer two supports are simple. At least one span; C<length> above 0; C<a> from 0 up to
C<length>; all finite.

C<span> (integer): the number of the span, counted from 0 (a zero-based index). Below the number
of spans.

C<x> (number): the place, measured from the left support of that span. From 0 up to its length.

C<e> (number): modulus of elasticity of the material (its stiffness). Above 0, finite.

C<i> (number): second moment of area of the cross section (how stiff its shape is). Use units
that match the loads and lengths. Above 0, finite.

Returns: A hash ref. Keys: C<shear>, C<moment>, C<slope>, C<deflection>. A C<Response> with
C<shear>, C<moment>, C<slope> and C<deflection>.

Inputs and results use C C<float> precision. See L</NUMBER TYPES AND ACCURACY>.

Errors: The spans are not valid (as for C<continuous_span_ends>); C<span> is not below the
number of spans; C<x> is outside the span; or C<e> or C<i> is not above 0 or not finite.

Invalid inputs throw C<Math::RiceMath::Beams::Error::InvalidInput>. A list length
mismatch throws C<Math::RiceMath::Beams::Error::LengthMismatch>. A non-finite
result throws C<Math::RiceMath::Beams::Error::NoValue>. See L</ERRORS> for loader
errors and Perl argument errors.

Example:

    use Math::RiceMath::Beams qw(continuous_at_f32);
    my $r = continuous_at_f32( [ { length => 3, w => 2, p => 0, a => 0 }, { length => 3, w => 2, p => 0, a => 0 } ], 0, 1.5, 210.0e6, 8.0e-5 );
    printf "shear %.6f\n", $r->{shear};
    printf "moment %.6f\n", $r->{moment};
    printf "slope %.6f\n", $r->{slope};
    printf "deflection %.6f\n", $r->{deflection};

Solves the three-moment equation for all spans, then adds the effect of the loads on the chosen
span.

=head2 continuous_extremes

Gives the largest bending moment and the largest deflection of each span of a beam over several
supports, each with its position.

Call form: C<continuous_extremes($spans, $e, $i)>.

Inputs:

C<spans> (array ref of hash refs): array ref with one hash ref for each span. A span hash has
C<length>, C<w> (even load for each unit of length, positive down), C<p> (one point force,
positive down, 0 for none) and C<a> (where C<p> acts, from the left support of that span). The
outer two supports are simple. From 1 to 16 spans; C<length> above 0; C<a> from 0 up to
C<length>; all finite.

C<e> (number): modulus of elasticity of the material (its stiffness). Above 0, finite.

C<i> (number): second moment of area of the cross section (how stiff its shape is). Above 0,
finite.

Returns: An array ref with one hash ref for each span, in order. Keys: C<moment_value>,
C<moment_x>, C<deflection_value>, C<deflection_x>. Each item is an C<Extremes> value: the
largest moment and the largest deflection of that span, each with its position.

Errors: The list is empty or has more than 16 spans; a length is 0 or less; a number is not
finite; C<a> is outside its span; C<e> or C<i> is 0 or less; or a result is not finite.

Invalid inputs throw C<Math::RiceMath::Beams::Error::InvalidInput>. A list length
mismatch throws C<Math::RiceMath::Beams::Error::LengthMismatch>. A non-finite
result throws C<Math::RiceMath::Beams::Error::NoValue>. See L</ERRORS> for loader
errors and Perl argument errors.

Example:

    use Math::RiceMath::Beams qw(continuous_extremes);
    my $r = continuous_extremes( [ { length => 4, w => 3, p => 0, a => 0 }, { length => 4, w => 3, p => 0, a => 0 } ], 210.0e6, 8.0e-5 );
    printf "moment_value of span 0 %.6f\n", $r->[0]{moment_value};
    printf "moment_x of span 0 %.6f\n", $r->[0]{moment_x};
    printf "deflection_x of span 0 %.6f\n", $r->[0]{deflection_x};

Solves the three-moment equation, then searches each span for its peaks.

=head2 continuous_extremes_f32

Gives the largest bending moment and the largest deflection of each span of a beam over several
supports, each with its position.

Call form: C<continuous_extremes_f32($spans, $e, $i)>.

Inputs:

C<spans> (array ref of hash refs): array ref with one hash ref for each span. A span hash has
C<length>, C<w> (even load for each unit of length, positive down), C<p> (one point force,
positive down, 0 for none) and C<a> (where C<p> acts, from the left support of that span). The
outer two supports are simple. From 1 to 16 spans; C<length> above 0; C<a> from 0 up to
C<length>; all finite.

C<e> (number): modulus of elasticity of the material (its stiffness). Above 0, finite.

C<i> (number): second moment of area of the cross section (how stiff its shape is). Above 0,
finite.

Returns: An array ref with one hash ref for each span, in order. Keys: C<moment_value>,
C<moment_x>, C<deflection_value>, C<deflection_x>. Each item is an C<Extremes> value: the
largest moment and the largest deflection of that span, each with its position.

Inputs and results use C C<float> precision. See L</NUMBER TYPES AND ACCURACY>.

Errors: The list is empty or has more than 16 spans; a length is 0 or less; a number is not
finite; C<a> is outside its span; C<e> or C<i> is 0 or less; or a result is not finite.

Invalid inputs throw C<Math::RiceMath::Beams::Error::InvalidInput>. A list length
mismatch throws C<Math::RiceMath::Beams::Error::LengthMismatch>. A non-finite
result throws C<Math::RiceMath::Beams::Error::NoValue>. See L</ERRORS> for loader
errors and Perl argument errors.

Example:

    use Math::RiceMath::Beams qw(continuous_extremes_f32);
    my $r = continuous_extremes_f32( [ { length => 4, w => 3, p => 0, a => 0 }, { length => 4, w => 3, p => 0, a => 0 } ], 210.0e6, 8.0e-5 );
    printf "moment_value of span 0 %.6f\n", $r->[0]{moment_value};
    printf "moment_x of span 0 %.6f\n", $r->[0]{moment_x};
    printf "deflection_x of span 0 %.6f\n", $r->[0]{deflection_x};

Solves the three-moment equation, then searches each span for its peaks.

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

=item C<Math::RiceMath::Beams::Error::NullPointer>, C<Math::RiceMath::Beams::Error::Panic>, C<Math::RiceMath::Beams::Error::UnknownError>

Thrown for faults of the C layer. They are rare.

=item C<Math::RiceMath::Beams::Error::LibraryNotFound>

Thrown when the shared C library is not found. The message names the path that was tried.
This object has only a message. Its detail accessors return C<undef>.

=item C<Math::RiceMath::Beams::Error::Ok>

Represents a zero C status. A successful call returns its result and does not throw it.

=back

Errors from C details have these methods: C<status> (the full C code), C<kind> and
C<kind_name>, C<field> (the name of the wrong input), C<reason>, and C<position>
(the zero-based number of the C argument, or -1 when there is none). The methods
C<expected>, C<found>, C<index>, C<expected_value> and C<found_value> give C<undef>
unless the C layer sets them. A value of zero is kept.

=head1 NUMBER TYPES AND ACCURACY

Numbers are Perl numbers. This API does not provide arbitrary precision arithmetic.
Numeric strings and integers pass through the same FFI numeric conversion as other
Perl numbers. Use values that the selected C type can represent. A string does not
preserve extra decimal digits. The C<span> index of C<continuous_at> is an integer
from 0 up to one less than the number of spans. It passes to C as C<size_t>.
Other numeric inputs pass as C<double> or C<float>. The C<_f32> functions round the inputs and the result through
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

Copyright (c) 2026 Kevin J. Rice. L<https://justanyone.com>

This library is licensed under MIT OR Apache-2.0.

=cut
