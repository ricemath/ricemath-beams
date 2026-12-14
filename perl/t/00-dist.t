#!/usr/bin/env perl

use 5.020;
use strict;
use warnings;

use Carp       qw(croak);
use English    qw(-no_match_vars);
use File::Find qw(find);
use FindBin    qw($Bin);
use Test2::V0;

use Math::RiceMath::Beams ();

my $dist = "$Bin/..";
open my $manifest, '<', "$dist/MANIFEST" or croak "Cannot read MANIFEST: $OS_ERROR";
my @manifest = <$manifest>;
close $manifest or croak "Cannot close MANIFEST: $OS_ERROR";
chomp @manifest;

# MakeMaker adds metadata with comments to MANIFEST and creates local build files.
sub distribution_file {
    my ($name) = @_;
    return 0 if $name =~ /\A(?:META[.](?:yml|json)|MYMETA[.].*)\z/xms;
    return 0 if $name eq 'Makefile' || $name eq 'pm_to_blib';
    return $name !~ m{\A blib /}xms;
}
@manifest = grep { distribution_file($_) } map {s/\s+.*\z//xmsr} @manifest;

my @files;
find(
    {   no_chdir => 1,
        wanted   => sub {
            if ( -f $File::Find::name ) {
                my $name = substr $File::Find::name, length "$dist/";
                push @files, $name
                    if distribution_file($name);
            }
        },
    },
    $dist
);
is( [ sort @manifest ], [ sort @files ], 'MANIFEST lists every distribution file exactly once' );
for my $file (@manifest) {
    ok( -f "$dist/$file", "MANIFEST entry exists: $file" );
}

my $cargo_version;
if ( -f "$dist/../Cargo.toml" ) {
    open my $cargo, '<', "$dist/../Cargo.toml" or croak "Cannot read Cargo.toml: $OS_ERROR";
    while ( my $line = <$cargo> ) {
        if ( $line =~ /\A version \s* = \s* " ([^"]+) " /xms ) {
            $cargo_version = $1;
            last;
        }
    }
    close $cargo or croak "Cannot close Cargo.toml: $OS_ERROR";
    ok( defined $cargo_version, 'Cargo.toml has a version' );
    is( $Math::RiceMath::Beams::VERSION =~ s/\A v//xmsr, $cargo_version, 'Perl and Cargo versions agree' );
}
ok( Math::RiceMath::Beams->can('VERSION'), 'module loads' );

done_testing;
