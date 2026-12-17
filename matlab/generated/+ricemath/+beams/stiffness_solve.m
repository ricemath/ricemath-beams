function [r, err] = stiffness_solve(spans, supports, loads)
% STIFFNESS_SOLVE  C library stiffness solve.
%   r = ricemath.beams.stiffness_solve(spans, supports, loads)
%   spans: real array, units length
%   supports: real array, units length
%   loads: real array, units length
%   axles, spacings, couples: real vectors; empty where C allows.
%   spans: N-by-4 [length w p a], 1 <= N <= 16; span index is zero-based.
%   stiffness: spans N-by-3 [length e i]; supports 1-by-(N+1) node codes
%   (0 free, 1 pinned, 2 fixed); loads M-by-6 [span kind args(1:4)].
%   beam: [kind args(1:4)]; loads: N-by-5 [kind args(1:4)].
%   Other inputs are scalars; buffer result fields are column vectors.
%   Scalars broadcast; shape and precision are kept. Any single input selects _f32.
%   Output: force_a, force_b, moment_a, moment_b, deflection_a, slope_a, deflection_b, slope_b (C field names for structs).
%   Errors: ricemath:beams:<kind name> with C detail; argument for bad inputs.
%   Copyright (c) 2026 Kevin J. Rice
    if nargout > 1
        [r, err] = ricemath_beams_call('stiffness_solve', spans, supports, loads);
    else
        r = ricemath_beams_call('stiffness_solve', spans, supports, loads);
    end
end
