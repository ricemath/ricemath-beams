#!/usr/bin/env perl
use 5.020;
use strict;
use warnings;
use Carp qw(croak);
use English qw(-no_match_vars);
use FindBin qw($Bin);
use Test2::V0;
use Math::RiceMath::Beams ();
# Expected bits below were emitted by one direct run of the Rust core in both precisions.
# Given two valid inputs per function, when called in either precision, then all Rust bits survive.
while (my $line = <DATA>) {
    my ($type, $name, $case, $bits) = split /\s+/xms, $line;
    my ($l, $x, $a) = (8 + 2 * $case, 2 + $case, 1 + 2 * $case);
    my $spans = [{length => $l, w => 3, p => 2, a => 1}, {length => 6, w => 2, p => 0, a => 0}];
    my %inputs = (span => $l, section => $x, load_x => $a, e => 2, i => 3,
        axles => [3, 5], spacings => [2], couples => [], spans => $spans,
        beam => {kind => 1, args => [$l, 3, 0, 0]});
    my %arguments = (
        influence_reaction_a => 'span load_x', influence_reaction_b => 'span load_x',
        influence_shear => 'span section load_x', influence_moment => 'span section load_x',
        influence_deflection => 'span section load_x e i', influence_slope => 'span section load_x e i',
        moving_max_moment_at => 'span section axles spacings', moving_max_moment => 'span axles spacings',
        search_extremes => 'beam e i couples', continuous_span_ends => 'spans',
        continuous_at => 'spans span x e i', continuous_extremes => 'spans e i');
    $inputs{span} = 1 if $name eq 'continuous_at';
    my $function = $name . ($type eq 'f32' ? '_f32' : q{});
    my $result = Math::RiceMath::Beams->can($function)->(@inputs{split /[ ]/xms, $arguments{$name}});
    my @records = ref $result eq 'ARRAY' ? @{$result} : ($result);
    my @values;
    my @fields = $name =~ /moving/xms ? qw(value section front)
        : $name eq 'continuous_at' ? qw(shear moment slope deflection)
        : $name eq 'continuous_span_ends' ? qw(moment_left moment_right shear_left shear_right)
        : qw(moment_value moment_x deflection_value deflection_x);
    for my $item (@records) { push @values, ref $item ? @{$item}{@fields} : $item; }
    my @want = split /,/xms, $bits;
    my $format = $type eq 'f32' ? 'f' : 'd';
    my $integer = $type eq 'f32' ? 'L' : 'Q';
    is([map { unpack $integer, pack $format, $_ } @values], [map { hex $_ } @want], "$function case $case bits");
}
# Given invalid arguments in every module, when invoked, then C fields and typed errors survive.
for my $suffix (q{}, '_f32') {
    my @cases = (
        ['influence_reaction_a', [0, 0], 'InvalidInput', 257, 'span', 0, 'must be finite and greater than 0'],
        ['moving_max_moment', [8, [3, 5], []], 'LengthMismatch', 1026, 'spacings', 3, q{}],
        ['search_extremes', [{kind => 1, args => [0, 3, 0, 0]}, 2, 3, []], 'InvalidInput', 257, 'span', 0, 'must be finite and greater than 0'],
        ['continuous_at', [[], 0, 0, 2, 3], 'InvalidInput', 257, 'spans', 0, 'must contain at least one span']);
    for my $case (@cases) {
        my ($name, $args, $class, $code, $field, $set, $reason) = @{$case};
        my $error = dies { Math::RiceMath::Beams->can($name . $suffix)->(@{$args}); };
        isa_ok($error, ["Math::RiceMath::Beams::Error::$class"]);
        is([$error->status, $error->field, $error->reason, $error->position], [$code, $field, $reason, 0 + ($code >> 8) - 1], "$name C detail");
        is([$error->expected, $error->found], $set ? [1, 0] : [undef, undef], 'set marks numeric fields, including zero');
    }
}
open my $pod, '<', "$Bin/../lib/Math/RiceMath/Beams.pm" or croak $OS_ERROR;
my $text = do { local $INPUT_RECORD_SEPARATOR; <$pod> };
close $pod or croak $OS_ERROR;
for my $name (@Math::RiceMath::Beams::EXPORT_OK) { like($text, qr/\b\Q$name\E\b/xms, "$name POD"); }
is(scalar @Math::RiceMath::Beams::EXPORT_OK, 24, 'all functions exported');
done_testing;
__DATA__
