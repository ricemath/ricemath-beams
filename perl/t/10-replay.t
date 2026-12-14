#!/usr/bin/env perl
use 5.020;
use strict;
use warnings;
use FindBin qw($Bin);
use lib "$Bin/lib";
use Test2::V0;
use Replay qw(read_results replay_row);

# Given the fixture results file, when replayed, then each R line has the same status, bits and detail field.
# Given the file, when counted, then the R count equals END and every function has a line.
# Given RICEMATH_BEAMS_RESULTS unset, when this test runs, then it fails with a message naming the variable.
my $path = $ENV{RICEMATH_BEAMS_RESULTS};
if ( !defined $path || $path eq q{} ) {
    if ( !-e "$Bin/../../.git" ) {
        plan( skip_all => 'RICEMATH_BEAMS_RESULTS unset outside a git clone' );
    }
    fail('RICEMATH_BEAMS_RESULTS is unset: set it to the fixture results file');
    done_testing;
    exit 1;
}
my ( $rows, $end ) = read_results($path);
my ( @differences, %seen, %count );
for my $row ( @{$rows} ) {
    my ( undef, $precision, $name, $what, $case, undef, $status, $results, $field ) = @{$row};
    $seen{$name} = 1;
    $count{$precision}++;
    my @got = replay_row($row);
    my $at  = "$precision $name $what case $case";
    if    ( $got[0] != $status ) { push @differences, "$at: status $got[0], native $status"; }
    elsif ( $status == 0 && $got[1] ne $results ) {
        push @differences, "$at: results $got[1], native $results";
    }
    elsif ( $status != 0 && $got[2] ne $field ) {
        push @differences, "$at: detail field $got[2], native $field";
    }
}
note(     'R lines: '
        . scalar @{$rows} . ' ('
        . join( q{, }, map {"$_ $count{$_}"} sort keys %count )
        . ')' );
note($_) for @differences[ 0 .. ( @differences > 10 ? 9 : $#differences ) ];
note( 'differences: ' . scalar @differences );
is( \@differences,   [],   'every R line has the same status, bits and detail field' );
is( scalar @{$rows}, $end, 'the R count equals END' );
my @missing = grep { !$seen{$_} } Replay::function_names();
is( \@missing, [], 'every function has an R line' );
done_testing;
