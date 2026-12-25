function [result, err] = tangent_modulus_stress(e, sigma_02, n, slenderness)
    % TANGENT_MODULUS_STRESS Elastic stability calculation through the C library.
    % Usage: result = ricemath.stability.tangent_modulus_stress(e, sigma_02, n, slenderness)
    % Inputs: e, sigma_02, n, slenderness; consistent units, angles in radians.
    % Outputs: out; input shape with singleton expansion.
    % Errors: ricemath:stability:<kind>; single input selects f32.
    % Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_stability_call('tangent_modulus_stress', nargout, e, sigma_02, n, slenderness);
end
