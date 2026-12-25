fn_names <- c(
  "euler_load", "stepped_column_factor", "euler_load_foundation", "euler_stress", "euler_slenderness",
  "secant_max_stress", "secant_yield_stress", "secant_max_stress_unequal", "secant_yield_stress_unequal",
  "k_braced", "k_sway", "g_for_k_braced", "g_for_k_sway", "stability_functions",
  "amplification_uniform_load", "amplification_point_load", "amplification_end_moments",
  "amplification_fixed_uniform_end", "amplification_fixed_uniform_mid", "amplification_fixed_point_load",
  "deflection_amplification_uniform_load", "deflection_amplification_point_load",
  "deflection_amplification_fixed_uniform_load", "deflection_amplification_fixed_point_load",
  "johnson_transition", "johnson_stress", "rankine_stress", "tangent_modulus", "tangent_modulus_stress",
  "ltb_moment", "ltb_length", "ltb_moment_monosymmetric", "plate_k_compression", "plate_k_biaxial",
  "plate_critical_stress", "plate_k_compression_clamped", "plate_k_compression_free_edge",
  "torsional_load", "flexural_torsional_symmetric", "flexural_torsional_load"
)

hex_to_double <- function(word) {
  bytes <- as.raw(strtoi(substring(word, seq(1, 15, 2), seq(2, 16, 2)), 16L))
  readBin(bytes, "double", endian = "big")
}

double_to_hex <- function(x) paste(as.character(writeBin(x, raw(), endian = "big")), collapse = "")

decode_values <- function(text) {
  if (text == "-") return(numeric(0))
  vapply(strsplit(text, ",", fixed = TRUE)[[1]], hex_to_double, numeric(1), USE.NAMES = FALSE)
}

results_file <- Sys.getenv("RICEMATH_STABILITY_RESULTS", unset = "")

# Given the native fixture results, when every row is replayed through the R functions, then the
# result bits, the status kind (the native code modulo 256, as the binding reports it) and the error
# field equal the native ones.
test_that("every fixture row is replayed with equal bits, status and field", {
  skip_if(!nzchar(results_file), "RICEMATH_STABILITY_RESULTS is not set")
  lines <- readLines(results_file)
  end_line <- lines[length(lines)]
  expect_match(end_line, "^END [0-9]+$")
  rows <- lines[-length(lines)]
  expect_equal(length(rows), as.integer(sub("^END ", "", end_line)))
  differences <- character(0)
  seen <- character(0)
  for (row in rows) {
    col <- strsplit(row, "\t", fixed = TRUE)[[1]]
    if (length(col) == 7L) col <- c(col, "")
    expect_length(col, 8L)
    name <- fn_names[as.integer(col[3]) + 1L]
    prec <- col[2]
    f <- get(if (prec == "f32") paste0(name, "_f32") else name)
    args <- as.list(decode_values(col[5]))
    status <- 0L
    field <- "-"
    actual <- "-"
    value <- tryCatch(do.call(f, args), ricemath_stability_error = function(e) e)
    if (inherits(value, "ricemath_stability_error")) {
      status <- value$status
      field <- if (nzchar(value$field)) value$field else "-"
    } else {
      actual <- paste(vapply(unlist(value), double_to_hex, character(1)), collapse = ",")
    }
    if (!identical(actual, col[6]) || status != bitwAnd(as.integer(col[7]), 255L) || !identical(field, col[8])) {
      differences <- c(differences, paste(prec, name, col[4], actual, status, field))
    }
    seen <- c(seen, paste(prec, name))
  }
  expect_equal(differences, character(0))
  for (prec in c("f64", "f32")) for (name in fn_names) {
    expect_true(paste(prec, name) %in% seen, info = paste(prec, name, "has a fixture row"))
  }
})
