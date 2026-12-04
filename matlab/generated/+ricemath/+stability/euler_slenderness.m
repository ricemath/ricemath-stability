function [result, err] = euler_slenderness(e, stress)
    % EULER_SLENDERNESS Elastic stability calculation through the C library.
    % Usage: result = ricemath.stability.euler_slenderness(e, stress)
    % Inputs: e, stress; consistent units, angles in radians.
    % Outputs: out; input shape with singleton expansion.
    % Errors: ricemath:stability:<kind>; single input selects f32.
    % Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_stability_call('euler_slenderness', nargout, e, stress);
end
