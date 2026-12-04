function archive = build_pkg(out_dir, mex_file)
    % BUILD_PKG  Stage an Octave binary package outside the repository.
    %   archive = build_pkg(out_dir, mex_file); use the MEX for the target Octave ABI.
    %   Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    root = canonicalize_file_name(root);
    out_dir = external_path(out_dir, root);
    assert(exist(mex_file, 'file') == 3 || exist(mex_file, 'file') == 2, ...
           'build_pkg: MEX file does not exist');
    description = fileread(fullfile(root, 'matlab/pkg/DESCRIPTION'));
    version = regexp(description, '(?m)^Version: ([^\n]+)', 'tokens', 'once');
    cargo = fileread(fullfile(root, 'Cargo.toml'));
    core_version = regexp(cargo, 'version\s*=\s*"([^"]+)"', 'tokens', 'once');
    assert(strcmp(version{1}, core_version{1}), 'package version differs from Cargo.toml');
    generator = fullfile(root, 'tools/matlab/gen_mex.py');
    [status, names] = system(['python3 -I ' shell_quote(generator) ' --list']);
    assert(status == 0, 'cannot list generated functions');
    if ~exist(out_dir, 'dir')
        [ok, message] = mkdir(out_dir);
        assert(ok, message);
    end
    staging = tempname(out_dir);
    mkdir(staging);
    cleanup = onCleanup(@() rmdir(staging, 's'));
    name = ['ricemath-beams-' version{1}];
    package = fullfile(staging, name);
    inst = fullfile(package, 'inst');
    mkdir(inst);
    copyfile(fullfile(root, 'matlab/src/*'), inst);
    copyfile(fullfile(root, 'matlab/generated/+ricemath'), fullfile(inst, '+ricemath'));
    copyfile(mex_file, fullfile(inst, ['ricemath_beams_mex.' mexext()]));
    copyfile(fullfile(root, 'matlab/pkg/DESCRIPTION'), package);
    copyfile(fullfile(root, 'LICENSE-MIT'), package);
    copyfile(fullfile(root, 'LICENSE-APACHE'), package);
    copyfile(fullfile(root, 'LICENSE-MIT'), fullfile(package, 'COPYING'));
    index = fopen(fullfile(package, 'INDEX'), 'w');
    assert(index >= 0, 'cannot write package INDEX');
    close_index = onCleanup(@() fclose(index));
    fprintf(index, 'ricemath-beams >> Euler-Bernoulli beam analysis\nBeams\n');
    for item = [strsplit(strtrim(names)), {'version', 'functions'}]
        fprintf(index, ' ricemath.beams.%s\n', item{1});
    end
    clear close_index;
    archive = fullfile(out_dir, [name '.tar.gz']);
    tar(archive, {name}, staging);
end

function resolved = external_path(folder, root)
    % Resolve existing ancestors before creating anything, including symlink aliases.
    folder = make_absolute_filename(folder);
    suffix = {};
    while ~exist(folder, 'dir')
        [folder, leaf] = fileparts(folder);
        assert(~isempty(leaf), 'build_pkg: invalid output directory');
        suffix = [{leaf}, suffix];
    end
    resolved = fullfile(canonicalize_file_name(folder), suffix{:});
    assert(~strcmp(resolved, root) && ...
           ~strncmp(resolved, [root filesep()], numel(root) + 1), ...
           'build_pkg: output directory must be outside the repository');
end

function quoted = shell_quote(value)
    % Quote a filesystem path for the shell without expansion.
    apostrophe = char(39);
    quoted = [apostrophe strrep(value, apostrophe, [apostrophe '"' apostrophe '"' ...
                                                    apostrophe]) apostrophe];
end
