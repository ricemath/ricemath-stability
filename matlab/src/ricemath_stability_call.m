function [result, err] = ricemath_stability_call(name, outputs, varargin)
    % RICEMATH_STABILITY_CALL Validate real arrays and expand singleton dimensions.
    % Copyright (c) 2026 Kevin J. Rice
    shape = 0;
    precision = 'double';
    for index = 1:numel(varargin)
        value = varargin{index};
        if isstruct(value) && ~(isa(value, 'double') || isa(value, 'single'))
            [result, err] = finish(name, outputs, varargin);
            return
        end
        if ~(isa(value, 'double') || isa(value, 'single')) || ~isreal(value) || issparse(value)
            error('ricemath:stability:invalid_input', 'Inputs must be full real floating arrays');
        end
        if isa(value, 'single')
            precision = 'single';
        end
        shape = bsxfun(@plus, shape, zeros(size(value)));
    end
    for index = 1:numel(varargin)
        varargin{index} = bsxfun(@times, cast(varargin{index}, precision), ...
                                 ones(size(shape), precision));
    end
    [result, err] = finish(name, outputs, varargin);
end

function [result, err] = finish(name, outputs, args)
    % FINISH Call the gateway and turn a failure detail into an error or a returned record.
    [result, detail] = ricemath_stability_mex(name, args{:});
    err = [];
    if detail.status == 0
        return
    end
    err = make_error(detail);
    if outputs < 2
        error(['ricemath:stability:' err.kind_name], '%s', err.message);
    end
end

function err = make_error(detail)
    % MAKE_ERROR Keep only the detail members marked by the C library.
    err = rmfield(detail, 'set');
    numeric = {'expected', 'found', 'index', 'expected_value', 'found_value'};
    for index = 1:numel(numeric)
        if ~bitget(detail.set, index)
            err = rmfield(err, numeric{index});
        end
    end
    for field = {'field', 'reason'}
        if isempty(err.(field{1}))
            err = rmfield(err, field{1});
        end
    end
    switch err.kind_name
        case 'invalid_input'
            err.message = sprintf('invalid input %s: %s', err.field, err.reason);
        case 'not_finite'
            err.message = 'the result is not finite in the type';
        case 'not_converged'
            err.message = sprintf('no convergence after %u steps', err.found);
        otherwise
            err.message = err.kind_name;
    end
end
