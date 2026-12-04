function test_pkg()
    % TEST_PKG Install and load the archive without the repository binding paths.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    mex_file = which('ricemath_stability_mex');
    original_path = path();
    [prefix, archprefix] = pkg('prefix');
    local_list = pkg('local_list');
    temporary = tempname();
    mkdir(temporary);
    restore = onCleanup(@() restore_state(original_path, prefix, archprefix, ...
                                          local_list, temporary));
    addpath(fullfile(root, 'matlab', 'pkg'));
    archive = build_pkg(temporary, mex_file);
    assert(exist(archive, 'file'), 2);
    pkg('prefix', fullfile(temporary, 'installed'), fullfile(temporary, 'arch'));
    pkg('local_list', fullfile(temporary, 'packages'));
    pkg('install', '-local', archive);
    rmpath(fullfile(root, 'matlab', 'src'), fullfile(root, 'matlab', 'generated'), ...
           fileparts(mex_file));
    clear ricemath_stability_mex ricemath_stability_call;
    pkg('load', 'ricemath-stability');
    installed = which('ricemath_stability_mex');
    assert(strncmp(installed, temporary, length(temporary)));
    assert(ricemath.stability.euler_load(200000, 1e6, 3000) > 0);
    assert(isa(ricemath.stability.euler_load(single(200000), 1e6, 3000), 'single'));
    pair = ricemath.stability.plate_k_compression(1);
    assert(pair.out_k, 4);
    assert(pair.out_m, 1);
    pkg('uninstall', '-local', 'ricemath-stability');
end

function restore_state(original_path, prefix, archprefix, local_list, temporary)
    % RESTORE_STATE Restore Octave settings and remove only this test's scratch folder.
    pkg('prefix', prefix, archprefix);
    pkg('local_list', local_list);
    path(original_path);
    clear ricemath_stability_mex ricemath_stability_call;
    if exist(temporary, 'dir')
        rmdir(temporary, 's');
    end
end

%!test
%! % Given a built MEX, the archive installs and loads from a temporary prefix.
%! test_pkg();
