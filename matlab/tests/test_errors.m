function test_errors()
    % TEST_ERRORS Check throwing and returned errors against core Display messages.
    % Copyright (c) 2026 Kevin J. Rice
    rows = strsplit(strtrim(fileread(getenv('RICEMATH_STABILITY_RESULTS'))), '\n');
    native = regexp(fileread('wasm/src/lib.rs'), 'c"([^"]+)" [vp] ', 'tokens');
    native = cellfun(@(item) item{1}, native, 'UniformOutput', false);
    bound = ricemath_stability_mex('functions');
    seen = false(2, 3);
    for index = 1:numel(rows) - 1
        columns = strsplit(rows{index}, '\t');
        kind = mod(str2double(columns{7}), 256);
        name = native{str2double(columns{3}) + 1};
        if kind == 0 || ~any(strcmp(bound, name))
            continue
        end
        assert(any(kind == [1, 2, 3]), 'New bound fixture error kind needs an error-form test');
        precision = 1 + strcmp(columns{2}, 'f32');
        if seen(precision, kind)
            continue
        end
        values = hex2num(char(strsplit(columns{5}, ',')));
        if precision == 2
            values = single(values);
        end
        args = num2cell(values(:)');
        [result, err] = feval(['ricemath.stability.' name], args{:});
        assert(isempty(result));
        assert(err.status, str2double(columns{7}));
        try
            feval(['ricemath.stability.' name], args{:});
            error('test:missing', 'Expected a fixture error');
        catch fault
            assert(fault.identifier, ['ricemath:stability:' err.kind_name]);
            assert(fault.message, err.message);
        end
        seen(precision, kind) = true;
    end
    assert(all(seen(:)), 'Fixture error-kind coverage changed');
end

%!test
%! % Given fixture errors, both output forms agree for every bound kind and precision.
%! test_errors();

%!test
%! % Given invalid inputs, both public output forms preserve C detail and Display text.
%! for precision = {@double, @single}
%!     cast_value = precision{1};
%!     [result, err] = ricemath.stability.euler_load(cast_value(-1), 1, 1);
%!     assert(isempty(result));
%!     assert(err.status, 257);
%!     assert(err.kind_name, 'invalid_input');
%!     assert(err.field, 'e');
%!     assert(err.reason, 'must be finite and greater than 0');
%!     assert(err.message, 'invalid input e: must be finite and greater than 0');
%!     assert(sort(fieldnames(err)), sort({'status'; 'kind_name'; 'message'; 'field'; 'reason'}));
%!     try
%!         ricemath.stability.euler_load(cast_value(-1), 1, 1);
%!         error('test:missing', 'Expected an error');
%!     catch fault
%!         assert(fault.identifier, ['ricemath:stability:' err.kind_name]);
%!         assert(fault.message, err.message);
%!     end
%! end

%!test
%! % Given finite inputs that overflow, both forms report NotFinite without spurious fields.
%! [result, err] = ricemath.stability.euler_load(realmax, 1, realmin);
%! assert(isempty(result));
%! assert(err.status, 2);
%! assert(err.kind_name, 'not_finite');
%! assert(err.message, 'the result is not finite in the type');
%! assert(sort(fieldnames(err)), sort({'status'; 'kind_name'; 'message'}));
%! try
%!     ricemath.stability.euler_load(realmax, 1, realmin);
%!     error('test:missing', 'Expected an error');
%! catch fault
%!     assert(fault.identifier, 'ricemath:stability:not_finite');
%!     assert(fault.message, err.message);
%! end

%!test
%! % Given successful and failed arrays, no partial result or stale detail escapes.
%! [result, err] = ricemath.stability.euler_load([1, -1], 1, 1);
%! assert(isempty(result) && strcmp(err.field, 'e'));
%! [result, err] = ricemath.stability.euler_load(1, 1, 1);
%! assert(~isempty(result) && isempty(err));
%! [result, err] = ricemath.stability.plate_k_compression(-1);
%! assert(isempty(result) && strcmp(err.field, 'alpha'));
%! [result, err] = ricemath.stability.plate_k_compression(1);
%! assert(isstruct(result) && isempty(err));
%! [result, err] = ricemath.stability.euler_stress(1, zeros(0, 3));
%! assert(size(result), [0, 3]);
%! assert(isempty(err));

%!test
%! % Given an invalid input to a newly bound function, both output forms report invalid_input.
%! [result, err] = ricemath.stability.stepped_column_factor(-1, 1, 1, 1, 1, 1, 1);
%! assert(isempty(result));
%! assert(err.kind_name, 'invalid_input');
%! assert(err.field, 'e');
%! try
%!     ricemath.stability.k_braced(-1, 1);
%!     error('test:missing', 'Expected an error');
%! catch fault
%!     assert(fault.identifier, 'ricemath:stability:invalid_input');
%! end
