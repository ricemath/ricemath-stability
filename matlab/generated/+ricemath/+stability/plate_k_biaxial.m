function [result, err] = plate_k_biaxial(alpha, phi)
    % PLATE_K_BIAXIAL Elastic stability calculation through the C library.
    % Usage: result = ricemath.stability.plate_k_biaxial(alpha, phi)
    % Inputs: alpha, phi; consistent units, angles in radians.
    % Outputs: out_k, out_m; input shape with singleton expansion.
    % Errors: ricemath:stability:<kind>; single input selects f32.
    % Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_stability_call('plate_k_biaxial', nargout, alpha, phi);
end
