#!/usr/bin/env perl
use 5.020;
use strict;
use warnings;
use Carp    qw(croak);
use English qw(-no_match_vars);
use FindBin qw($Bin);
use Test2::V0;
use Math::RiceMath::Beams      qw(beam_check reactions);
use Math::RiceMath::Beams::FFI ();
my $path = "$Bin/../../tests/data/plain_api.txt";
plan( skip_all => 'repository replay data is absent' ) if !-f $path;
plan( skip_all => 'C library not installed' )
    if !eval { Math::RiceMath::Beams::FFI::find_library(); 1 };
open my $file, '<', $path or croak "Cannot read $path: $OS_ERROR";
chomp( my @lines = <$file> );
close $file or croak "Cannot close $path: $OS_ERROR";
my %fields = (
    reactions => [qw(force_a force_b moment_a moment_b)],
    extremes  => [qw(moment_value moment_x deflection_value deflection_x)],
    stress    => [qw(largest_shear stress)]
);
my $rows = 0;

# Given saved Rust results, when beam_check runs, then every stored field has the same bits.
for my $line (@lines) {
    my ( $tag, $name, $type, $case, @bits ) = split /\s+/xms, $line;
    next if $tag ne 'bits' || $type ne 'f64' || $name !~ /\Abeam_check::\w+\z/xms;
    my ($group) = $name =~ /\Abeam_check::(\w+)\z/xms;
    my ($k)     = $case =~ /case=(\d+)/xms;
    my $got     = beam_check( 10 + $k, 1, 0, 2.5 + $k, 2100 + $k, 3.25 + $k, 3 + $k );
    my @got     = map { unpack 'H*', pack 'd>', $got->{$_} } @{ $fields{$group} };
    is( \@got, \@bits, "$name $case" );
    $rows++;
}
is( $rows, 9, 'all replay rows' );
my $zero = beam_check( 4, 1, 0, 0, 1, 1, 1 );
ok( !$zero->{has_span_ratio}, 'zero deflection has no ratio' );
is( $zero->{span_ratio}, undef, 'absent ratio is undef' );
like( dies { beam_check( 0, 1, 0, 1, 1, 1, 1 ) }, qr/length/xms, 'bad length' );

# Given every case, when checked, then reactions equal the component call.
my @kinds = ( 0, 1, 6, 7, 11, 12, 13, 14 );
for my $kind ( 0 .. 7 ) {
    my $out      = beam_check( 6, $kind, 2, 10, 2100, 3, 0.2 );
    my @args     = $kind % 2 ? ( 6, 10, 0, 0 ) : ( 6, 2, 10, 0 );
    my $expected = reactions( { kind => $kinds[$kind], args => \@args } );
    is( [ @{$out}{qw(force_a force_b moment_a moment_b)} ],
        [ @{$expected}{qw(force_a force_b moment_a moment_b)} ],
        "case $kind reactions"
    );
    ok( $out->{has_span_ratio}, "case $kind has span ratio" );
}
like( dies { beam_check( 4, 1.5, 0, 1, 1, 1, 1 ) }, qr/case_kind/xms, 'fractional case rejected' );
like( dies { beam_check( 4, 0,   5, 1, 1, 1, 1 ) }, qr/\ba\b/xms,     'invalid point position' );
like( dies { beam_check( 4, 1,   0, 1, 0, 1, 1 ) }, qr/\be\b/xms,     'invalid stiffness' );
done_testing;
