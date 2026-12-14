#!/usr/bin/env perl
use 5.020;
use strict;
use warnings;
use Carp       qw(croak);
use English    qw(-no_match_vars);
use File::Find qw(find);
use File::Temp qw(tempfile);
use File::Spec;
use Math::RiceMath::Beams ();
use FindBin               qw($Bin);
use Pod::Checker;
use Test2::V0;

my $lib  = "$Bin/../lib";
my $main = "$lib/Math/RiceMath/Beams.pm";

sub read_text {
    my ($path) = @_;
    open my $file, '<', $path or croak "Cannot read $path: $OS_ERROR";
    my $text = do { local $INPUT_RECORD_SEPARATOR = undef; <$file> };
    close $file or croak "Cannot close $path: $OS_ERROR";
    return $text;
}

# Given every module under lib/, when Pod::Checker runs, then it reports 0 errors and 0 warnings.
my @modules;
find( { wanted => sub { push @modules, $File::Find::name if /[.]pm\z/xms }, no_chdir => 1 }, $lib );
ok( scalar @modules, 'found modules under lib/' );
for my $module ( sort @modules ) {
    my $checker = Pod::Checker->new( -warnings => 2 );
    open my $null, '>', File::Spec->devnull or croak "Cannot open null device: $OS_ERROR";
    $checker->parse_from_file( $module, $null );
    close $null or croak "Cannot close null device: $OS_ERROR";
    is( $checker->num_errors,   0, "$module has no POD errors" );
    is( $checker->num_warnings, 0, "$module has no POD warnings" );
}

# Given the main module, when its headings are read, then the 13 sections exist in order.
my $text     = read_text($main);
my @required = (
    'NAME',                      'VERSION',  'SYNOPSIS',  'DESCRIPTION',
    'INSTALLATION',              'EXPORTS',  'FUNCTIONS', 'ERRORS',
    'NUMBER TYPES AND ACCURACY', 'SEE ALSO', 'SUPPORT',   'AUTHOR',
    'COPYRIGHT AND LICENSE',
);
my @found = $text =~ /^=head1[ ]+(.+?)[ ]*$/xmsg;
is( \@found, \@required, 'the 13 head1 sections exist in order' );
like( $text, qr{https://justanyone[.]com}xms, 'the copyright section links justanyone.com' );

# Given the exports, when the POD is read, then each name has a non-empty head2 entry.
my @exports = @Math::RiceMath::Beams::EXPORT_OK;
cmp_ok( scalar @exports, q{==}, 24, 'there are 24 exported functions' );
my ($functions) = $text =~ /^=head1[ ]+FUNCTIONS\n(.*?)^=head1[ ]/xmsg;
for my $name (@exports) {
    my ($body) = $functions =~ /^=head2[ ]+\Q$name\E[ ]*\n(.*?)(?=^=head[12][ ]|\z)/xmsg;
    ok( defined $body && $body =~ /\S/xms, "$name has documentation" );
    for my $part (qw(Inputs Returns Errors Example)) {
        like( $body // q{}, qr/^\Q$part\E:/xms, "$name documents $part" );
    }
}

# Given the SYNOPSIS, when it runs with this perl, then it exits 0 and prints output.
my ($synopsis) = $text =~ /^=head1[ ]+SYNOPSIS\n\n(.*?)\n\n(?=\S)/xms;
ok( defined $synopsis, 'SYNOPSIS has a code block' );
$synopsis =~ s/^[ ]{4}//xmsg;
unlike( $synopsis, qr/\A\s*print\s+\$VERSION/xms, 'SYNOPSIS is not only a version print' );
like( $synopsis, qr/\buse\s+Math::RiceMath::Beams\b/xms, 'SYNOPSIS loads the module' );
my ( $handle, $script ) = tempfile( SUFFIX => '.pl', UNLINK => 1 );
print {$handle} $synopsis, "\n" or croak "Cannot write $script: $OS_ERROR";
close $handle or croak "Cannot close $script: $OS_ERROR";
SKIP: {
    my $library    = eval { Math::RiceMath::Beams::FFI::find_library() };
    my $error      = $@;
    my $configured = defined $ENV{RICEMATH_BEAMS_LIB} && length $ENV{RICEMATH_BEAMS_LIB};
    skip 'native library not present', 2
        if !$configured
        && ref $error
        && $error->isa('Math::RiceMath::Beams::Error::LibraryNotFound');
    ok( $library, 'native library is present' ) or diag "$error";
    open my $run, '-|', $EXECUTABLE_NAME, '-I', $lib, $script
        or croak "Cannot run SYNOPSIS: $OS_ERROR";
    my $output = do { local $INPUT_RECORD_SEPARATOR = undef; <$run> };
    ok( close $run, 'SYNOPSIS exits 0' );
    like( $output // q{}, qr/\S/xms, 'SYNOPSIS prints output' );
}

# Given the Changes file, when it is read, then it mentions the current version.
my ($version) = $text =~ /^our[ ]+\$VERSION[ ]*=[ ]*'([^']+)'/xms;
( my $bare = $version ) =~ s/\Av//xms;
my $changes = read_text("$Bin/../Changes");
like( $changes, qr/\bv?\Q$bare\E\b/xms, 'Changes mentions the current version' );

done_testing;
