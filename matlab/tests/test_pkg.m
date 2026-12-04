function test_pkg(folder)
    % TEST_PKG  Build and install with all package state in a temporary interpreter.
    %   Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    if nargin == 0
        folder = tempname();
        mkdir(folder);
        cleanup = onCleanup(@() rmdir(folder, 's'));
        expression = sprintf('addpath(''%s''); test_pkg(''%s'');', ...
                             strrep(fileparts(mfilename('fullpath')), '''', ''''''), ...
                             strrep(folder, '''', ''''''));
        apostrophe = char(39);
        quoted = [apostrophe strrep(expression, apostrophe, ...
                                    [apostrophe '"' apostrophe '"' apostrophe]) apostrophe];
        [status, output] = system(['octave --no-gui --no-window-system --norc --quiet --eval ' ...
                                   quoted]);
        assert(status == 0, output);
        return
    end
    pkg('prefix', fullfile(folder, 'install'), fullfile(folder, 'arch'));
    pkg('local_list', fullfile(folder, 'packages'));
    addpath(fullfile(root, 'matlab/pkg'));
    mex_file = fullfile(root, 'target/matlab', ['ricemath_beams_mex.' mexext()]);
    rejected = false;
    try
        build_pkg(fullfile(root, 'matlab/pkg'), mex_file);
    catch err
        rejected = ~isempty(strfind(err.message, 'outside the repository'));
    end
    assert(rejected, 'builder accepted a repository output directory');
    archive = build_pkg(fullfile(folder, 'build'), mex_file);
    assert(exist(archive, 'file'), 2);
    [~, archive_name] = fileparts(archive);
    package_name = archive_name(1:end - 4);
    entries = dir(fullfile(folder, 'build'));
    assert(sort({entries.name}), sort({'.', '..', [package_name '.tar.gz']}));
    unpacked = fullfile(folder, 'unpacked');
    untar(archive, unpacked);
    staged = fullfile(unpacked, package_name);
    assert(fileread(fullfile(staged, 'DESCRIPTION')), ...
           fileread(fullfile(root, 'matlab/pkg/DESCRIPTION')));
    for licence = {'LICENSE-MIT', 'LICENSE-APACHE'}
        assert(fileread(fullfile(staged, licence{1})), fileread(fullfile(root, licence{1})));
    end
    index = fileread(fullfile(staged, 'INDEX'));
    for file = dir(fullfile(staged, 'inst/+ricemath/+beams/*.m'))'
        [~, name] = fileparts(file.name);
        assert(~isempty(strfind(index, [' ricemath.beams.' name sprintf('\n')])));
    end
    pkg('install', '-local', archive);
    pkg('load', 'ricemath-beams');
    installed = which('ricemath.beams.influence_reaction_a');
    assert(strncmp(installed, folder, numel(folder)));
    assert(strncmp(which('ricemath_beams_mex'), folder, numel(folder)));
    assert(ricemath.beams.influence_reaction_a(8, 2), 0.75);
    assert(ricemath.beams.influence_reaction_a(single(8), 2), single(0.75));
    pkg('unload', 'ricemath-beams');
    pkg('uninstall', '-local', 'ricemath-beams');
end

%!test
%! % Given a built MEX, when installed outside the tree, then pkg load and calls work.
%! test_pkg();
