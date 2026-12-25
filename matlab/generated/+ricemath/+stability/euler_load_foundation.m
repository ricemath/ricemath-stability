function [result, err] = euler_load_foundation(e, i, l, k_f)
    % EULER_LOAD_FOUNDATION Elastic stability calculation through the C library.
    % Usage: result = ricemath.stability.euler_load_foundation(e, i, l, k_f)
    % Inputs: e, i, l, k_f; consistent units, angles in radians.
    % Outputs: out_k, out_m; input shape with singleton expansion.
    % Errors: ricemath:stability:<kind>; single input selects f32.
    % Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_stability_call('euler_load_foundation', nargout, e, i, l, k_f);
end
