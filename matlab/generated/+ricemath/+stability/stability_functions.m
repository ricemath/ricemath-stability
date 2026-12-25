function [result, err] = stability_functions(p)
    % STABILITY_FUNCTIONS Elastic stability calculation through the C library.
    % Usage: result = ricemath.stability.stability_functions(p)
    % Inputs: p; consistent units, angles in radians.
    % Outputs: out_k, out_m; input shape with singleton expansion.
    % Errors: ricemath:stability:<kind>; single input selects f32.
    % Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_stability_call('stability_functions', nargout, p);
end
