function [result, err] = johnson_transition(yield_stress, e)
    % JOHNSON_TRANSITION Elastic stability calculation through the C library.
    % Usage: result = ricemath.stability.johnson_transition(yield_stress, e)
    % Inputs: yield_stress, e; consistent units, angles in radians.
    % Outputs: out; input shape with singleton expansion.
    % Errors: ricemath:stability:<kind>; single input selects f32.
    % Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_stability_call('johnson_transition', nargout, yield_stress, e);
end
