function [result, err] = amplification_fixed_point_load(p)
    % AMPLIFICATION_FIXED_POINT_LOAD Elastic stability calculation through the C library.
    % Usage: result = ricemath.stability.amplification_fixed_point_load(p)
    % Inputs: p; consistent units, angles in radians.
    % Outputs: out; input shape with singleton expansion.
    % Errors: ricemath:stability:<kind>; single input selects f32.
    % Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_stability_call('amplification_fixed_point_load', nargout, p);
end
