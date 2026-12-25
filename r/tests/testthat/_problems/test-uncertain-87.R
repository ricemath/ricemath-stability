# Extracted from test-uncertain.R:87

# setup ------------------------------------------------------------------------
library(testthat)
test_env <- simulate_test_env(package = "ricemathstability", path = "..")
attach(test_env, warn.conflicts = FALSE)

# test -------------------------------------------------------------------------
corner <- 4 * pi^4 * 200 * 3 / 16
out <- euler_load_foundation(200, 3, 2, lin(corner, 1))
