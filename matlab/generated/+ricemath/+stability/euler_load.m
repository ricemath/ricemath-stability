function [result, err] = euler_load(e, i, l_eff)
    % EULER_LOAD Elastic stability calculation through the C library.
    % Usage: result = ricemath.stability.euler_load(e, i, l_eff)
    % Inputs: e, i, l_eff; consistent units, angles in radians.
    % Outputs: out; input shape with singleton expansion.
    % Errors: ricemath:stability:<kind>; single input selects f32.
    % Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_stability_call('euler_load', nargout, e, i, l_eff);
end
