# Optional uncertainty uses the caller's S3 arithmetic, without a package import.
uncertain_accessor <- function(name) {
  method <- getS3method("Ops", "uncertain", optional = TRUE)
  env <- if (is.null(method)) .GlobalEnv else environment(method)
  accessor <- get0(paste0(name, ".uncertain"), envir = env, mode = "function", inherits = TRUE)
  if (is.null(accessor)) accessor <- get0(name, envir = env, mode = "function", inherits = TRUE)
  accessor
}
uncertain_value <- function(x) {
  accessor <- uncertain_accessor("nominal")
  if (!is.null(accessor)) accessor(x) else x$nominal
}
uncertain_std <- function(x) {
  accessor <- uncertain_accessor("std_dev")
  if (!is.null(accessor)) accessor(x) else x$std_dev
}

propagate <- function(operation, kind, inputs, nominal_call = NULL) {
  measured <- vapply(inputs, inherits, FALSE, "uncertain")
  v <- vapply(seq_along(inputs), function(k) {
    if (measured[k]) uncertain_value(inputs[[k]]) else as.double(inputs[[k]])
  }, 0.0)
  u <- vapply(seq_along(inputs), function(k) {
    if (measured[k]) uncertain_std(inputs[[k]]) else 0.0
  }, 0.0)
  n <- length(inputs)
  corr <- diag(n)
  covariance <- uncertain_accessor("covariance")
  for (a in seq_len(n)) for (b in seq_len(a - 1L)) {
    if (isTRUE(u[a] > 0 && u[b] > 0)) {
      cov <- if (!is.null(covariance)) covariance(inputs[[a]], inputs[[b]]) else {
        if (identical(inputs[[a]], inputs[[b]])) u[a] * u[b] else 0
      }
      corr[a, b] <- corr[b, a] <- cov / u[a] / u[b]
    }
  }
  raw <- .Call(C_propagate, operation, kind, v, u, as.double(corr))
  if (!is.null(nominal_call)) raw[[1L]] <- nominal_call()
  fields <- if (operation == 0L) c("force_a", "force_b", "moment_a", "moment_b") else {
    if (operation == 1L) c("shear", "moment", "slope", "deflection") else {
      if (operation == 2L) extreme_names else "value"
    }
  }
  result <- stats::setNames(vector("list", length(fields)), fields)
  unavailable <- list()
  warned <- character()
  for (row in seq_along(fields)) {
    note <- raw[[2L]][row]
    position <- bitwShiftR(note, 8L)
    input <- if (position > 0L && position <= n) names(inputs)[position] else "input"
    if (bitwAnd(note, 255L) == 2L) {
      result[[row]] <- NA_real_
      unavailable[[fields[row]]] <- paste("unavailable: jump near", input)
      next
    }
    if (note != 0L && !(input %in% warned)) {
      warning(structure(list(message = paste("near_limit:", input), call = NULL, input = input),
                        class = c("near_limit", "warning", "condition")))
      warned <- c(warned, input)
    }
    value <- raw[[1L]][row]
    for (k in which(measured)) value <- value + raw[[3L]][(row - 1L) * n + k] * (inputs[[k]] - v[k])
    result[[row]] <- value
  }
  if (length(fields) == 1L) return(result[[1L]])
  result$unavailable <- unavailable
  structure(result, class = "rm_uncertain_result")
}

uncertain_beam <- function(operation, beam, extra, nominal_call = NULL) {
  if (inherits(beam, "rm_loaded_beam")) stop("uncertain loaded beams are not supported")
  count <- if (beam$kind %in% c(0L, 5L, 6L)) 3L else 2L
  inputs <- if (inherits(beam, "rm_uncertain_beam")) beam$inputs else as.list(beam$args[seq_len(count)])
  names(inputs) <- if (beam$kind %in% c(0L, 6L)) c("span", "a", "p") else {
    if (beam$kind == 5L) c("span", "ma", "mb") else c("span", if (beam$kind == 8L) "m" else "w")
  }
  if (beam$kind %in% c(6L, 7L, 8L, 10L)) names(inputs)[1L] <- "length"
  propagate(operation, beam$kind, c(inputs, extra), nominal_call)
}

print.rm_uncertain_result <- function(x, ...) {
  print(unclass(x), ...)
  invisible(x)
}
