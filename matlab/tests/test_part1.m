function test_part1()
    % TEST_PART1 Check native bits, broadcasting, errors, version and generated coverage.
    % Copyright (c) 2026 Kevin J. Rice
end

%!test
%! % Expected bits come from one native Rust fixture_results run, supplied by the gate.
%! rows = strsplit(fileread(getenv('RICEMATH_STABILITY_RESULTS')), '\n');
%! names = {'euler_load', 'johnson_transition', 'plate_k_compression'};
%! native = regexp(fileread('wasm/src/lib.rs'), 'c"([^"]+)" [vp] ', 'tokens');
%! native = cellfun(@(item) item{1}, native, 'UniformOutput', false);
%! ids = cellfun(@(name) find(strcmp(native, name)) - 1, names);
%! for precision = {'f64', 'f32'}
%!     for index = 1:numel(ids)
%!         prefix = sprintf('R\t%s\t%d\t', precision{1}, ids(index));
%!         row = rows{find(strncmp(rows, prefix, length(prefix)), 1)};
%!         columns = strsplit(row, '\t');
%!         args = num2cell(hex2num(char(strsplit(columns{5}, ',')))');
%!         expected = hex2num(char(strsplit(columns{6}, ',')));
%!         if strcmp(precision{1}, 'f32')
%!             args = cellfun(@single, args, 'UniformOutput', false);
%!             expected = single(expected);
%!         end
%!         value = feval(['ricemath.stability.' names{index}], args{:});
%!         if isstruct(value)
%!             value = [value.out_k; value.out_m];
%!         end
%!         assert(strcmp(class(value), class(expected)));
%!         assert(typecast(value(:), 'uint8'), typecast(expected(:), 'uint8'));
%!     end
%! end

%!test
%! value = ricemath.stability.euler_load(200, [1; 2], [3, 4, 5]);
%! assert(size(value), [2, 3]);
%! for row = 1:2
%!     for col = 1:3
%!         assert(value(row, col), ricemath.stability.euler_load(200, row, col + 2));
%!     end
%! end
%! assert(size(ricemath.stability.euler_stress(200, zeros(0, 3) + 1)), [0, 3]);
%! assert(isa(ricemath.stability.euler_load(200, single(1), 3), 'single'));

%!test
%! try
%!     ricemath.stability.euler_load(-1, 1, 1);
%!     error('test:missing', 'Expected an error');
%! catch fault
%!     assert(fault.identifier, 'ricemath:stability:invalid_input');
%!     assert(~isempty(strfind(fault.message, 'e')));
%! end
%! for input = {1i, sparse(1), 'x', int32(1)}
%!     fail = false;
%!     try
%!         ricemath.stability.euler_stress(input{1}, 1);
%!     catch fault
%!         fail = strcmp(fault.identifier, 'ricemath:stability:invalid_input');
%!     end
%!     assert(fail);
%! end

%!test
%! text = fileread('Cargo.toml');
%! version = regexp(text, 'version = "([^"]+)"', 'tokens', 'once');
%! assert(ricemath.stability.version(), version{1});
%! [status, listing] = system('python3 -I tools/matlab/gen_mex.py --list');
%! assert(status, 0);
%! names = strsplit(strtrim(listing), '\n');
%! assert(sort(ricemath_stability_mex('functions')(:)), sort(names(:)));
%! for index = 1:numel(names)
%!     assert(exist(fullfile('matlab/generated/+ricemath/+stability', [names{index} '.m']), ...
%!                  'file'), 2);
%! end
