function r = loaded_reactions(length, supports, loads)
% LOADED_REACTIONS  C library loaded reactions.
%   r = ricemath.beams.loaded_reactions(length, supports, loads)
%   length: real array, units length
%   supports: real array, units length
%   loads: real array, units length
%   Vectors: axles, spacings, couples (row or column; empty where C allows).
%   spans: N-by-4 [length w p a], 1 <= N <= 16; span index is zero-based.
%   beam: [kind args(1:4)]; loads: N-by-5 [kind args(1:4)].
%   Other inputs are scalars; buffer result fields are column vectors.
%   Scalars broadcast; shape and precision are kept. Any single input selects _f32.
%   Output: force_a, force_b, moment_a, moment_b (C field names for structs).
%   Errors: ricemath:beams:<kind name> with C detail; argument for bad inputs.
%   Copyright (c) 2026 Kevin J. Rice
    r = ricemath_beams_call('loaded_reactions', length, supports, loads);
end
