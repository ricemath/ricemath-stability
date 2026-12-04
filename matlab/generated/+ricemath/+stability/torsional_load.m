function [result, err] = torsional_load(e, g, j, cw, l_z, r0)
    % TORSIONAL_LOAD Elastic stability calculation through the C library.
    % Usage: result = ricemath.stability.torsional_load(e, g, j, cw, l_z, r0)
    % Inputs: e, g, j, cw, l_z, r0; consistent units, angles in radians.
    % Outputs: out; input shape with singleton expansion.
    % Errors: ricemath:stability:<kind>; single input selects f32.
    % Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_stability_call('torsional_load', nargout, e, g, j, cw, l_z, r0);
end
