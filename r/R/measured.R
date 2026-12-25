# Uncertain (S3) arguments for the plain functions. This path runs only when an argument is not one
# plain number. An uncertain object is found by its accessors nominal(x) and std_dev(x), which the
# class supplies as S3 methods; an optional covariance(x, y) gives the correlation. The result of
# each output is value + sum of g[i] * (x[i] - nominal(x[i])), computed with the caller's operators,
# where g is the gradient from the C _propagate function.

nominal <- function(x) UseMethod("nominal")
std_dev <- function(x) UseMethod("std_dev")
covariance <- function(x, y) UseMethod("covariance")

.rm_try <- function(expr) tryCatch(expr, error = function(e) NULL)

.rm_is_measured <- function(x) {
  is.object(x) && !is.null(.rm_try(nominal(x))) && !is.null(.rm_try(std_dev(x)))
}

.rm_any_measured <- function(args) {
  any(vapply(args, function(x) {
    if (is.list(x) && !is.object(x)) any(vapply(x, .rm_is_measured, logical(1))) else .rm_is_measured(x)
  }, logical(1)))
}

.rm_one_real <- function(v) is.numeric(v) && length(v) == 1L

.rm_note_near_limit <- 1L
.rm_note_unavailable <- 2L
.rm_status_jump <- 7L

.rm_measured <- function(name, precision, args) {
  names_in <- names(formals(sys.function(sys.parent(2L))))
  if (length(names_in) != length(args)) names_in <- paste0("x", seq_along(args))
  n <- length(args)
  measured <- vapply(args, .rm_is_measured, logical(1))
  for (i in seq_len(n)) {
    x <- args[[i]]
    if (!measured[[i]] && !(is.numeric(x) && length(x) == 1L)) {
      stop(.rm_error(paste0(name, ": ", names_in[[i]], " must be one number or one uncertain object, not a vector or list"),
                     1L, names_in[[i]], "not one number"))
    }
    if (measured[[i]] && !.rm_one_real(nominal(x)) && length(nominal(x)) > 1L) {
      stop(.rm_error(paste0(name, ": ", names_in[[i]], " is an uncertain batch, which is not supported"),
                     1L, names_in[[i]], "not one number"))
    }
  }
  values <- numeric(n)
  devs <- numeric(n)
  for (i in seq_len(n)) {
    if (measured[[i]]) {
      v <- nominal(args[[i]])
      d <- std_dev(args[[i]])
      if (!.rm_one_real(v) || !.rm_one_real(d)) {
        stop(.rm_error(paste0(name, ": nominal and std_dev of ", names_in[[i]], " must each be one real number"),
                       1L, names_in[[i]], "nominal or std_dev not one number"))
      }
      values[[i]] <- as.numeric(v)
      devs[[i]] <- as.numeric(d)
    } else {
      values[[i]] <- as.numeric(args[[i]])
    }
  }
  corr <- .rm_corr(args, measured, devs)
  res <- .Call(rm_propagate, name, precision, values, devs, corr)
  if (res[[1]] != 0L) {
    stop(.rm_error(paste0(name, ": ", res[[3]]), res[[1]], res[[2]], res[[3]]))
  }
  val <- res[[4]]
  grad <- res[[5]]
  notes <- res[[6]]
  count <- length(val)
  for (note in unique(notes[bitwAnd(notes, 255L) == .rm_note_near_limit])) {
    idx <- bitwShiftR(note, 8L)
    where <- if (idx > 0L) paste0(" at input ", names_in[[idx]]) else ""
    cond <- structure(class = c("ricemath_stability_near_limit", "warning", "condition"),
      list(message = paste0(name, ": near a limit or corner", where), call = NULL,
           input = if (idx > 0L) names_in[[idx]] else ""))
    warning(cond)
  }
  labels <- if (count > 1L) c("k", "m") else name
  out <- vector("list", count)
  unavailable <- list()
  for (k in seq_len(count)) {
    if (bitwAnd(notes[[k]], 255L) == .rm_note_unavailable) {
      out[k] <- list(NA_real_)
      unavailable[[labels[[k]]]] <- .Call(rm_note_text, as.integer(notes[[k]]))
      next
    }
    total <- NULL
    for (i in which(measured)) {
      term <- grad[[(k - 1L) * n + i]] * (args[[i]] - nominal(args[[i]]))
      total <- if (is.null(total)) term else total + term
    }
    out[[k]] <- val[[k]] + total
  }
  if (length(unavailable) == count) {
    stop(.rm_error(paste0(name, ": every output lost its uncertainty at a jump"),
                   .rm_status_jump, "", "jump"))
  }
  if (count == 1L) return(out[[1L]])
  structure(c(`names<-`(out, labels), list(unavailable = unavailable)), class = "ricemath_stability_uncertain")
}

print.ricemath_stability_uncertain <- function(x, ...) {
  print(unclass(x), ...)
  invisible(x)
}

.rm_corr <- function(args, measured, devs) {
  n <- length(args)
  has <- vapply(seq_len(n), function(i) {
    measured[[i]] && !is.null(.rm_try(covariance(args[[i]], args[[i]])))
  }, logical(1))
  if (!any(has)) return(numeric(0))
  m <- diag(1, n)
  for (i in seq_len(n)) for (j in seq_len(n)) {
    if (i <= j) next
    cov <- 0
    if (measured[[i]] && measured[[j]]) {
      c1 <- .rm_try(covariance(args[[i]], args[[j]]))
      if (is.null(c1)) c1 <- .rm_try(covariance(args[[j]], args[[i]]))
      if (!is.null(c1)) cov <- as.numeric(c1)
    }
    scale <- devs[[i]] * devs[[j]]
    m[i, j] <- m[j, i] <- if (is.finite(scale) && scale > 0) cov / scale else 0
  }
  as.numeric(t(m))
}
