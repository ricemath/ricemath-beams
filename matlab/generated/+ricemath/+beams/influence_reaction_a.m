function r = influence_reaction_a(span, load_x)
% INFLUENCE_REACTION_A  C library influence reaction a.
%   r = ricemath.beams.influence_reaction_a(span, load_x)
%   span: real array, units length
%   load_x: real array, units length
%   Scalars broadcast; array shape is kept. Any single input selects _f32.
%   Output: value; numeric output keeps the precision.
%   Errors: ricemath:beams:<kind name> with C detail; argument for bad inputs.
%
%   Copyright (c) 2026 Kevin J. Rice
    r = ricemath_beams_call('influence_reaction_a', span, load_x);
end
