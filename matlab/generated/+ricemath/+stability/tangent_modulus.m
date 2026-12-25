function [result, err] = tangent_modulus(e, sigma_02, n, sigma)
    % TANGENT_MODULUS Elastic stability calculation through the C library.
    % Usage: result = ricemath.stability.tangent_modulus(e, sigma_02, n, sigma)
    % Inputs: e, sigma_02, n, sigma; consistent units, angles in radians.
    % Outputs: out; input shape with singleton expansion.
    % Errors: ricemath:stability:<kind>; single input selects f32.
    % Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_stability_call('tangent_modulus', nargout, e, sigma_02, n, sigma);
end
