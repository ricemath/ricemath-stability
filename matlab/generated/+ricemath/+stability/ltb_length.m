function result = ltb_length(e, g, iy, j, cw, m)
    % LTB_LENGTH Elastic stability calculation through the C library.
    % Usage: result = ricemath.stability.ltb_length(e, g, iy, j, cw, m)
    % Inputs: e, g, iy, j, cw, m; consistent units, angles in radians.
    % Outputs: out; input shape with singleton expansion.
    % Errors: ricemath:stability:<kind>; single input selects f32.
    % Copyright (c) 2026 Kevin J. Rice
    result = ricemath_stability_call('ltb_length', e, g, iy, j, cw, m);
end
