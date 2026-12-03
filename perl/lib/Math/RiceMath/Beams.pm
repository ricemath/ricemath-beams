package Math::RiceMath::Beams;
use 5.020;
use strict;
use warnings;
use Exporter              qw(import);
use Carp                  qw(croak);
use FFI::Platypus::Buffer qw(scalar_to_buffer);
use Math::RiceMath::Beams::FFI;
our $VERSION = '0.1.0';
our @EXPORT_OK;
my @table = (
    [ 'influence_reaction_a', 'rm_beams_influence_reaction_a', 'span load_x',         'Scalar' ],
    [ 'influence_reaction_b', 'rm_beams_influence_reaction_b', 'span load_x',         'Scalar' ],
    [ 'influence_shear',      'rm_beams_influence_shear',      'span section load_x', 'Scalar' ],
    [ 'influence_moment',     'rm_beams_influence_moment',     'span section load_x', 'Scalar' ],
    [   'influence_deflection', 'rm_beams_influence_deflection', 'span section load_x e i',
        'Scalar'
    ],
    [ 'influence_slope', 'rm_beams_influence_slope', 'span section load_x e i', 'Scalar' ],
    [   'moving_max_moment_at',        'rm_beams_moving_max_moment_at',
        'span section axles spacings', 'Moving'
    ],
    [ 'moving_max_moment',    'rm_beams_moving_max_moment',    'span axles spacings', 'Moving' ],
    [ 'search_extremes',      'rm_beams_search_extremes',      'beam e i couples',    'Extremes' ],
    [ 'continuous_span_ends', 'rm_beams_continuous_span_ends', 'spans',               'Ends' ],
    [ 'continuous_at',        'rm_beams_continuous_at',        'spans span x e i',    'Response' ],
    [ 'continuous_extremes',  'rm_beams_continuous_extremes',  'spans e i',           'Extremes' ],
);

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

Math::RiceMath::Beams - Perl bindings for RiceMath beam analysis

=head1 SYNOPSIS

    use Math::RiceMath::Beams qw(influence_reaction_a);
    my $reaction = influence_reaction_a(8, 2);

=head1 DESCRIPTION

Functions accept positional arguments in Rust order. Arrays are array references;
beam is a hash with kind and args (four values); spans are hashes with length,
w, p and a. Results are scalars, hashes with C field names, or arrays of hashes
for span ends and continuous extremes. Each _f32 twin rounds through C float.
Consistent units and the sign conventions of PLAN.md apply.

=head1 FUNCTIONS

=head2 influence_reaction_a(span, load_x), influence_reaction_a_f32

Returns the left reaction.

=head2 influence_reaction_b(span, load_x), influence_reaction_b_f32

Returns the right reaction.

=head2 influence_shear(span, section, load_x), influence_shear_f32

Returns section shear.

=head2 influence_moment(span, section, load_x), influence_moment_f32

Returns section moment.

=head2 influence_deflection(span, section, load_x, e, i), influence_deflection_f32

Returns upward deflection.

=head2 influence_slope(span, section, load_x, e, i), influence_slope_f32

Returns slope.

=head2 moving_max_moment_at(span, section, axles, spacings), moving_max_moment_at_f32

Returns a moving moment hash.

=head2 moving_max_moment(span, axles, spacings), moving_max_moment_f32

Returns a moving moment hash.

=head2 search_extremes(beam, e, i, couples), search_extremes_f32

Returns an extremes hash.

=head2 continuous_span_ends(spans), continuous_span_ends_f32

Returns an array of span end hashes.

=head2 continuous_at(spans, span, x, e, i), continuous_at_f32

Returns a response hash.

=head2 continuous_extremes(spans, e, i), continuous_extremes_f32

Returns an array of extremes hashes.

=head1 ERRORS

A nonzero C code throws a Math::RiceMath::Beams::Error subclass; see that
module for accessors. LibraryNotFound names the configured path and repository
fallback. Every call uses a separate detail record and retains no error state.

=head1 LICENSE

Copyright Kevin J. Rice. Licensed under MIT OR Apache-2.0.

=cut
