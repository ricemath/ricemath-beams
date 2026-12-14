# Math::RiceMath::Beams

This module calculates influence lines, moving loads, beam extremes and continuous spans.
It calls the C library through FFI::Platypus. License: MIT OR Apache-2.0.

Get a C archive from <https://github.com/ricemath/ricemath-beams/releases>.
Run `cpanm Math::RiceMath::Beams`.
Set `RICEMATH_BEAMS_LIB` to the C library path: `libricemath_beams_capi.so` (Linux),
`libricemath_beams_capi.dylib` (macOS), or `ricemath_beams_capi.dll` (Windows).

    use Math::RiceMath::Beams qw(influence_moment);
    print influence_moment( 6, 3, 2 ), "\n";

See [the full guide](https://github.com/ricemath/ricemath-beams/blob/HEAD/docs/perl.md).
