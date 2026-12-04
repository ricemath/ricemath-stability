function [result, err] = secant_yield_stress(yield_stress, e, slenderness, ecc)
    % SECANT_YIELD_STRESS Elastic stability calculation through the C library.
    % Usage: result = ricemath.stability.secant_yield_stress(yield_stress, e, slenderness, ecc)
    % Inputs: yield_stress, e, slenderness, ecc; consistent units, angles in radians.
    % Outputs: out; input shape with singleton expansion.
    % Errors: ricemath:stability:<kind>; single input selects f32.
    % Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_stability_call('secant_yield_stress', nargout, yield_stress, e, slenderness, ecc);
end
