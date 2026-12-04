function [result, err] = amplification_end_moments(p, beta)
    % AMPLIFICATION_END_MOMENTS Elastic stability calculation through the C library.
    % Usage: result = ricemath.stability.amplification_end_moments(p, beta)
    % Inputs: p, beta; consistent units, angles in radians.
    % Outputs: out; input shape with singleton expansion.
    % Errors: ricemath:stability:<kind>; single input selects f32.
    % Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_stability_call('amplification_end_moments', nargout, p, beta);
end
