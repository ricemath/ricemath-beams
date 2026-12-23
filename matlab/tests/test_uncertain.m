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
%!     if ~strcmp(row{4}, 'none'), continue; end
%!     values = sscanf(row{2}, '%f,').';
%!     deviations = sscanf(row{3}, '%f,').';
%!     expected = sscanf(row{5}, '%f,').';
%!     inputs = arrayfun(@(v, u) struct('value', v, 'std_dev', u), ...
%!                       values, deviations, 'UniformOutput', false);
%!     floor_error = 1e-45;
%!     if strncmp(row{1}, 'influence_', 10)
%!       call = str2func(['ricemath.beams.' row{1}]);
%!       result = call(inputs{:});
%!       plain = num2cell(values);
%!       nominal = call(plain{:});
%!     else
%!       parts = strsplit(row{1}, ':');
%!       kinds = {'simple_point', 'simple_uniform', '', 'simple_triangular', '', '', ...
%!                'cantilever_point', 'cantilever_uniform', 'cantilever_end_couple', '', ...
%!                'cantilever_triangular', '', 'fixed_uniform', '', 'propped_uniform'};
%!       kind = find(strcmp(kinds, parts{1})) - 1;
%!       n = 2 + ~isempty(strfind(parts{1}, '_point'));
%!       beam = [kind values(1:n) zeros(1, 4-n)];
%!       measured = struct('value', beam, 'std_dev', [0 deviations(1:n) zeros(1, 4-n)]);
%!       call = str2func(['ricemath.beams.' parts{2}]);
%!       result = call(measured, inputs{n+1:end});
%!       plain = num2cell(values(n+1:end));
%!       nominal = call(beam, plain{:});
%!       field = parts{3};
%!       if strcmp(parts{2}, 'extremes') && isempty(strfind(field, '_x'))
%!         field = [field '_value'];
%!       end
%!       result = result.(field); nominal = nominal.(field);
%!       floor_error = 64 * eps * max(abs(expected));
%!     end
%!     assert(typecast(result.value, 'uint64'), typecast(nominal, 'uint64'));
%!     assert(all(abs(result.gradient - expected) <= 1e-9 * abs(expected) + floor_error));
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

%!test
%! % Given a single measured input, when evaluated, then nominal bits match single.
%! r = ricemath.beams.influence_reaction_a(4, struct('value', single(2), 'std_dev', single(0.1)));
%! nominal = ricemath.beams.influence_reaction_a(single(4), single(2));
%! assert(isa(r.value, 'single'));
%! assert(typecast(r.value, 'uint32'), typecast(nominal, 'uint32'));
%! caught = false;
%! try
%!   ricemath.beams.influence_reaction_a(4, repmat(struct('value', 2, 'std_dev', 0.1), 1, 2));
%! catch err
%!   caught = true;
%!   assert(err.identifier, 'ricemath:beams:argument');
%! end
%! assert(caught);
%! [r, err] = ricemath.beams.influence_reaction_a(-1, struct('value', 2, 'std_dev', 0.1));
%! assert(isempty(r));
%! assert(err.field, 'span');
%! lastwarn('');
%! r = ricemath.beams.influence_reaction_a(4, struct('value', 3.9, 'std_dev', 0.1));
%! [message, identifier] = lastwarn();
%! assert(identifier, 'ricemath:beams:near_limit');
%! assert(~isempty(strfind(message, 'load_x')));

%!test
%! % Given an exact branch quantity, when only span is near its limit, then span is named.
%! lastwarn('');
%! r = ricemath.beams.influence_moment(struct('value', 0.1, 'std_dev', 0.1), 0.05, 0.05);
%! [message, identifier] = lastwarn();
%! assert(identifier, 'ricemath:beams:near_limit');
%! assert(~isempty(strfind(message, 'span')));
