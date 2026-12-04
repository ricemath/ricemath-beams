function [r, err] = influence_deflection(span, section, load_x, e, i)
% INFLUENCE_DEFLECTION  C library influence deflection.
%   r = ricemath.beams.influence_deflection(span, section, load_x, e, i)
%   span: real array, units length
%   section: real array, units length
%   load_x: real array, units length
%   e: real array, units force/length^2
%   i: real array, units length^4
%   Scalars broadcast; shape and precision are kept. Any single input selects _f32.
%   Output: value (C field names for structs).
%   Errors: ricemath:beams:<kind name> with C detail; argument for bad inputs.
%   Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
        [r, err] = ricemath_beams_call('influence_deflection', span, section, load_x, e, i);
    else
        r = ricemath_beams_call('influence_deflection', span, section, load_x, e, i);
    end
end
