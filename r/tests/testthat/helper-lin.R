# A local S3 class for the tests: a nominal value plus linear terms on named independent sources.
# The package finds it only through the class name and the accessor methods.
.lin_make <- function(nominal, terms) {
  structure(list(nominal = nominal, terms = terms,
                 std_dev = sqrt(sum(unlist(terms)^2))), class = "lin")
}
lin <- function(nominal, std_dev, source = NULL) {
  if (is.null(source)) source <- paste0("s", sample.int(.Machine$integer.max, 1L))
  out <- .lin_make(nominal, setNames(list(std_dev), source))
  out$std_dev <- std_dev  # keeps a negative or NaN value, so the C checks can be tested
  out
}
.lin_terms <- function(x) if (inherits(x, "lin")) x$terms else list()
.lin_nom <- function(x) if (inherits(x, "lin")) x$nominal else as.numeric(x)
.lin_combine <- function(a, b, sign, op) {
  ta <- .lin_terms(a); tb <- .lin_terms(b)
  keys <- union(names(ta), names(tb))
  terms <- list()
  for (k in keys) {
    ca <- if (is.null(ta[[k]])) 0 else ta[[k]]
    cb <- if (is.null(tb[[k]])) 0 else tb[[k]]
    terms[[k]] <- ca + sign * cb
  }
  .lin_make(op(.lin_nom(a), .lin_nom(b)), terms)
}
Ops.lin <- function(e1, e2) {
  op <- get(.Generic, mode = "function")
  if (.Generic == "+") return(.lin_combine(e1, e2, 1, op))
  if (.Generic == "-") return(.lin_combine(e1, e2, -1, op))
  if (.Generic == "*" && !inherits(e1, "lin")) {
    return(.lin_make(e1 * e2$nominal, lapply(e2$terms, function(c) e1 * c)))
  }
  stop("unsupported operator for lin")
}
nominal.lin <- function(x) x$nominal
std_dev.lin <- function(x) x$std_dev
covariance.lin <- function(x, y) {
  keys <- intersect(names(x$terms), names(y$terms))
  sum(vapply(keys, function(k) x$terms[[k]] * y$terms[[k]], numeric(1)))
}
ns <- asNamespace("ricemathstability")
registerS3method("Ops", "lin", Ops.lin, envir = ns)
registerS3method("nominal", "lin", nominal.lin, envir = ns)
registerS3method("std_dev", "lin", std_dev.lin, envir = ns)
registerS3method("covariance", "lin", covariance.lin, envir = ns)

reference_rows <- function() {
  path <- "../../../tests/data/uncertain_reference.tsv"
  skip_if_not(file.exists(path), "reference table is outside the installed package")
  lines <- readLines(path)
  lines <- lines[!startsWith(lines, "#") & !startsWith(lines, "function")]
  lapply(strsplit(lines, "\t"), function(f) list(
    name = f[[1]], values = as.numeric(strsplit(f[[2]], ",")[[1]]),
    devs = as.numeric(strsplit(f[[3]], ",")[[1]]), link = f[[4]], sigma = as.numeric(f[[6]])))
}
first_out <- function(r) if (is.list(r) && !inherits(r, "lin")) r[[1]] else r
