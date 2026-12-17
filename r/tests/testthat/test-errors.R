# Given input the C library rejects, when a function is called, then the caller gets an R error
# condition with the status and the process goes on.
test_that("rejected input gives a condition of class ricemath_stability_error", {
  e <- tryCatch(euler_load(-1, 1, 1), ricemath_stability_error = function(e) e)
  expect_s3_class(e, "ricemath_stability_error")
  expect_equal(e$status, 1L)
  expect_true(nzchar(e$field))
  expect_error(euler_load(NaN, 1, 1), class = "ricemath_stability_error")
  expect_error(euler_load_f32(0, 1, 1), class = "ricemath_stability_error")
})

test_that("input that is not one number is an error and not a crash", {
  expect_error(euler_load("a", 1, 1), class = "ricemath_stability_error")
  expect_error(euler_load(c(1, 2), 1, 1), class = "ricemath_stability_error")
  expect_error(euler_load(NULL, 1, 1), class = "ricemath_stability_error")
  expect_error(euler_load(1, 1), "unused argument|argument")
})

# Given good input, when called, then a plain number or a list of k and m comes back.
test_that("results have the documented shape", {
  expect_equal(euler_load(1, 1, 1), pi^2)
  p <- plate_k_compression(1)
  expect_named(p, c("k", "m"))
  expect_equal(p$k, 4)
  expect_true(nzchar(stability_version()))
})

test_that("a library that cannot be loaded gives an error", {
  expect_error(stability_load("/nonexistent/lib.so"), "cannot load")
})
