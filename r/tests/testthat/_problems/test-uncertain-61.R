# Extracted from test-uncertain.R:61

# setup ------------------------------------------------------------------------
library(testthat)
test_env <- simulate_test_env(package = "ricemathstability", path = "..")
attach(test_env, warn.conflicts = FALSE)

# test -------------------------------------------------------------------------
cls <- "ricemath_stability_error"
expect_error(euler_load(lin(200000, -1), 8, 4), "std_dev", class = cls)
