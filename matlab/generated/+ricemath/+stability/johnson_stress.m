function [result, err] = johnson_stress(yield_stress, e, slenderness)
    % JOHNSON_STRESS Elastic stability calculation through the C library.
    % Usage: result = ricemath.stability.johnson_stress(yield_stress, e, slenderness)
    % Inputs: yield_stress, e, slenderness; consistent units, angles in radians.
    % Outputs: out; input shape with singleton expansion.
    % Errors: ricemath:stability:<kind>; single input selects f32.
    % Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_stability_call('johnson_stress', nargout, yield_stress, e, slenderness);
end
