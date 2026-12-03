use 5.020;
use strict;
use warnings;

use English qw(-no_match_vars);
use File::Find qw(find);
use FindBin qw($Bin);
use Test2::V0;

use Math::RiceMath::Beams ();

my $dist = "$Bin/..";
open my $manifest, '<', "$dist/MANIFEST" or die "Cannot read MANIFEST: $OS_ERROR";
my @manifest = <$manifest>;
close $manifest or die "Cannot close MANIFEST: $OS_ERROR";
chomp @manifest;

my @files;
find(
    {
        no_chdir => 1,
        wanted   => sub {
            if ( -f $File::Find::name ) {
                push @files, substr $File::Find::name, length "$dist/";
            }
        },
    },
    $dist
);
is( [ sort @manifest ], [ sort @files ], 'MANIFEST lists every distribution file exactly once' );
for my $file (@manifest) {
    ok( -f "$dist/$file", "MANIFEST entry exists: $file" );
}

open my $cargo, '<', "$dist/../Cargo.toml" or die "Cannot read Cargo.toml: $OS_ERROR";
my $cargo_version;
while ( my $line = <$cargo> ) {
    if ( $line =~ /\A version \s* = \s* " ([^"]+) " /xms ) {
        $cargo_version = $1;
        last;
    }
}
close $cargo or die "Cannot close Cargo.toml: $OS_ERROR";
ok( defined $cargo_version, 'Cargo.toml has a version' );
is( $Math::RiceMath::Beams::VERSION, $cargo_version, 'Perl and Cargo versions agree' );
ok( Math::RiceMath::Beams->can('VERSION'), 'module loads' );

done_testing;
