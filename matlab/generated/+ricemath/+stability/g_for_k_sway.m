function [result, err] = g_for_k_sway(k, gb)
    % G_FOR_K_SWAY Elastic stability calculation through the C library.
    % Usage: result = ricemath.stability.g_for_k_sway(k, gb)
    % Inputs: k, gb; consistent units, angles in radians.
    % Outputs: out; input shape with singleton expansion.
    % Errors: ricemath:stability:<kind>; single input selects f32.
    % Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_stability_call('g_for_k_sway', nargout, k, gb);
end
