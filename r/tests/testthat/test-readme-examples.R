# Given the R page r/README.md, when its R examples run in order in one new environment, then none stops.
# The installation commands (shell blocks, and any r block with R CMD) and the blocks that only call a
# function without loading the package are left out. A missing page fails the test.
test_that("the R examples of r/README.md run in order in one new environment", {
  path <- "../../README.md"
  if (!file.exists(path)) fail("r/README.md is missing, so its examples cannot run")
  lines <- readLines(path, warn = FALSE)

  blocks <- list()
  i <- 1L
  while (i <= length(lines)) {
    if (grepl("^```r\\s*$", lines[i])) {
      j <- i + 1L
      while (j <= length(lines) && !startsWith(lines[j], "```")) j <- j + 1L
      code <- if (j > i + 1L) lines[(i + 1L):(j - 1L)] else character()
      blocks[[length(blocks) + 1L]] <- code
      i <- j
    }
    i <- i + 1L
  }

  is_install <- vapply(blocks, function(code) any(grepl("R CMD", code, fixed = TRUE)), logical(1))
  is_call_only <- vapply(blocks, function(code) !any(grepl("library(", code, fixed = TRUE)) &&
    all(grepl("^[A-Za-z_.][A-Za-z0-9_.]*\\(.*\\)$", code)), logical(1))
  examples <- blocks[!is_install & !is_call_only]
  expect_gte(length(examples), 1L)

  # The environment is attached to the search path, as the global environment is for a user, so the
  # S3 methods that an example defines are found by the package. A plain child environment hides them.
  # The package is attached first, so the new environment sits above it on the search path and finds it.
  suppressPackageStartupMessages(library(ricemathstability))
  env_name <- "ricemath-readme-examples"
  env <- attach(NULL, name = env_name, warn.conflicts = FALSE)
  on.exit(detach(env_name, character.only = TRUE), add = TRUE)
  failure <- tryCatch({
    for (k in seq_along(examples)) {
      for (e in parse(text = examples[[k]], keep.source = FALSE)) eval(e, env)
    }
    NULL
  }, error = function(e) conditionMessage(e))
  expect_null(failure)
})
