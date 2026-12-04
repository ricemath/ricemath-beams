function [r, err] = influence_moment(span, section, load_x)
% INFLUENCE_MOMENT  C library influence moment.
%   r = ricemath.beams.influence_moment(span, section, load_x)
%   span: real array, units length
%   section: real array, units length
%   load_x: real array, units length
%   Scalars broadcast; shape and precision are kept. Any single input selects _f32.
%   Output: value (C field names for structs).
%   Errors: ricemath:beams:<kind name> with C detail; argument for bad inputs.
%   Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
        [r, err] = ricemath_beams_call('influence_moment', span, section, load_x);
    else
        r = ricemath_beams_call('influence_moment', span, section, load_x);
    end
end
