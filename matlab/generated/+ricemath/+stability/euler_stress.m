function [result, err] = euler_stress(e, slenderness)
    % EULER_STRESS Elastic stability calculation through the C library.
    % Usage: result = ricemath.stability.euler_stress(e, slenderness)
    % Inputs: e, slenderness; consistent units, angles in radians.
    % Outputs: out; input shape with singleton expansion.
    % Errors: ricemath:stability:<kind>; single input selects f32.
    % Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_stability_call('euler_stress', nargout, e, slenderness);
end
