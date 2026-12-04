function r = influence_reaction_a(span, load_x)
% INFLUENCE_REACTION_A  Influence ordinate of the reaction at support A.
%   r = ricemath.beams.influence_reaction_a(span, load_x)
%
%   Inputs (real arrays; scalars broadcast; the input shape is kept):
%     span  length of the span (one length unit)
%     load_x  position of the unit load from the left end (same length unit)
%   Output:
%     r  the ordinate, a double array; a single input gives single (the _f32 export)
%   Errors:
%     ricemath:beams:<kind name> with the error detail text of the C library, for
%     example ricemath:beams:invalid_input; ricemath:beams:argument for a bad class.
%
%   Copyright (c) 2026 Kevin J. Rice
    r = ricemath_beams_call('influence_reaction_a', span, load_x);
end
