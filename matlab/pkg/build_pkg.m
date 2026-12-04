function archive = build_pkg(out_dir, mex_file)
    % BUILD_PKG Stage a host-specific Octave package entirely under out_dir.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    assert(exist(mex_file, 'file') ~= 0, 'MEX file does not exist');
    description = fullfile(root, 'matlab', 'pkg', 'DESCRIPTION');
    version = regexp(fileread(description), 'Version: ([^\n]+)', 'tokens', 'once');
    name = ['ricemath-stability-' strtrim(version{1})];
    if ~exist(out_dir, 'dir')
        mkdir(out_dir);
    end
    out_dir = canonicalize_file_name(out_dir);
    scratch = tempname(out_dir);
    mkdir(scratch);
    cleanup = onCleanup(@() rmdir(scratch, 's'));
    stage = fullfile(scratch, name);
    mkdir(stage);
    copyfile(fullfile(root, 'matlab', 'src'), fullfile(stage, 'inst'));
    copyfile(fullfile(root, 'matlab', 'generated', '+ricemath'), ...
             fullfile(stage, 'inst', '+ricemath'));
    copyfile(mex_file, fullfile(stage, 'inst', ['ricemath_stability_mex.' mexext()]));
    copyfile(description, fullfile(stage, 'DESCRIPTION'));
    copyfile(fullfile(root, 'LICENSE-MIT'), fullfile(stage, 'COPYING'));
    copyfile(fullfile(root, 'LICENSE-MIT'), fullfile(stage, 'LICENSE-MIT'));
    copyfile(fullfile(root, 'LICENSE-APACHE'), fullfile(stage, 'LICENSE-APACHE'));
    generator = fullfile(root, 'tools', 'matlab', 'gen_mex.py');
    [status, listing] = system(['python3 -I "' generator '" --list']);
    assert(status == 0, 'Cannot list generated bindings');
    index = fopen(fullfile(stage, 'INDEX'), 'w');
    assert(index >= 0, 'Cannot write package INDEX');
    close_index = onCleanup(@() fclose(index));
    fprintf(index, 'ricemath-stability >> Elastic stability through the C library\n');
    fprintf(index, 'Mechanics\n');
    names = [strsplit(strtrim(listing), '\n'), {'version'}];
    for entry = 1:numel(names)
        fprintf(index, '  ricemath.stability.%s\n', names{entry});
    end
    clear close_index;
    archive = fullfile(out_dir, [name '.tar.gz']);
    tar(archive, {name}, scratch);
end
