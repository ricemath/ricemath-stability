function [result, err] = k_sway(ga, gb)
    % K_SWAY Elastic stability calculation through the C library.
    % Usage: result = ricemath.stability.k_sway(ga, gb)
    % Inputs: ga, gb; consistent units, angles in radians.
    % Outputs: out; input shape with singleton expansion.
    % Errors: ricemath:stability:<kind>; single input selects f32.
    % Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_stability_call('k_sway', nargout, ga, gb);
end
