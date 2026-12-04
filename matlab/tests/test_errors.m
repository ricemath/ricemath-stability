function test_errors()
    % TEST_ERRORS Check throwing and returned errors against core Display messages.
    % Copyright (c) 2026 Kevin J. Rice
end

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
