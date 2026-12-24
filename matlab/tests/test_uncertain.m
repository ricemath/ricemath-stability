function test_uncertain()
    % TEST_UNCERTAIN Check scalar struct inputs against the reference data and the error rules.
    % Copyright (c) 2026 Kevin J. Rice
    rows = strsplit(strtrim(fileread('tests/data/uncertain_reference.tsv')), '\n');
    bound = ricemath_stability_mex('functions');
    checked = 0;
    for line = 1:numel(rows)
        columns = strsplit(rows{line}, '\t');
        skip = rows{line}(1) == '#' || numel(columns) ~= 6 || ~strcmp(columns{4}, 'identity');
        if skip || ~any(strcmp(bound, columns{1}))
            continue
        end
        checked = checked + check_row(columns);
    end
    assert(checked > 20, 'many reference rows checked');
    check_exact();
    check_errors();
    check_warnings();
end

%!test
%! test_uncertain();

function count = check_row(columns)
    % CHECK_ROW Compare one reference row with the struct call and the plain call.
    values = str2double(strsplit(columns{2}, ','));
    devs = str2double(strsplit(columns{3}, ','));
    want = str2double(strsplit(columns{5}, ','));
    args = cell(1, numel(values));
    for index = 1:numel(values)
        args{index} = struct('value', values(index), 'std_dev', devs(index));
    end
    func = str2func(['ricemath.stability.' columns{1}]);
    got = func(args{:});
    plain = func(num2cell(values){:});
    if isstruct(plain)
        count = 0;
        return
    end
    assert(got.value == plain, 'nominal bits match the plain result');
    assert(within(got.std_dev, str2double(columns{6})), [columns{1} ' std_dev']);
    assert(all(arrayfun(@(k) within(got.gradient(k), want(k)), 1:numel(want))), ...
           [columns{1} ' gradient']);
    count = 1;
end

function ok = within(got, want)
    % WITHIN Relative comparison at the tolerance of the reference file.
    ok = abs(got - want) <= 1e-9 * max(abs(want), 1);
end

function check_exact()
    % CHECK_EXACT Exact inputs add no variance and plain calls keep their type.
    plain = ricemath.stability.euler_load(200000, 8, 4);
    assert(isnumeric(plain));
    mixed = ricemath.stability.euler_load(struct('value', 200000, 'std_dev', 0), 8, ...
                                          struct('value', 4, 'std_dev', 0));
    assert(mixed.std_dev == 0 && mixed.value == plain);
    assert(isempty(fieldnames(mixed.unavailable)));
end

function check_errors()
    % CHECK_ERRORS Struct arrays, bad deviations and core errors raise errors with reasons.
    func = @ricemath.stability.euler_load;
    expect_error(@() func(struct('value', {1, 2}, 'std_dev', {0, 0}), 8, 4), 'struct arrays');
    expect_error(@() func(struct('value', 1, 'std_dev', -1), 8, 4), 'std_dev');
    expect_error(@() func(struct('value', 1, 'std_dev', NaN), 8, 4), 'std_dev');
    expect_error(@() func(struct('value', 1, 'std_dev', Inf), 8, 4), 'std_dev');
    expect_error(@() func(struct('value', 1), 8, 4), 'std_dev');
    expect_error(@() func(struct('value', -1, 'std_dev', 0), 8, 4), 'invalid input');
    symmetric = @ricemath.stability.flexural_torsional_symmetric;
    expect_error(@() symmetric(100, 100, struct('value', 1, 'std_dev', 0.01)), 'jump');
end

function expect_error(call, text)
    % EXPECT_ERROR The call must fail and its message must contain the text.
    try
        call();
    catch caught
        assert(~isempty(strfind(caught.message, text)), caught.message);
        return
    end
    error('test_uncertain:no_error', 'Expected an error containing %s', text);
end

function check_warnings()
    % CHECK_WARNINGS Near a limit the result stays and the near_limit warning names the input.
    lastwarn('');
    result = ricemath.stability.euler_load(struct('value', 200000, 'std_dev', 1e9), 8, 4);
    [message, identifier] = lastwarn();
    assert(strcmp(identifier, 'ricemath:stability:near_limit'));
    assert(~isempty(strfind(message, 'input e')));
    assert(isfinite(result.value));
    lastwarn('');
    first = struct('value', 0.194013851784509, 'std_dev', 0.003);
    second = struct('value', 0.2, 'std_dev', 0.01);
    moments = ricemath.stability.amplification_end_moments(first, second);
    [~, identifier] = lastwarn();
    assert(strcmp(identifier, 'ricemath:stability:near_limit'));
    assert(moments.std_dev > 0 && isempty(fieldnames(moments.unavailable)));
end
