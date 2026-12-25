function [result, err] = deflection_amplification_fixed_uniform_load(p)
    % DEFLECTION_AMPLIFICATION_FIXED_UNIFORM_LOAD Elastic stability calculation through the C library.
    % Usage: result = ricemath.stability.deflection_amplification_fixed_uniform_load(p)
    % Inputs: p; consistent units, angles in radians.
    % Outputs: out; input shape with singleton expansion.
    % Errors: ricemath:stability:<kind>; single input selects f32.
    % Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_stability_call('deflection_amplification_fixed_uniform_load', nargout, p);
end
