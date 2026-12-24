Plan: fix python error-class mapping for status/kind 7 (jump) failing test_each_status_maps_to_the_same_error_class; then fast checks.
Fixed pyo3 KIND_NAMES to include jump (kind 7); running python test
pyo3 errors test passes; other pytest failures need gate fixture results (not run here). Done.
