function r = version()
% VERSION  C library version.
%   r = ricemath.beams.version()

%   Scalars broadcast; array shape is kept. Any single input selects _f32.
%   Output: value; numeric output keeps the precision.
%   Errors: ricemath:beams:<kind name> with C detail; argument for bad inputs.
%
%   Copyright (c) 2026 Kevin J. Rice
    r = ricemath_beams_call('version');
end
