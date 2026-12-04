function result = ricemath_stability_call(name, varargin)
    % RICEMATH_STABILITY_CALL Validate real arrays and expand singleton dimensions.
    % Copyright (c) 2026 Kevin J. Rice
    shape = 0;
    precision = 'double';
    for index = 1:numel(varargin)
        value = varargin{index};
        if ~(isa(value, 'double') || isa(value, 'single')) || ~isreal(value) || issparse(value)
            error('ricemath:stability:invalid_input', 'Inputs must be full real floating arrays');
        end
        if isa(value, 'single')
            precision = 'single';
        end
        shape = bsxfun(@plus, shape, zeros(size(value)));
    end
    for index = 1:numel(varargin)
        varargin{index} = bsxfun(@plus, cast(varargin{index}, precision), ...
                                 zeros(size(shape), precision));
    end
    result = ricemath_stability_mex(name, varargin{:});
end
