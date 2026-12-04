function [result, err] = flexural_torsional_load(px, py, pz, x0, y0, r0)
    % FLEXURAL_TORSIONAL_LOAD Elastic stability calculation through the C library.
    % Usage: result = ricemath.stability.flexural_torsional_load(px, py, pz, x0, y0, r0)
    % Inputs: px, py, pz, x0, y0, r0; consistent units, angles in radians.
    % Outputs: out; input shape with singleton expansion.
    % Errors: ricemath:stability:<kind>; single input selects f32.
    % Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_stability_call('flexural_torsional_load', nargout, px, py, pz, x0, y0, r0);
end
