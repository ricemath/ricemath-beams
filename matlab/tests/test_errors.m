function test_errors()
    % TEST_ERRORS  Verify both public output forms for every core error kind.
    %   Copyright (c) 2026 Kevin J. Rice
    test('test_errors');
end

%!test
%! calls = {@() ricemath.beams.influence_reaction_a(-1, 0), ...
%!          @() ricemath.beams.moving_max_moment(8, [10 20], []), ...
%!          @() ricemath.beams.influence_moment(realmax, realmax / 2, realmax / 2)};
%! kinds = {'invalid_input', 'length_mismatch', 'no_value'};
%! for k = 1:numel(calls)
%!   [r, err] = calls{k}();
%!   assert(isempty(r));
%!   assert(err.kind_name, kinds{k});
%!   assert(mod(err.status, 256), k);
%!   caught = false;
%!   try
%!     r = calls{k}();
%!   catch thrown
%!     caught = true;
%!     assert(thrown.identifier, ['ricemath:beams:' kinds{k}]);
%!     assert(thrown.message, err.message);
%!   end
%!   assert(caught);
%! end
%!test
%! [r, err] = ricemath.beams.moving_max_moment(8, [10 20], []);
%! assert(err.field, 'spacings');
%! assert(err.expected, uint64(1));
%! assert(err.found, uint64(0));
%! assert(err.message, 'slice spacings has length 0, needed is 1');
%! [r, err] = ricemath.beams.influence_reaction_a(-1, 0);
%! assert(err.field, 'span');
%! assert(err.message, ['invalid input span: ' err.reason]);
%! assert(~isfield(err, 'expected'));
%! [r, err] = ricemath.beams.influence_reaction_a(8, 2);
%! assert(r, 0.75);
%! assert(isempty(err));
%!test
%! [r, err] = ricemath.beams.influence_reaction_a([8 -1], 2);
%! assert(isempty(r));
%! assert(err.field, 'span');
%! [r, err] = ricemath.beams.influence_reaction_a(single(-1), 0);
%! assert(err.kind_name, 'invalid_input');
