function failures = run_tests()
    % RUN_TESTS Run every MATLAB/Octave binding test and count failures.
    % Copyright (c) 2026 Kevin J. Rice
    failures = 0;
    files = dir(fullfile(fileparts(mfilename('fullpath')), 'test_*.m'));
    for index = 1:numel(files)
        file = fullfile(files(index).folder, files(index).name);
        [passed, total] = test(file, 'quiet');
        failures = failures + total - passed;
        if passed < total
            % Name the failing file in the log, then rerun it verbosely so the messages show.
            printf('FAILED: %s: %d of %d tests passed\n', files(index).name, passed, total);
            test(file, 'verbose');
        end
    end
end
