.state <- new.env(parent = emptyenv())

# Load the C library. With no path, the variable RICEMATH_STABILITY_LIB is used, then the plain
# library name.
stability_load <- function(path = NULL) {
  if (is.null(path)) {
    path <- Sys.getenv("RICEMATH_STABILITY_LIB", unset = "")
    if (!nzchar(path)) path <- "libricemath_stability_capi.so"
  }
  .Call(rm_load, as.character(path))
  .state$loaded <- TRUE
  invisible(TRUE)
}

stability_version <- function() {
  if (is.null(.state$loaded)) stability_load()
  .Call(rm_version)
}

.rm_error <- function(message, status, field, reason) {
  structure(class = c("ricemath_stability_error", "error", "condition"),
    list(message = message, call = NULL, status = status, field = field, reason = reason))
}

.rm_call <- function(name, precision, args) {
  if (is.null(.state$loaded)) stability_load()
  ok <- vapply(args, function(x) is.numeric(x) && length(x) == 1L, logical(1))
  if (!all(ok)) {
    if (.rm_any_measured(args)) return(.rm_measured(name, precision, args))
    stop(.rm_error(paste0(name, ": every input must be one number"), 1L, "", "not one number"))
  }
  res <- .Call(rm_call, name, precision, as.numeric(unlist(args)))
  if (res[[1]] != 0L) {
    stop(.rm_error(paste0(name, ": ", res[[3]]), res[[1]], res[[2]], res[[3]]))
  }
  v <- res[[4]]
  if (length(v) == 2L) list(k = v[[1]], m = v[[2]]) else v[[1]]
}
