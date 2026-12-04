function [r, err] = version()
% VERSION  C library version.
%   r = ricemath.beams.version()

%   Scalars broadcast; shape and precision are kept. Any single input selects _f32.
%   Output: value (C field names for structs).
%   Errors: ricemath:beams:<kind name> with C detail; argument for bad inputs.
%   Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
        [r, err] = ricemath_beams_call('version');
    else
        r = ricemath_beams_call('version');
    end
end
