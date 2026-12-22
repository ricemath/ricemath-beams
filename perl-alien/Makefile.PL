use 5.020;
use strict;
use warnings;

use ExtUtils::MakeMaker;

WriteMakefile(
    NAME             => 'Alien::RiceMath',
    VERSION_FROM     => 'lib/Alien/RiceMath.pm',
    ABSTRACT_FROM    => 'lib/Alien/RiceMath.pm',
    AUTHOR           => 'Kevin J. Rice <info@ricemath.com>',
    MIN_PERL_VERSION => '5.020',
    PREREQ_PM        => {
        'Archive::Tar'       => 0,
        'Digest::SHA'        => 0,
        'HTTP::Tiny'         => 0,
        'IO::Compress::Gzip' => 0,
    },
    TEST_REQUIRES => { 'Test2::V0' => 0 },
    LICENSE       => 'mit',
    META_MERGE    => {
        'meta-spec' => { version => 2 },
        license     => [qw(mit apache_2_0)],
        resources   => {
            repository => {
                type => 'git',
                url  => 'https://github.com/ricemath/ricemath-beams.git',
                web  => 'https://github.com/ricemath/ricemath-beams',
            },
        },
    },
);

# The install step runs during make. It reads ALIEN_RICEMATH_ARCHIVES or downloads.
sub MY::postamble {
    return <<'MAKE';
pure_all :: alien_install

alien_install :
	$(PERLRUN) -Ilib -MAlien::RiceMath::Install -e 'my @m = Alien::RiceMath::Install->read_manifest(q{share/manifest.tsv}); Alien::RiceMath::Install->install(manifest => \@m, share => q{blib/lib/auto/share/dist/Alien-RiceMath})'
MAKE
}
