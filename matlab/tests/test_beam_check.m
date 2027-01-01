function test_beam_check()
    % TEST_BEAM_CHECK  Replay the saved Rust beam check fields.
    %   run_tests() runs these Octave blocks.
    %   Copyright (c) 2026 Kevin J. Rice
    test('test_beam_check');
end

%!test
%! % Given saved Rust results, when beam_check runs, then all stored fields have the same bits.
%! root = fileparts(fileparts(fileparts(which('test_beam_check'))));
%! lines = strsplit(fileread(fullfile(root, 'tests/data/plain_api.txt')), '\n');
%! fields.reactions = {'force_a', 'force_b', 'moment_a', 'moment_b'};
%! fields.extremes = {'moment_value', 'moment_x', 'deflection_value', 'deflection_x'};
%! fields.stress = {'largest_shear', 'stress'};
%! count = 0;
%! for n = 1:numel(lines)
%!   token = regexp(lines{n}, '^bits beam_check::(\w+) f64 case=(\d+) (.*)$', 'tokens', 'once');
%!   if isempty(token)
%!     continue;
%!   end
%!   k = str2double(token{2});
%!   r = ricemath.beams.beam_check(10 + k, 1, 0, 2.5 + k, 2100 + k, 3.25 + k, 3 + k);
%!   bits = strsplit(token{3});
%!   names = fields.(token{1});
%!   for j = 1:numel(names)
%!     assert(typecast(r.(names{j}), 'uint64'), typecast(hex2num(bits{j}), 'uint64'));
%!   end
%!   count = count + 1;
%! end
%! assert(count, 9);
%!test
%! r = ricemath.beams.beam_check(4, 1, 0, 0, 1, 1, 1);
%! assert(r.has_span_ratio, 0);
%! assert(isnan(r.span_ratio));
%! [~, err] = ricemath.beams.beam_check(0, 1, 0, 1, 1, 1, 1);
%! assert(~isempty(err));
