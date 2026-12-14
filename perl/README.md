# Math::RiceMath::Beams

This module calculates beam response: influence lines, moving loads,
search extremes and continuous spans. It calls a C library through FFI::Platypus.

License: MIT OR Apache-2.0.

## Install

Get a prebuilt C archive from <https://github.com/ricemath/ricemath-beams/releases>.
Then install the module:

    cpanm Math::RiceMath::Beams

Set `RICEMATH_BEAMS_LIB` to the path of the C library file.
The file is `libricemath_beams_capi.so` (Linux), `libricemath_beams_capi.dylib` (macOS)
or `ricemath_beams_capi.dll` (Windows).

## Example

    use Math::RiceMath::Beams qw(influence_reaction_a);
    my $value = influence_reaction_a( [ 10, 1, 1, 0 ], 2.5 );
    print "$value\n";

See `docs/perl.md` in the repository for the full guide.
