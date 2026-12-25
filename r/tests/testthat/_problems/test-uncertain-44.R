# Extracted from test-uncertain.R:44

# setup ------------------------------------------------------------------------
library(testthat)
test_env <- simulate_test_env(package = "ricemathstability", path = "..")
attach(test_env, warn.conflicts = FALSE)

# test -------------------------------------------------------------------------
for (r in Filter(function(r) r$link == "linked", reference_rows())) {
    args <- Map(function(v, d) lin(v, d, "shared"), r$values, r$devs)
    out <- first_out(do.call(get(r$name), args))
    expect_lte(abs(out$std_dev - r$sigma), 1e-9 * max(abs(r$sigma), 1e-6))
  }
