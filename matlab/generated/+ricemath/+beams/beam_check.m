function [r, err] = beam_check(length, case_kind, a, load, e, i, extreme_fibre)
% BEAM_CHECK  C library beam check.
%   r = ricemath.beams.beam_check(length, case_kind, a, load, e, i, extreme_fibre)
%   length: real array, units length
%   case_kind: real array, units dimensionless (integer 0..7)
%   a: real array, units length
%   load: real array, units force for point cases, force/length for uniform cases
%   e: real array, units force/length^2
%   i: real array, units length^4
%   extreme_fibre: real array, units length
%   Scalars broadcast; shape and precision are kept. Any single input selects _f32.
%   Output: force_a, force_b, moment_a, moment_b, largest_shear, moment_value, moment_x, deflection_value, deflection_x, stress, span_ratio, has_span_ratio (C field names for structs).
%   Errors: ricemath:beams:<kind name> with C detail; argument for bad inputs.
%   Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
        [r, err] = ricemath_beams_call('beam_check', length, case_kind, a, load, e, i, extreme_fibre);
    else
        r = ricemath_beams_call('beam_check', length, case_kind, a, load, e, i, extreme_fibre);
    end
end
