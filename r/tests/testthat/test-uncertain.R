# One test per scenario of tests/features/stability_r.feature (the same names).

# Scenario: Plain R compatibility
test_that("Plain R compatibility", {
  expect_identical(euler_load(200000, 8, 4), (200000 * 8 * pi^2) / 16)
  expect_identical(names(formals(euler_load)), c("e", "i", "l_eff"))
  expect_error(euler_load("a", 1, 1), "every input must be one number", class = "ricemath_stability_error")
  expect_error(euler_load(-1, 1, 1), class = "ricemath_stability_error")
  expect_identical(class(plate_k_compression(1.8)), "list")
  expect_false("lin" %in% loadedNamespaces())
})

# Scenario: R measured arguments
test_that("R measured arguments", {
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
  exact <- euler_load(lin(200000, 0), 8, 4)
  expect_identical(exact$std_dev, 0)
  expect_identical(exact$nominal, euler_load(200000, 8, 4))
  delta <- lin(25, 0.5) - lin(20, 0.5)
  expect_lt(abs(delta$std_dev - sqrt(0.5)), 1e-9)
  out <- euler_load(200000, 8, 4 + delta)
  expect_identical(out$nominal, euler_load(200000, 8, 9))
  expect_identical(euler_load_f32(lin(200000, 20), 8, 4)$nominal, euler_load_f32(200000, 8, 4))
})

# Scenario: R correlation survives calls
test_that("R correlation survives calls", {
  for (r in Filter(function(r) r$link == "linked", reference_rows())) {
    args <- Map(function(v, d) lin(v, d, "shared"), r$values, r$devs)
    out <- first_out(do.call(get(r$name), args))
    expect_lte(abs(out$std_dev - r$sigma), 1e-9 * max(abs(r$sigma), 1e-6))
  }
  x <- lin(200000, 20)
  a <- euler_load(x, 8, 4)
  b <- euler_load(x, 8, 4)
  same <- a - b
  expect_identical(same$nominal, 0)
  expect_identical(same$std_dev, 0)
  combined <- a - euler_load(x, 9, 4)
  expected <- abs(pi^2 * (8 - 9) / 16) * 20
  expect_lte(abs(combined$std_dev - expected), 1e-9 * expected)
})

# Scenario: R input and propagation errors
test_that("R input and propagation errors", {
  cls <- "ricemath_stability_error"
  expect_error(euler_load(lin(200000, -1), 8, 4), "std_dev", class = cls)
  expect_error(euler_load(lin(NaN, 1), 8, 4), class = cls)
  expect_error(euler_load(lin(-5, 1), 8, 4), class = cls)
  expect_error(euler_load(lin(200000, Inf), 8, 4), class = cls)
  expect_error(euler_load(lin(200000, NaN), 8, 4), class = cls)
  expect_error(euler_load(list(lin(1, 0.1), lin(2, 0.1)), 8, 4), "not a vector or list", class = cls)
  expect_error(euler_load(structure(list(nominal = "1", std_dev = "2"), class = "lin"), 8, 4),
               "must each be one real number", class = cls)
  expect_error(euler_load("a", 8, 4), "every input must be one number", class = cls)
})

# Scenario: R near limit warning
test_that("R near limit warning", {
  transition <- pi * sqrt(2 * 200000 / 250)
  w <- tryCatch(johnson_stress(250, 200000, lin(transition * 1.0001, 0.01 * transition)),
                ricemath_stability_near_limit = function(w) w)
  expect_s3_class(w, "warning")
  expect_match(conditionMessage(w), "slenderness")
  out <- suppressWarnings(johnson_stress(250, 200000, lin(transition * 1.0001, 0.01 * transition)))
  expect_identical(out$nominal, johnson_stress(250, 200000, transition * 1.0001))
  expect_no_warning(johnson_stress(250, 200000, lin(50, 0.5)))
})

# Scenario: R unavailable outputs
test_that("R unavailable outputs", {
  corner <- 4 * pi^4 * 200 * 3 / 16
  out <- euler_load_foundation(200, 3, 2, lin(corner, 1))
  expect_true(is.na(out$m))
  expect_true(nzchar(out$unavailable$m))
  expect_s3_class(out$k, "lin")
  expect_match(paste(capture.output(print(out)), collapse = "\n"), "unavailable")
  plate <- plate_k_compression(lin(sqrt(2) + 0.01, 0.02))
  expect_true(is.na(plate$m))
  expect_s3_class(plate$k, "lin")
})
