function test_part1()
    % TEST_PART1  Test the scalar/array gateway and generated namespace.
    %   run_tests() runs these Octave blocks.
    %   Copyright (c) 2026 Kevin J. Rice
    test('test_part1');
end

%!test
%! % Expected bits from Rust fixture_results (the influence cases): 3/4, 1/4, 1.
%! names = {'influence_reaction_a', 'influence_reaction_b', 'influence_moment'};
%! args = {{8, 2}, {8, 2}, {8, 4, 2}};
%! bits = {'3FE8000000000000', '3FD0000000000000', '3FF0000000000000'};
%! for k = 1:3
%!   r = feval(['ricemath.beams.' names{k}], args{k}{:});
%!   assert(typecast(r, 'uint64'), typecast(hex2num(bits{k}), 'uint64'));
%! end
%!test
%! r = ricemath.beams.influence_reaction_a(single(8), 2);
%! assert(class(r), 'single');
%! assert(typecast(r, 'uint32'), typecast(hex2num('3F400000', 'single'), 'uint32'));
%!test
%! x = [0 2; 4 8];
%! assert(ricemath.beams.influence_reaction_a(8, x), 1 - x / 8);
%! assert(ricemath.beams.influence_reaction_a([8 16; 4 8], [2 4; 1 2]), ones(2) * 0.75);
%!test
%! args = {{-1, 0}, {8, 1i}, {[8 8], [2; 2]}, {8, sparse(2)}};
%! kinds = {'invalid_input', 'argument', 'argument', 'argument'};
%! for k = 1:numel(args)
%!   id = '';
%!   try
%!     ricemath.beams.influence_reaction_a(args{k}{:});
%!   catch err
%!     id = err.identifier;
%!   end
%!   assert(id, ['ricemath:beams:' kinds{k}]);
%! end
%!test
%! root = fileparts(fileparts(fileparts(which('test_part1'))));
%! tok = regexp(fileread(fullfile(root, 'Cargo.toml')), 'version\s*=\s*"([^"]+)"', ...
%!              'tokens', 'once');
%! assert(ricemath.beams.version(), tok{1});
%! [status, text] = system(['python3 -I ' fullfile(root, 'tools/matlab/gen_mex.py') ' --list']);
%! assert(status, 0);
%! names = strsplit(strtrim(text));
%! assert(sort(ricemath.beams.functions()), sort(names(:)));
%! for k = 1:numel(names)
%!   assert(exist(fullfile(root, 'matlab/generated/+ricemath/+beams', [names{k} '.m']), 'file'), 2);
%! end
