function [result, err] = plate_k_compression_free_edge(alpha, nu)
    % PLATE_K_COMPRESSION_FREE_EDGE Elastic stability calculation through the C library.
    % Usage: result = ricemath.stability.plate_k_compression_free_edge(alpha, nu)
    % Inputs: alpha, nu; consistent units, angles in radians.
    % Outputs: out; input shape with singleton expansion.
    % Errors: ricemath:stability:<kind>; single input selects f32.
    % Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_stability_call('plate_k_compression_free_edge', nargout, alpha, nu);
end
