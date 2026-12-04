function test_pkg(mex_file)
    % TEST_PKG Install and load the archive without the repository binding paths.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    if nargin == 0
        mex_file = which('ricemath_stability_mex');
        command = sprintf(['octave --no-gui --no-window-system --norc --quiet ' ...
                           '--eval "addpath(''%s''); test_pkg(''%s'');"'], ...
                          fileparts(mfilename('fullpath')), mex_file);
        [status, output] = system(command);
        assert(status == 0, output);
        return
    end
    temporary = tempname();
    mkdir(temporary);
    cleanup = onCleanup(@() rmdir(temporary, 's'));
    addpath(fullfile(root, 'matlab', 'pkg'));
    fail('build_pkg(root, mex_file)', 'Package output must be outside the checkout');
    archive = build_pkg(temporary, mex_file);
    contents = dir(temporary);
    assert(numel(contents), 3); % Only the archive and the two directory entries remain.
    assert(exist(archive, 'file'), 2);
    unpacked = fullfile(temporary, 'unpacked');
    untar(archive, unpacked);
    version = regexp(fileread(fullfile(root, 'Cargo.toml')), ...
                     'version = "([^"]+)"', 'tokens', 'once');
    package_root = fullfile(unpacked, ['ricemath-stability-' version{1}]);
    description = fileread(fullfile(package_root, 'DESCRIPTION'));
    for entry = {'Name: ricemath-stability', ['Version: ' version{1}], ...
                 'License: MIT OR Apache-2.0', 'Depends: octave (>= 8.0.0)'}
        assert(any(strcmp(strsplit(description, '\n'), entry{1})), ...
               ['Missing package metadata: ' entry{1}]);
    end
    copyright = regexp(fileread(fullfile(root, 'LICENSE-MIT')), ...
                       'Copyright[^\n]+', 'match', 'once');
    for field = {'Author: ', 'Maintainer: '}
        assert(~isempty(strfind(description, [field{1} copyright])));
    end
    for license = {'LICENSE-MIT', 'LICENSE-APACHE'}
        assert(fileread(fullfile(package_root, license{1})), ...
               fileread(fullfile(root, license{1})));
    end
    [status, listing] = system('python3 -I tools/matlab/gen_mex.py --list');
    assert(status, 0);
    index_text = fileread(fullfile(package_root, 'INDEX'));
    for name = [strsplit(strtrim(listing), '\n'), {'version'}]
        assert(~isempty(strfind(index_text, ['ricemath.stability.' name{1}])));
    end
    pkg('prefix', fullfile(temporary, 'installed'), fullfile(temporary, 'arch'));
    pkg('local_list', fullfile(temporary, 'packages'));
    pkg('install', '-local', archive);
    pkg('load', 'ricemath-stability');
    installed = which('ricemath_stability_mex');
    assert(strncmp(installed, [temporary filesep()], length(temporary) + 1));
    wrapper = which('ricemath.stability.euler_load');
    assert(strncmp(wrapper, [temporary filesep()], length(temporary) + 1));
    assert(ricemath.stability.euler_load(200000, 1e6, 3000) > 0);
    assert(isa(ricemath.stability.euler_load(single(200000), 1e6, 3000), 'single'));
    pair = ricemath.stability.plate_k_compression(1);
    assert(pair.out_k, 4);
    assert(pair.out_m, 1);
    pkg('uninstall', '-local', 'ricemath-stability');
end

%!test
%! % Given a built MEX, the archive installs and loads from a temporary prefix.
%! test_pkg();
