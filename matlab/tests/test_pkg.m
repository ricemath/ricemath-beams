function test_pkg()
    % TEST_PKG  Build, install, and call only the temporary installed package.
    %   Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    old_path = path();
    [old_prefix, old_arch] = pkg('prefix');
    old_list = pkg('local_list');
    folder = tempname();
    mkdir(folder);
    cleanup = onCleanup(@() restore_package(folder, old_path, old_prefix, old_arch, old_list));
    addpath(fullfile(root, 'matlab/pkg'));
    mex_file = which('ricemath_beams_mex');
    archive = build_pkg(fullfile(folder, 'build'), mex_file);
    assert(exist(archive, 'file'), 2);
    pkg('prefix', fullfile(folder, 'install'), fullfile(folder, 'arch'));
    pkg('local_list', fullfile(folder, 'packages'));
    pkg('install', '-local', archive);
    rmpath(fullfile(root, 'matlab/src'), fullfile(root, 'matlab/generated'), ...
           fileparts(mex_file));
    clear ricemath_beams_mex;
    pkg('load', 'ricemath-beams');
    installed = which('ricemath.beams.influence_reaction_a');
    assert(strncmp(installed, folder, numel(folder)));
    assert(strncmp(which('ricemath_beams_mex'), folder, numel(folder)));
    assert(ricemath.beams.influence_reaction_a(8, 2), 0.75);
    assert(ricemath.beams.influence_reaction_a(single(8), 2), single(0.75));
    pkg('unload', 'ricemath-beams');
    pkg('uninstall', '-local', 'ricemath-beams');
end

function restore_package(folder, old_path, old_prefix, old_arch, old_list)
    % Restore session settings and remove only this test's temporary folder.
    clear ricemath_beams_mex;
    path(old_path);
    pkg('prefix', old_prefix, old_arch);
    pkg('local_list', old_list);
    if exist(folder, 'dir')
        rmdir(folder, 's');
    end
end

%!test
%! % Given a built MEX, when installed outside the tree, then pkg load and calls work.
%! test_pkg();
