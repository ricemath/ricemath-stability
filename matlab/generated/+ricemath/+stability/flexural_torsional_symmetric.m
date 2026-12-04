function [result, err] = flexural_torsional_symmetric(py, pz, h)
    % FLEXURAL_TORSIONAL_SYMMETRIC Elastic stability calculation through the C library.
    % Usage: result = ricemath.stability.flexural_torsional_symmetric(py, pz, h)
    % Inputs: py, pz, h; consistent units, angles in radians.
    % Outputs: out; input shape with singleton expansion.
    % Errors: ricemath:stability:<kind>; single input selects f32.
    % Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_stability_call('flexural_torsional_symmetric', nargout, py, pz, h);
end
