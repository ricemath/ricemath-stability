function [result, err] = secant_max_stress_unequal(sigma, e, slenderness, ecc_a, ecc_b)
    % SECANT_MAX_STRESS_UNEQUAL Elastic stability calculation through the C library.
    % Usage: result = ricemath.stability.secant_max_stress_unequal(sigma, e, slenderness, ecc_a, ecc_b)
    % Inputs: sigma, e, slenderness, ecc_a, ecc_b; consistent units, angles in radians.
    % Outputs: out; input shape with singleton expansion.
    % Errors: ricemath:stability:<kind>; single input selects f32.
    % Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_stability_call('secant_max_stress_unequal', nargout, sigma, e, slenderness, ecc_a, ecc_b);
end
