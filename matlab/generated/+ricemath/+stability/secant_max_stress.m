function [result, err] = secant_max_stress(sigma, e, slenderness, ecc)
    % SECANT_MAX_STRESS Elastic stability calculation through the C library.
    % Usage: result = ricemath.stability.secant_max_stress(sigma, e, slenderness, ecc)
    % Inputs: sigma, e, slenderness, ecc; consistent units, angles in radians.
    % Outputs: out; input shape with singleton expansion.
    % Errors: ricemath:stability:<kind>; single input selects f32.
    % Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_stability_call('secant_max_stress', nargout, sigma, e, slenderness, ecc);
end
