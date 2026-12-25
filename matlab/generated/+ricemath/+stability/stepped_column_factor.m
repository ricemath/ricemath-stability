function [result, err] = stepped_column_factor(e, i1, l1, n1, i2, l2, n2)
    % STEPPED_COLUMN_FACTOR Elastic stability calculation through the C library.
    % Usage: result = ricemath.stability.stepped_column_factor(e, i1, l1, n1, i2, l2, n2)
    % Inputs: e, i1, l1, n1, i2, l2, n2; consistent units, angles in radians.
    % Outputs: out; input shape with singleton expansion.
    % Errors: ricemath:stability:<kind>; single input selects f32.
    % Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_stability_call('stepped_column_factor', nargout, e, i1, l1, n1, i2, l2, n2);
end
