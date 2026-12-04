function test_part1()
    % TEST_PART1  Octave tests of the MEX gateway and the generated wrappers (part 1).
    %   Run by run_tests. Expected bits: exact binary fractions of the closed form of each
    %   influence ordinate (3/4, 1/4 and 1), the same bits as the C library gives.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    test('test_part1');
end

%!test
%! % three functions of different closed forms give the Rust bits
%! assert(typecast(ricemath.beams.influence_reaction_a(8, 2), 'uint64'), ...
%!        typecast(hex2num('3FE8000000000000'), 'uint64'));
%! assert(typecast(ricemath.beams.influence_reaction_b(8, 2), 'uint64'), ...
%!        typecast(hex2num('3FD0000000000000'), 'uint64'));
%! assert(typecast(ricemath.beams.influence_moment(8, 4, 2), 'uint64'), ...
%!        typecast(hex2num('3FF0000000000000'), 'uint64'));

%!test
%! % single input calls the f32 export and gives single
%! r = ricemath.beams.influence_reaction_a(single(8), single(2));
%! assert(class(r), 'single');
%! assert(typecast(r, 'uint32'), typecast(hex2num('3F400000', 'single'), 'uint32'));

%!test
%! % broadcast keeps the shape of the array input
%! x = [0 2; 4 8];
%! r = ricemath.beams.influence_reaction_a(8, x);
%! assert(size(r), size(x));
%! assert(r, 1 - x / 8);

%!test
%! % one invalid input throws its identifier
%! id = '';
%! try
%!   ricemath.beams.influence_reaction_a(-1, 0);
%! catch err
%!   id = err.identifier;
%! end
%! assert(id, 'ricemath:beams:invalid_input');

%!test
%! % a complex input is refused before the C call
%! id = '';
%! try
%!   ricemath.beams.influence_reaction_a(8, 1i);
%! catch err
%!   id = err.identifier;
%! end
%! assert(id, 'ricemath:beams:argument');

%!test
%! % the version equals the version of Cargo.toml
%! root = fileparts(fileparts(fileparts(which('test_part1'))));
%! text = fileread(fullfile(root, 'Cargo.toml'));
%! tok = regexp(text, 'version\s*=\s*"([^"]+)"', 'tokens', 'once');
%! assert(ricemath.beams.version(), tok{1});

%!test
%! % every name of gen_mex.py --list has a wrapper
%! names = ricemath.beams.functions();
%! assert(numel(names) > 0);
%! dirs = fullfile(fileparts(fileparts(which('test_part1'))), 'generated', '+ricemath', '+beams');
%! for k = 1:numel(names)
%!   assert(exist(fullfile(dirs, [names{k} '.m']), 'file'), 2);
%! end

%!test
%! % matching array dimensions allow elementwise evaluation
%! spans = [8 16; 4 8];
%! positions = [2 4; 1 2];
%! assert(ricemath.beams.influence_reaction_a(spans, positions), ones(2) * 0.75);

%!test
%! % equal element counts with different shapes must be rejected
%! id = '';
%! try
%!   ricemath.beams.influence_reaction_a([8 8], [2; 2]);
%! catch err
%!   id = err.identifier;
%! end
%! assert(id, 'ricemath:beams:argument');
