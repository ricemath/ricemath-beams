# Math::RiceMath::Beams

Calculate influence lines, moving loads, beam extremes and continuous spans through FFI::Platypus.
Install it from CPAN with `cpanm Math::RiceMath::Beams`. This also installs the C library through Alien::RiceMath. For the steps to build it from the source, see [the Perl guide](https://github.com/ricemath/ricemath-beams/blob/HEAD/docs/perl.md).
Get a C archive from <https://github.com/ricemath/ricemath-beams/releases>.
Set `RICEMATH_BEAMS_LIB` to the C library path: `libricemath_beams_capi.so` (Linux),
`libricemath_beams_capi.dylib` (macOS), or `ricemath_beams_capi.dll` (Windows).

    use Math::RiceMath::Beams qw(influence_moment); print influence_moment( 6, 3, 2 ), "\n";

See [the full guide](https://github.com/ricemath/ricemath-beams/blob/HEAD/docs/perl.md).

`beam_check(length, case_kind, a, load, e, i, extreme_fibre)` returns a hash
reference with reactions, extreme moment and deflection, largest shear, stress
and span ratio. `beam_check_f32` uses single precision. See the guide for case codes.
