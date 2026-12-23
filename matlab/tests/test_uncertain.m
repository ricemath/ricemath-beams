function test_uncertain()
    % TEST_UNCERTAIN  Reference parity and measured input diagnostics.
    %   Copyright (c) 2026 Kevin J. Rice
    test('test_uncertain');
end

%!test
%! fid = fopen('tests/data/uncertain_reference.tsv', 'r');
%! assert(fid >= 0);
%! count = 0;
%! unwind_protect
%!   while true
%!     line = fgetl(fid);
%!     if ~ischar(line), break; end
%!     if isempty(line) || line(1) == '#', continue; end
%!     row = strsplit(line, sprintf('\t'));
%!     if ~strcmp(row{4}, 'none') || ~strncmp(row{1}, 'influence_', 10), continue; end
%!     values = sscanf(row{2}, '%f,').';
%!     deviations = sscanf(row{3}, '%f,').';
%!     expected = sscanf(row{5}, '%f,').';
%!     inputs = arrayfun(@(v, u) struct('value', v, 'std_dev', u), values, deviations, 'UniformOutput', false);
%!     call = str2func(['ricemath.beams.' row{1}]);
%!     result = call(inputs{:});
%!     plain = num2cell(values);
%!     assert(typecast(result.value, 'uint64'), typecast(call(plain{:}), 'uint64'));
%!     assert(all(abs(result.gradient - expected) <= 1e-9 * abs(expected) + 1e-45));
%!     sigma = str2double(row{6});
%!     assert(abs(result.std_dev - sigma) <= 1e-9 * sigma);
%!     count = count + 1;
%!   end
%! unwind_protect_cleanup
%!   fclose(fid);
%! end_unwind_protect
%! assert(count >= 30);

%!test
%! exact = struct('value', 2, 'std_dev', 0);
%! r = ricemath.beams.influence_reaction_a(4, exact);
%! assert(r.std_dev, 0);
%! for deviation = [-1 Inf NaN]
%!   caught = false;
%!   try
%!     ricemath.beams.influence_reaction_a(4, struct('value', 2, 'std_dev', deviation));
%!   catch err
%!     caught = true;
%!     assert(~isempty(strfind(err.message, 'std_dev')));
%!   end
%!   assert(caught);
%! end
%! lastwarn('');
%! r = ricemath.beams.influence_reaction_a(4, struct('value', 0.1, 'std_dev', 0.1));
%! [message, identifier] = lastwarn();
%! assert(identifier, 'ricemath:beams:near_limit');
%! assert(~isempty(strfind(message, 'load_x')));
%! lastwarn('');
%! r = ricemath.beams.influence_moment(4, 2, struct('value', 2, 'std_dev', 0.01));
%! [message, identifier] = lastwarn();
%! assert(identifier, 'ricemath:beams:near_limit');
%! [r, err] = ricemath.beams.influence_shear(4, 2, struct('value', 2, 'std_dev', 0.01));
%! assert(isempty(r));
%! assert(~isempty(strfind(err.reason, 'jump')));
%! r = ricemath.beams.at([0 4 2 3 0], struct('value', 2, 'std_dev', 0.01), 21, 3);
%! assert(isnan(r.shear));
%! assert(isfield(r.unavailable, 'shear'));
