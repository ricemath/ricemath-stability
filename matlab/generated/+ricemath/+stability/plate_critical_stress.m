function [result, err] = plate_critical_stress(k, e, nu, t, b)
    % PLATE_CRITICAL_STRESS Elastic stability calculation through the C library.
    % Usage: result = ricemath.stability.plate_critical_stress(k, e, nu, t, b)
    % Inputs: k, e, nu, t, b; consistent units, angles in radians.
    % Outputs: out; input shape with singleton expansion.
    % Errors: ricemath:stability:<kind>; single input selects f32.
    % Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_stability_call('plate_critical_stress', nargout, k, e, nu, t, b);
end
