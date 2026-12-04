% EXAMPLE  Reactions, response, influence, moving loads, and a recoverable error.
% Copyright (c) 2026 Kevin J. Rice
beam = [1 6 10 0 0];
r = ricemath.beams.reactions(beam);
fprintf('reactions %.12g %.12g\n', r.force_a, r.force_b);
r = ricemath.beams.at(beam, 3, 210e6, 8e-5);
fprintf('midspan %.12g %.12g\n', r.moment, r.deflection);
r = ricemath.beams.influence_reaction_a(single(8), 2);
fprintf('influence single %.12g\n', r);
r = ricemath.beams.moving_max_moment_at(8, 4, [10 20], 2);
fprintf('moving %.12g %.12g %.12g\n', r.value, r.section, r.front);
r = ricemath.beams.continuous_span_ends([4 3 0 0; 4 3 0 0]);
fprintf('span ends %.12g %.12g\n', r.moment_right(1), r.moment_right(2));
[~, err] = ricemath.beams.influence_reaction_a(-1, 0);
fprintf('error %.12g %s %s\n', err.status, err.kind_name, err.field);
