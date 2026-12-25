# Extracted from test-uncertain.R:79

# setup ------------------------------------------------------------------------
library(testthat)
test_env <- simulate_test_env(package = "ricemathstability", path = "..")
attach(test_env, warn.conflicts = FALSE)

# test -------------------------------------------------------------------------
transition <- pi * sqrt(2 * 200000 / 250)
w <- tryCatch(johnson_stress(250, 200000, lin(transition * 1.0001, 0.01 * transition)),
                ricemath_stability_near_limit = function(w) w)
expect_s3_class(w, "warning")
expect_match(conditionMessage(w), "slenderness")
out <- suppressWarnings(johnson_stress(250, 200000, lin(transition * 1.0001, 0.01 * transition)))
