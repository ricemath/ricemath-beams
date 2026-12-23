use 5.020;
use strict;
use warnings;
use Test2::V0;
use Math::RiceMath::Beams;
use FindBin qw($Bin);
use Carp    qw(croak);
use English qw(-no_match_vars);
my $path = "$Bin/../../tests/data/uncertain_reference.tsv";

if ( !-f $path || !eval { Math::RiceMath::Beams::FFI::find_library(); 1 } ) {
    plan( skip_all => 'uncertain reference replay requires repository and C library' );
}
open my $reference, '<', $path or croak "Cannot read reference: $OS_ERROR";
my $count = 0;
while ( my $line = <$reference> ) {
    next if $line =~ /\A\#/xms;
    chomp $line;
    my ( $name, $vs, $us, $corr, $gs, $sigma ) = split /\t/xms, $line;
    next if $corr ne 'none' || $name !~ /\Ainfluence_/xms;
    my @v    = split /,/xms, $vs;
    my @u    = split /,/xms, $us;
    my @g    = split /,/xms, $gs;
    my $call = Math::RiceMath::Beams->can($name);
    my $r    = $call->( map { { value => 0 + $v[$_], std_dev => 0 + $u[$_] } } 0 .. $#v );
    is( pack( 'd', $r->{value} ), pack( 'd', $call->(@v) ), "$name nominal bits" );
    ok( abs( $r->{std_dev} - $sigma ) <= 1e-9 * $sigma, "$name std_dev" );

    for my $k ( 0 .. $#g ) {
        ok( abs( $r->{gradient}[$k] - $g[$k] ) <= 1e-9 * abs( $g[$k] ) + 1e-45,
            "$name gradient $k" );
    }
    $count++;
}
close $reference or croak "Cannot close reference: $OS_ERROR";
ok( $count >= 30, 'reference rows replayed' );
for my $suffix ( '', '_f32' ) {
    my $call = Math::RiceMath::Beams->can( 'influence_reaction_a' . $suffix );
    is( $call->( 4, { value => 2, std_dev => 0 } )->{std_dev}, 0, 'exact input' );
    like( dies { $call->( 4, { value => 2, std_dev => -1 } ) },
        qr/std_dev/xms, 'invalid deviation' );
    like( dies { $call->( 4, bless( { value => 2, std_dev => 0.1 }, 'Uncertain' ) ) },
        qr/correlation/xms, 'preserve correlations' );
    my @warnings;
    local $SIG{__WARN__} = sub { push @warnings, @_ };
    my $r = $call->( 4, { value => 0.1, std_dev => 0.1 } );
    like( $warnings[0], qr/near_limit:\sload_x/xms, 'warning names input' );
    ok( @{ $r->{warnings} }, 'warning returned' );
    my $moment = Math::RiceMath::Beams->can( 'influence_moment' . $suffix );
    $r = $moment->( 4, 2, { value => 2, std_dev => 0.01 } );
    ok( @{ $r->{warnings} }, 'corner warns' );
    my $shear = Math::RiceMath::Beams->can( 'influence_shear' . $suffix );
    like( dies { $shear->( 4, 2, { value => 2, std_dev => 0.01 } ) },
        qr/jump/xms, 'scalar jump fails' );
}
done_testing;
