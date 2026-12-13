function test_pages(document)
    % TEST_PAGES  Replay each user-page example and check the public sections.
    %   Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    if nargin == 0
        document = fileread(fullfile(root, 'docs/matlab.md'));
    end
    names = [ricemath.beams.functions(); {'version'; 'functions'}];
    parts = {'In plain words:', 'Call:', 'Inputs:', 'Result:', ...
             'Errors:', 'Example:', 'Method:'};
    for k = 1:numel(names)
        heading = ['### `' names{k} '`'];
        body = strsplit(document, heading);
        assert(numel(body) == 2, ['missing or repeated section ' names{k}]);
        body = regexp(body{2}, '\n### |\n## ', 'split');
        for j = 1:numel(parts)
            assert(~isempty(strfind(body{1}, ['**' parts{j} '**'])), ...
                   [names{k} ' missing ' parts{j}]);
        end
    end
    pattern = ['```matlab\n([^`]*?)```\n' ...
               '<!-- result of the program above -->\n```text\n([^`]*?)```'];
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
