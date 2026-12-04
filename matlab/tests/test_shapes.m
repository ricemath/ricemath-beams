function test_shapes()
    % TEST_SHAPES  Test slice inputs, caller buffers, and C error identifiers.
    %   run_tests() runs these Octave blocks.
    %   Copyright (c) 2026 Kevin J. Rice
    test(test_shapes);
end

%!test
%! r = ricemath.beams.moving_max_moment_at(8, 4, 10, []);
%! assert(r.value, 20);
%!test
%! r = ricemath.beams.moving_max_moment(8, 10, []);
%! assert(r.value, 20);
%!test
%! r = ricemath.beams.search_extremes([1 8 3 0 0], 1, 1, []);
%! assert(r.moment_value, 24);
%!test
%! r = ricemath.beams.continuous_span_ends([4 3 0 0; 4 3 0 0]);
%! assert(size(r.moment_right), [2 1]);
%! assert(r.moment_right, [-6; 0]);
%!test
%! r = ricemath.beams.continuous_at([4 3 0 0; 4 3 0 0], 0, 4, 1, 1);
%! assert(r.moment, -6);
%!test
%! r = ricemath.beams.continuous_extremes([4 3 0 0; 4 3 0 0], 1, 1);
%! assert(size(r.moment_value), [2 1]);
%!test
%! id = '';
%! try
%!   ricemath.beams.moving_max_moment(8, [10 20], []);
%! catch err
%!   id = err.identifier;
%! end
%! assert(id, 'ricemath:beams:length_mismatch');
