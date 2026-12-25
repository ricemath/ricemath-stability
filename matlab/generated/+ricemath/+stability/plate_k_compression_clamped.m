function [result, err] = plate_k_compression_clamped(alpha)
    % PLATE_K_COMPRESSION_CLAMPED Elastic stability calculation through the C library.
    % Usage: result = ricemath.stability.plate_k_compression_clamped(alpha)
    % Inputs: alpha; consistent units, angles in radians.
    % Outputs: out_k, out_m; input shape with singleton expansion.
    % Errors: ricemath:stability:<kind>; single input selects f32.
    % Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_stability_call('plate_k_compression_clamped', nargout, alpha);
end
