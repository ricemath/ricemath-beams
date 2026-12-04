function test_docs(document)
    % TEST_DOCS  Check the documented source, output lines, and public function names.
    %   Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    if nargin == 0
        document = fileread(fullfile(root, 'docs/matlab.md'));
    end
    marker = '<!-- expected output of matlab/examples/example.m -->';
    source = regexp(document, '```matlab\n([^`]*?)```', 'tokens');
    script = fileread(fullfile(root, 'matlab/examples/example.m'));
    assert(any(cellfun(@(block) strcmp(block{1}, script), source)), ...
           'document MATLAB block differs from matlab/examples/example.m');
    block = regexp(document, [marker '\s*```text\n([^`]*?)```'], 'tokens', 'once');
    assert(~isempty(block), 'document expected output block is missing');
    actual = evalc(script);
    expected_lines = strsplit(block{1}, '\n', 'collapsedelimiters', false);
    actual_lines = strsplit(actual, '\n', 'collapsedelimiters', false);
    shared_lines = min(numel(actual_lines), numel(expected_lines));
    for k = 1:shared_lines
        assert(strcmp(actual_lines{k}, expected_lines{k}), ...
               sprintf('example output line %d: expected "%s", got "%s"', ...
                       k, expected_lines{k}, actual_lines{k}));
    end
    assert(numel(actual_lines) == numel(expected_lines), ...
           sprintf('example output line %d: expected %d lines, got %d', ...
                   shared_lines + 1, numel(expected_lines), numel(actual_lines)));
    [status, names] = system(['python3 -I "' fullfile(root, 'tools/matlab/gen_mex.py') ...
                              '" --list']);
    assert(status, 0);
    for name = strsplit(strtrim(names))
        assert(~isempty(strfind(document, ['ricemath.beams.' name{1} '('])), ...
               ['document missing function ' name{1}]);
    end
end

%!test
%! % Given the guide, when the example runs, then its source and output match.
%! test_docs();

%!test
%! % Given changed or extra output, when checked, then the diagnostic names the line.
%! root = fileparts(fileparts(fileparts(which('test_docs'))));
%! document = fileread(fullfile(root, 'docs/matlab.md'));
%! marker = '<!-- expected output of matlab/examples/example.m -->';
%! offset = strfind(document, marker);
%! fences = strfind(document(offset:end), '```') + offset - 1;
%! start = fences(1) + 8;
%! finish = fences(2);
%! output = document(start:finish - 1);
%! missing_line = numel(strsplit(output, '\n', 'collapsedelimiters', false)) + 1;
%! changes = {[document(1:start - 1) 'changed ' document(start:end)], ...
%!            [document(1:finish - 1) sprintf('\n') document(finish:end)]};
%! lines = [1 missing_line];
%! for k = 1:numel(changes)
%!   caught = false;
%!   try
%!     test_docs(changes{k});
%!   catch err
%!     caught = true;
%!     assert(~isempty(strfind(err.message, sprintf('example output line %d:', lines(k)))));
%!   end
%!   assert(caught, 'changed expected output was accepted');
%! end
