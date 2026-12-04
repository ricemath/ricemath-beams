function r = version()
% VERSION  Version of the C library.
%   v = ricemath.beams.version()
%
%   Copyright (c) 2026 Kevin J. Rice
    r = ricemath_beams_call('version');
end
