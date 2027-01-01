# MATLAB and Octave beam calculations

See [the MATLAB and Octave guide](../docs/matlab.md) for setup and all functions.

`ricemath.beams.beam_check(length, case_kind, a, load, e, i, extreme_fibre)`
returns a struct with the C result fields: reactions, largest shear, moment and
deflection extremes, stress and span ratio. Case codes 0..7 select simple,
cantilever, fixed or propped beams, point then uniform for each support pair.
A single input selects single precision. A zero deflection gives NaN for
`span_ratio` and zero for `has_span_ratio`. Use one consistent unit system.
