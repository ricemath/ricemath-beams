function test_pages(document)
    % TEST_PAGES  Replay each user-page example and check the public sections.
    %   Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    if nargin == 0
        document = fileread(fullfile(root, 'docs/matlab.md'));
    end
    names = [ricemath.beams.functions(); {'version'; 'functions'}];
    pattern = ['```matlab\n([^`]*?)```\n' ...
               '<!-- result of the program above -->\n```text\n([^`]*?)```'];
    parts = {'In plain words:', 'Call:', 'Inputs:', 'Result:', ...
             'Errors:', 'Example:', 'Method:'};
    for k = 1:numel(names)
        heading = ['### `' names{k} '`'];
        body = strsplit(document, heading);
        assert(numel(body) == 2, ['missing or repeated section ' names{k}]);
        body = regexp(body{2}, '\n### |\n## ', 'split');
        example = regexp(body{1}, pattern, 'tokens');
        assert(numel(example) == 1, [names{k} ' needs one checked example']);
        assert(~isempty(strfind(example{1}{1}, ['ricemath.beams.' names{k} '('])), ...
               [names{k} ' example calls the wrong function']);
        for j = 1:numel(parts)
            assert(~isempty(strfind(body{1}, ['**' parts{j} '**'])), ...
                   [names{k} ' missing ' parts{j}]);
        end
    end
    blocks = regexp(document, pattern, 'tokens');
    assert(numel(blocks) >= numel(names), 'missing function examples');
    for k = 1:numel(blocks)
        actual = evalc(blocks{k}{1});
        assert(strcmp(actual, blocks{k}{2}), sprintf('page example %d differs', k));
    end
end

%!test
%! % Given the user page, when examples run, then every function and output is checked.
%! test_pages();

%!test
%! % Given changed output, when replayed, then the documented program fails comparison.
%! root = fileparts(fileparts(fileparts(which('test_pages'))));
%! document = fileread(fullfile(root, 'docs/matlab.md'));
%! marker = '<!-- result of the program above -->';
%! changed = strrep(document, marker, [marker sprintf('\n```text\nchanged\n```')]);
%! caught = false;
%! try
%!   test_pages(changed);
%! catch err
%!   caught = true;
%!   assert(~isempty(strfind(err.message, 'page example')));
%! end
%! assert(caught, 'changed page output was accepted');
