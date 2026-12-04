function result = version()
    % VERSION Return the C library version.
    % Usage: result = ricemath.stability.version(); no inputs or errors.
    % Output: version string.
    % Copyright (c) 2026 Kevin J. Rice
    result = ricemath_stability_mex('version');
end
