function r = influence_deflection(span, section, load_x, e, i)
% INFLUENCE_DEFLECTION  Influence ordinate of the deflection at a section.
%   r = ricemath.beams.influence_deflection(span, section, load_x, e, i)
%
%   Inputs (real arrays; scalars broadcast; the input shape is kept):
%     span  length of the span (one length unit)
%     section  position of the section from the left end (same length unit)
%     load_x  position of the unit load from the left end (same length unit)
%     e  modulus of elasticity (force per area)
%     i  second moment of area (length^4)
%   Output:
%     r  the ordinate, a double array; a single input gives single (the _f32 export)
%   Errors:
%     ricemath:beams:<kind name> with the error detail text of the C library, for
%     example ricemath:beams:invalid_input; ricemath:beams:argument for a bad class.
%
%   Copyright (c) 2026 Kevin J. Rice
    r = ricemath_beams_call('influence_deflection', span, section, load_x, e, i);
end
