function [result, err] = ltb_moment_monosymmetric(e, g, iy, j, cw, beta_x, l)
    % LTB_MOMENT_MONOSYMMETRIC Elastic stability calculation through the C library.
    % Usage: result = ricemath.stability.ltb_moment_monosymmetric(e, g, iy, j, cw, beta_x, l)
    % Inputs: e, g, iy, j, cw, beta_x, l; consistent units, angles in radians.
    % Outputs: out; input shape with singleton expansion.
    % Errors: ricemath:stability:<kind>; single input selects f32.
    % Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_stability_call('ltb_moment_monosymmetric', nargout, e, g, iy, j, cw, beta_x, l);
end
