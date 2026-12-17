function test_stiffness()
    % TEST_STIFFNESS  Replay tests/data/stiffness.tsv through the MEX gateway in both precisions.
    %   run_tests() runs these Octave blocks.
    %   Copyright (c) 2026 Kevin J. Rice
    test('test_stiffness');
end

%!function [spans, sup, loads] = parse_case(f, cls)
%!  codes = struct('F', 0, 'P', 1, 'X', 2);
%!  kinds = struct('P', 0, 'C', 1, 'D', 2);
%!  sup = zeros(1, numel(f{3}));
%!  for k = 1:numel(f{3})
%!    sup(k) = codes.(f{3}(k));
%!  end
%!  parts = strsplit(f{4}, ';');
%!  spans = zeros(numel(parts), 3);
%!  loads = zeros(0, 6);
%!  for s = 1:numel(parts)
%!    p = strsplit(parts{s}, ':');
%!    spans(s, :) = [str2double(p{1}) str2double(p{2}) str2double(p{3})];
%!    for l = strsplit(p{4}, '|')
%!      q = strsplit(l{1}, ',');
%!      v = [str2double(q(2:end)) 0 0 0 0];
%!      loads(end + 1, :) = [s - 1 kinds.(q{1}) v(1:4)];
%!    end
%!  end
%!  spans = cast(spans, cls);
%!  loads = cast(loads, cls);
%!endfunction
%!function replay(cls, tol)
%!  root = fileparts(fileparts(fileparts(which('test_stiffness'))));
%!  lines = strsplit(strtrim(fileread(fullfile(root, 'tests/data/stiffness.tsv'))), "\n");
%!  cases = struct();
%!  scale = struct();
%!  count = 0;
%!  for n = 1:numel(lines)
%!    f = strsplit(lines{n}, "\t");
%!    if strcmp(f{1}, 'V')
%!      v = abs(str2double(f(5:8)));
%!      if isfield(scale, f{2})
%!        scale.(f{2}) = max(scale.(f{2}), v);
%!      else
%!        scale.(f{2}) = v;
%!      end
%!    end
%!  end
%!  for n = 1:numel(lines)
%!    f = strsplit(lines{n}, "\t");
%!    if strcmp(f{1}, 'C')
%!      cases.(f{2}) = f;
%!    elseif strcmp(f{1}, 'V')
%!      [spans, sup, loads] = parse_case(cases.(f{2}), cls);
%!      r = ricemath.beams.stiffness_at(spans, sup, loads, cast(str2double(f{3}), cls), ...
%!                                      cast(str2double(f{4}), cls));
%!      got = double([r.shear r.moment r.slope r.deflection]);
%!      want = str2double(f(5:8));
%!      assert(class(r.shear), cls);
%!      assert(all(abs(got - want) <= tol * scale.(f{2})), [f{2} ' ' f{4}]);
%!      count = count + 1;
%!    end
%!  end
%!  assert(count, 75);
%!endfunction
%!test
%! replay('double', 1e-11);
%!test
%! replay('single', 2e-4);
%!test
%! % Two equal spans, uniform load 3: interior moment -6, reactions 4.5, 15, 4.5.
%! spans = [4 1 1; 4 1 1];
%! loads = [0 2 0 4 3 3; 1 2 0 4 3 3];
%! r = ricemath.beams.stiffness_solve(spans, [1 1 1], loads);
%! assert(size(r.moment_b), [2 1]);
%! assert(r.moment_b(1), -6, 1e-12);
%! assert(r.force_a(1), 4.5, 1e-12);
%! assert(r.force_b(1) + r.force_a(2), 15, 1e-12);
%!test
%! % A load that names a missing span is an argument error; a bad node count is a C error.
%! id = '';
%! try
%!   ricemath.beams.stiffness_solve([4 1 1], [1 1], [3 2 0 4 3 3]);
%! catch err
%!   id = err.identifier;
%! end
%! assert(id, 'ricemath:beams:argument');
%! [r, e] = ricemath.beams.stiffness_solve([4 1 1], [1 1 1], zeros(0, 6));
%! assert(isempty(r));
%! assert(~isempty(e.kind_name));
