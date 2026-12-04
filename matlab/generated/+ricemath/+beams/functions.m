function [r, err] = functions()
% FUNCTIONS  C library functions.
%   r = ricemath.beams.functions()

%   Scalars broadcast; shape and precision are kept. Any single input selects _f32.
%   Output: value (C field names for structs).
%   Errors: ricemath:beams:<kind name> with C detail; argument for bad inputs.
%   Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
        [r, err] = ricemath_beams_call('functions');
    else
        r = ricemath_beams_call('functions');
    end
end
