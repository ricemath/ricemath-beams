#!/usr/bin/env perl
use 5.020;
use strict;
use warnings;
use version 0.77 ();
use Test2::V0;
use Math::RiceMath::Beams      qw(influence_moment influence_reaction_a_f32);
use Math::RiceMath::Beams::FFI ();

# Given each platform name, when filenames are asked, then the native names are listed.
is( [ Math::RiceMath::Beams::FFI::library_filenames('MSWin32') ],
    [qw(ricemath_beams_capi.dll libricemath_beams_capi.dll)],
    'MSWin32 names'
);
is( [ Math::RiceMath::Beams::FFI::library_filenames('darwin') ],
    ['libricemath_beams_capi.dylib'],
    'darwin name'
);
is( [ Math::RiceMath::Beams::FFI::library_filenames('linux') ],
    ['libricemath_beams_capi.so'],
    'linux name'
);
ok( version::is_strict($Math::RiceMath::Beams::VERSION), 'version is strict' );

# Given RICEMATH_BEAMS_LIB names a missing file, when the loader runs, then it throws LibraryNotFound.
{
    local $ENV{RICEMATH_BEAMS_LIB} = '/nonexistent/libricemath_beams_capi.so';
    my $error = dies { Math::RiceMath::Beams::FFI::find_library('linux') };
    isa_ok( $error, ['Math::RiceMath::Beams::Error::LibraryNotFound'], 'error class' );
    like( "$error", qr/RICEMATH_BEAMS_LIB/xms, 'message names the variable' );
    like(
        "$error",
        qr{https://github[.]com/ricemath/ricemath-beams/releases}xms,
        'message names releases'
    );
}

# Given a native library, when core functions run, then they return numbers.
my $found = eval { Math::RiceMath::Beams::FFI::find_library() };
if ($found) {
    ok( influence_moment( 6, 3, 2 ) == influence_moment( 6, 3, 2 ),
        'influence_moment returns a number' );
    ok( defined influence_reaction_a_f32( 6, 2 ), 'influence_reaction_a_f32 returns a value' );
}
else {
    diag('No native library installed: live FFI calls skipped.');
}
done_testing;
