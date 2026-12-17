function [r, err] = moving_max_moment_at(span, section, axles, spacings)
% MOVING_MAX_MOMENT_AT  C library moving max moment at.
%   r = ricemath.beams.moving_max_moment_at(span, section, axles, spacings)
%   span: real array, units length
%   section: real array, units length
%   axles: real array, units length
%   spacings: real array, units length
%   axles, spacings, couples: real vectors; empty where C allows.
%   spans: N-by-4 [length w p a], 1 <= N <= 16; span index is zero-based.
%   stiffness: spans N-by-3 [length e i]; supports 1-by-(N+1) node codes
%   (0 free, 1 pinned, 2 fixed); loads M-by-6 [span kind args(1:4)].
%   beam: [kind args(1:4)]; loads: N-by-5 [kind args(1:4)].
%   Other inputs are scalars; buffer result fields are column vectors.
%   Scalars broadcast; shape and precision are kept. Any single input selects _f32.
%   Output: value, section, front (C field names for structs).
%   Errors: ricemath:beams:<kind name> with C detail; argument for bad inputs.
%   Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
        [r, err] = ricemath_beams_call('moving_max_moment_at', span, section, axles, spacings);
    else
        r = ricemath_beams_call('moving_max_moment_at', span, section, axles, spacings);
    end
end
