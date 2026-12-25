# Extracted from test-uncertain.R:22

# setup ------------------------------------------------------------------------
library(testthat)
test_env <- simulate_test_env(package = "ricemathstability", path = "..")
attach(test_env, warn.conflicts = FALSE)

# test -------------------------------------------------------------------------
rows <- Filter(function(r) r$link == "identity", reference_rows())
expect_gte(length(rows), 30L)
for (r in rows) {
    f <- get(r$name)
    plain <- first_out(do.call(f, as.list(r$values)))
    for (p in seq_along(r$values)) {
      args <- as.list(r$values)
      args[[p]] <- lin(r$values[[p]], r$devs[[p]])
      out <- first_out(do.call(f, args))
      expect_identical(out$nominal, plain, info = paste(r$name, p))
    }
    every <- Map(lin, r$values, r$devs)
    out <- first_out(do.call(f, every))
    expect_identical(out$nominal, plain, info = r$name)
    expect_lte(abs(out$std_dev - r$sigma), 1e-9 * max(abs(r$sigma), 1e-300))
  }
