function [r, err] = search_extremes(beam, e, i, couples)
% SEARCH_EXTREMES  C library search extremes.
%   r = ricemath.beams.search_extremes(beam, e, i, couples)
%   beam: real array, units length
%   e: real array, units force/length^2
%   i: real array, units length^4
%   couples: real array, units length
%   axles, spacings, couples: real vectors; empty where C allows.
%   spans: N-by-4 [length w p a], 1 <= N <= 16; span index is zero-based.
%   stiffness: spans N-by-3 [length e i]; supports 1-by-(N+1) node codes
%   (0 free, 1 pinned, 2 fixed); loads M-by-6 [span kind args(1:4)].
%   beam: [kind args(1:4)]; loads: N-by-5 [kind args(1:4)].
%   Other inputs are scalars; buffer result fields are column vectors.
%   Scalars broadcast; shape and precision are kept. Any single input selects _f32.
%   Output: moment_value, moment_x, deflection_value, deflection_x (C field names for structs).
%   Errors: ricemath:beams:<kind name> with C detail; argument for bad inputs.
%   Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
        [r, err] = ricemath_beams_call('search_extremes', beam, e, i, couples);
    else
        r = ricemath_beams_call('search_extremes', beam, e, i, couples);
    end
end
