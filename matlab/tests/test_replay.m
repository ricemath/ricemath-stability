function test_replay()
    % TEST_REPLAY Compare every bound native row through the public namespace.
    % Copyright (c) 2026 Kevin J. Rice
    path = getenv('RICEMATH_STABILITY_RESULTS');
    assert(~isempty(path), 'RICEMATH_STABILITY_RESULTS must name the native results file');
    names = regexp(fileread('wasm/src/lib.rs'), 'c"([^"]+)" [vp] ', 'tokens');
    names = cellfun(@(item) item{1}, names, 'UniformOutput', false);
    bound = ricemath_stability_mex('functions');
    rows = strsplit(strtrim(fileread(path)), '\n');
    seen = false(2, numel(names));
    count = 0;
    replayed = 0;
    differences = 0;
    expected = -1;
    for line = 1:numel(rows)
        assert(expected < 0, 'Data after END');
        if strncmp(rows{line}, 'END ', 4)
            assert(~isempty(regexp(rows{line}, '^END [0-9]+$', 'once')), 'Bad END');
            expected = str2double(rows{line}(5:end));
            continue
        end
        columns = strsplit(rows{line}, '\t', 'collapsedelimiters', false);
        assert(numel(columns), 8);
        assert(strcmp(columns{1}, 'R'));
        assert(any(strcmp(columns{2}, {'f64', 'f32'})));
        assert(~isempty(regexp(columns{3}, '^[0-9]+$', 'once')), 'Bad function id');
        id = str2double(columns{3}) + 1;
        assert(id >= 1 && id <= numel(names));
        seen(1 + strcmp(columns{2}, 'f32'), id) = true;
        count = count + 1;
        args = decode(columns{5});
        decode(columns{6});
        if ~any(strcmp(bound, names{id}))
            continue
        end
        replayed = replayed + 1;
        if ~replay_row(names{id}, columns, args)
            if differences < 10
                fprintf('Difference at line %d, function %s (%s)\n', ...
                        line, names{id}, columns{4});
            end
            differences = differences + 1;
        end
    end
    fprintf('MATLAB replay: %d rows, %d replayed, %d unbound, %d differences\n', ...
            count, replayed, count - replayed, differences);
    assert(count == expected, 'END count');
    check_coverage(names, bound, seen);
    assert(differences == 0, 'Native fixture differences');
end

function values = decode(text)
    % DECODE A dash means no values, never a hexadecimal number.
    values = [];
    if ~strcmp(text, '-')
        assert(~isempty(regexp(text, '^[0-9a-f]{16}(,[0-9a-f]{16})*$', 'once')), ...
               'Bad result bits');
        values = hex2num(char(strsplit(text, ',')));
    end
end

function same = replay_row(name, columns, values)
    % REPLAY_ROW Preserve f32 selection and widen results exactly as the producer does.
    if strcmp(columns{2}, 'f32')
        values = single(values);
    end
    args = num2cell(values(:)');
    [result, err] = feval(['ricemath.stability.' name], args{:});
    status = 0;
    field = '-';
    bits = '-';
    if isempty(err)
        if isstruct(result)
            result = [result.out_k; result.out_m];
        end
        bits = strjoin(cellstr(num2hex(double(result(:))))', ',');
    else
        status = err.status;
        assert(isempty(result));
        if isfield(err, 'field')
            field = err.field;
        end
    end
    same = strcmp(bits, columns{6}) && status == str2double(columns{7}) && ...
           strcmp(field, columns{8});
end

function check_coverage(names, bound, seen)
    % CHECK_COVERAGE Freeze the initial binding gaps until a later owner-approved row.
    unbound = {'amplification_fixed_point_load', 'amplification_fixed_uniform_end', ...
               'amplification_fixed_uniform_mid', 'deflection_amplification_fixed_point_load', ...
               'deflection_amplification_fixed_uniform_load', ...
               'deflection_amplification_point_load', 'deflection_amplification_uniform_load', ...
               'euler_load_foundation', 'g_for_k_braced', 'g_for_k_sway', ...
               'ltb_moment_monosymmetric', 'plate_k_compression_clamped', ...
               'plate_k_compression_free_edge', 'secant_max_stress_unequal', ...
               'secant_yield_stress_unequal', 'stability_functions', 'stepped_column_factor', ...
               'tangent_modulus', 'tangent_modulus_stress'};
    assert(setdiff(names, bound), unbound);
    assert(setdiff(bound, names), cell(0, 1));
    for precision = 1:2
        missing = setdiff(bound, names(seen(precision, :)));
        assert(isempty(missing), ['Functions without rows: ' strjoin(missing, ', ')]);
    end
    fprintf('Functions without bindings: %s\n', strjoin(unbound, ', '));
    fprintf('Bound functions without rows: none\n');
end

%!test
%! % Given native results, every bound row matches status, bits and the detail field.
%! test_replay();

%!test
%! % Given an unset results variable, fail with its name and restore the environment.
%! previous = getenv('RICEMATH_STABILITY_RESULTS');
%! unwind_protect
%!     setenv('RICEMATH_STABILITY_RESULTS', '');
%!     fail('test_replay()', 'RICEMATH_STABILITY_RESULTS');
%! unwind_protect_cleanup
%!     setenv('RICEMATH_STABILITY_RESULTS', previous);
%! end_unwind_protect
