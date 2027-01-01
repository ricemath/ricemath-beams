# R interface of the C library of ricemath-beams. Every function calls C through .Call.
# An input that the C library rejects gives an R error (stop); the R session goes on.

num <- function(x) {
  if (inherits(x, "uncertain") || (is.list(x) && any(vapply(x, inherits, FALSE, "uncertain")))) {
    stop("uncertain numbers require a scalar propagation call; arrays require plain numbers")
  }
  as.double(x)
}

new_beam <- function(kind, ...) {
  inputs <- list(...)
  if (any(vapply(inputs, inherits, FALSE, "uncertain"))) {
    return(structure(list(kind = as.integer(kind), inputs = inputs), class = "rm_uncertain_beam"))
  }
  a <- num(c(...))
  structure(list(kind = as.integer(kind), args = c(a, rep(0, 4L - length(a)))), class = "rm_beam")
}

#' @export
simple_point <- function(span, a, p) new_beam(0L, span, a, p)
simple_uniform <- function(span, w) new_beam(1L, span, w)
simple_partial_uniform <- function(span, a1, a2, w) new_beam(2L, span, a1, a2, w)
simple_triangular <- function(span, w) new_beam(3L, span, w)
simple_couple <- function(span, a, m) new_beam(4L, span, a, m)
simple_end_moments <- function(span, ma, mb) new_beam(5L, span, ma, mb)
cantilever_point <- function(length, a, p) new_beam(6L, length, a, p)
cantilever_uniform <- function(length, w) new_beam(7L, length, w)
cantilever_end_couple <- function(length, m) new_beam(8L, length, m)
cantilever_partial_uniform <- function(length, a1, a2, w) new_beam(9L, length, a1, a2, w)
cantilever_triangular <- function(length, w) new_beam(10L, length, w)
fixed_point <- function(span, a, p) new_beam(11L, span, a, p)
fixed_uniform <- function(span, w) new_beam(12L, span, w)
propped_point <- function(span, a, p) new_beam(13L, span, a, p)
propped_uniform <- function(span, w) new_beam(14L, span, w)
overhang_point <- function(span, overhang, p) new_beam(15L, span, overhang, p)
overhang_uniform <- function(span, overhang, w) new_beam(16L, span, overhang, w)

load_point <- function(a, p) structure(list(kind = 0L, args = num(c(a, p, 0, 0))), class = "rm_load")
load_couple <- function(a, m) structure(list(kind = 1L, args = num(c(a, m, 0, 0))), class = "rm_load")
load_distributed <- function(a1, a2, w1, w2) {
  structure(list(kind = 2L, args = num(c(a1, a2, w1, w2))), class = "rm_load")
}

supports_code <- function(supports) {
  codes <- c(simple_simple = 0L, fixed_free = 1L, fixed_fixed = 2L, fixed_simple = 3L)
  if (!is.character(supports) || length(supports) != 1L || !(supports %in% names(codes))) {
    stop("supports must be one of: ", paste(names(codes), collapse = ", "))
  }
  codes[[supports]]
}

pack_loads <- function(loads) {
  for (l in loads) if (!inherits(l, "rm_load")) stop("loads must be made with load_point, load_couple or load_distributed")
  list(kinds = as.integer(vapply(loads, function(l) l$kind, 0L)),
       args = num(unlist(lapply(loads, function(l) l$args))))
}

loaded_beam <- function(length, supports = "simple_simple", loads = list()) {
  p <- pack_loads(loads)
  structure(list(length = num(length)[1L], supports = supports_code(supports),
                 kinds = p$kinds, args = p$args), class = "rm_loaded_beam")
}

names4 <- function(v, n) stats::setNames(v, n)

reactions <- function(beam) {
  if (inherits(beam, "rm_uncertain_beam")) return(uncertain_beam(0L, beam, list()))
  v <- if (inherits(beam, "rm_loaded_beam")) {
    .Call(C_loaded_reactions, beam$length, beam$supports, beam$kinds, beam$args)
  } else {
    .Call(C_reactions, beam$kind, beam$args)
  }
  names4(v, c("force_a", "force_b", "moment_a", "moment_b"))
}

at <- function(beam, x, e, i) {
  if (inherits(beam, "rm_uncertain_beam") || any(vapply(list(x, e, i), inherits, FALSE, "uncertain"))) {
    return(uncertain_beam(1L, beam, list(x = x, e = e, i = i)))
  }
  x <- num(x)[1L]; e <- num(e)[1L]; i <- num(i)[1L]
  v <- if (inherits(beam, "rm_loaded_beam")) {
    .Call(C_loaded_at, beam$length, beam$supports, beam$kinds, beam$args, x, e, i)
  } else {
    .Call(C_at, beam$kind, beam$args, x, e, i)
  }
  names4(v, c("shear", "moment", "slope", "deflection"))
}

extreme_names <- c("moment_value", "moment_x", "deflection_value", "deflection_x")

extremes <- function(beam, e, i) {
  if (inherits(beam, "rm_uncertain_beam") || any(vapply(list(e, i), inherits, FALSE, "uncertain"))) {
    return(uncertain_beam(2L, beam, list(e = e, i = i)))
  }
  e <- num(e)[1L]; i <- num(i)[1L]
  v <- if (inherits(beam, "rm_loaded_beam")) {
    .Call(C_loaded_extremes, beam$length, beam$supports, beam$kinds, beam$args, e, i)
  } else {
    .Call(C_extremes, beam$kind, beam$args, e, i)
  }
  names4(v, extreme_names)
}

search_extremes <- function(beam, e, i, couples = numeric(0)) {
  if (inherits(beam, "rm_uncertain_beam") || any(vapply(list(e, i), inherits, FALSE, "uncertain"))) {
    if (length(couples)) stop("uncertain search_extremes requires no couples")
    nominal_call <- function() {
      b <- beam
      if (inherits(b, "rm_uncertain_beam")) {
        a <- vapply(b$inputs, function(x) if (inherits(x, "uncertain")) uncertain_value(x) else x, 0.0)
        b <- structure(list(kind = b$kind, args = c(a, rep(0, 4L - length(a)))), class = "rm_beam")
      }
      ee <- if (inherits(e, "uncertain")) uncertain_value(e) else e
      ii <- if (inherits(i, "uncertain")) uncertain_value(i) else i
      unname(search_extremes(b, ee, ii))
    }
    return(uncertain_beam(2L, beam, list(e = e, i = i), nominal_call))
  }
  if (inherits(beam, "rm_loaded_beam")) return(extremes(beam, e, i))
  names4(.Call(C_search_extremes, beam$kind, beam$args, num(e)[1L], num(i)[1L], num(couples)),
         extreme_names)
}

influence <- function(which, span, section, load_x, e = 1, i = 1) {
  inputs <- if (which < 2L) list(span = span, load_x = load_x) else if (which < 4L) {
    list(span = span, section = section, load_x = load_x)
  } else list(span = span, section = section, load_x = load_x, e = e, i = i)
  if (any(vapply(inputs, inherits, FALSE, "uncertain"))) return(propagate(3L + which, 0L, inputs))
  .Call(C_influence, as.integer(which), num(span)[1L], num(section)[1L], num(load_x)[1L],
        num(e)[1L], num(i)[1L])
}
influence_reaction_a <- function(span, load_x) influence(0L, span, 0, load_x)
influence_reaction_b <- function(span, load_x) influence(1L, span, 0, load_x)
influence_shear <- function(span, section, load_x) influence(2L, span, section, load_x)
influence_moment <- function(span, section, load_x) influence(3L, span, section, load_x)
influence_deflection <- function(span, section, load_x, e, i) influence(4L, span, section, load_x, e, i)
influence_slope <- function(span, section, load_x, e, i) influence(5L, span, section, load_x, e, i)

moving_max_moment_at <- function(span, section, axles, spacings) {
  names4(.Call(C_moving, num(span)[1L], num(section)[1L], num(axles), num(spacings)),
         c("value", "section", "front"))
}
moving_max_moment <- function(span, axles, spacings) {
  names4(.Call(C_moving, num(span)[1L], numeric(0), num(axles), num(spacings)),
         c("value", "section", "front"))
}

# spans: a data frame or matrix with columns length, w, p, a (one row per span).
span_numbers <- function(spans) {
  m <- as.matrix(spans)
  if (ncol(m) != 4L) stop("spans needs 4 columns: length, w, p, a")
  num(as.vector(t(m)))
}

continuous_span_ends <- function(spans) {
  v <- matrix(.Call(C_continuous_span_ends, span_numbers(spans)), ncol = 4L, byrow = TRUE)
  colnames(v) <- c("moment_left", "moment_right", "shear_left", "shear_right")
  v
}
continuous_at <- function(spans, span, x, e, i) {
  names4(.Call(C_continuous_at, span_numbers(spans), as.integer(span), num(x)[1L], num(e)[1L], num(i)[1L]),
         c("shear", "moment", "slope", "deflection"))
}
continuous_extremes <- function(spans, e, i) {
  v <- matrix(.Call(C_continuous_extremes, span_numbers(spans), num(e)[1L], num(i)[1L]),
              ncol = 4L, byrow = TRUE)
  colnames(v) <- extreme_names
  v
}

stiffness_span <- function(length, e, i, loads = list()) {
  p <- pack_loads(loads)
  list(num(length)[1L], num(e)[1L], num(i)[1L], p$kinds, p$args)
}
node_codes <- function(supports) {
  codes <- c(free = 0L, pinned = 1L, fixed = 2L)
  if (!is.character(supports) || !all(supports %in% names(codes))) {
    stop("supports must be made of: free, pinned, fixed")
  }
  as.integer(codes[supports])
}
stiffness_solve <- function(spans, supports) {
  names4(.Call(C_stiffness_solve, spans, node_codes(supports)),
         c("force_a", "force_b", "moment_a", "moment_b",
           "deflection_a", "slope_a", "deflection_b", "slope_b"))
}
stiffness_at <- function(spans, supports, span, x) {
  names4(.Call(C_stiffness_at, spans, node_codes(supports), as.integer(span), num(x)[1L]),
         c("shear", "moment", "slope", "deflection"))
}

version <- function() .Call(C_version)

# Whole beam calculation; case_kind 0..7 follows the C case order.
beam_check <- function(length, case_kind, a, load, e, i, extreme_fibre) {
  if (length(case_kind) != 1L || !is.finite(case_kind) || case_kind != trunc(case_kind)) {
    stop("case_kind must be an integer from 0 to 7")
  }
  v <- .Call(C_beam_check, num(length)[1L], as.integer(case_kind), num(a)[1L],
             num(load)[1L], num(e)[1L], num(i)[1L], num(extreme_fibre)[1L])
  names4(v, c("force_a", "force_b", "moment_a", "moment_b", "largest_shear",
              "moment_value", "moment_x", "deflection_value", "deflection_x",
              "stress", "span_ratio", "has_span_ratio"))
}
