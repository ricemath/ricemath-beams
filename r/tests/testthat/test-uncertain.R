# Given shared source coefficients, arithmetic retains their correlations.
measured <- function(nominal, std_dev = 0, terms = NULL) {
  if (is.null(terms)) terms <- stats::setNames(std_dev, paste0("s", runif(1)))
  structure(list(nominal = nominal, std_dev = sqrt(sum(terms^2)), terms = terms), class = "uncertain")
}
Ops.uncertain <- function(e1, e2) {
  if (!inherits(e1, "uncertain")) e1 <- measured(e1)
  if (!inherits(e2, "uncertain")) e2 <- measured(e2)
  keys <- union(names(e1$terms), names(e2$terms))
  a <- b <- stats::setNames(numeric(length(keys)), keys)
  a[names(e1$terms)] <- e1$terms; b[names(e2$terms)] <- e2$terms
  if (.Generic == "+") return(measured(e1$nominal + e2$nominal, terms = a + b))
  if (.Generic == "-") return(measured(e1$nominal - e2$nominal, terms = a - b))
  measured(e1$nominal * e2$nominal, terms = e2$nominal * a + e1$nominal * b)
}
covariance.uncertain <- function(a, b) {
  keys <- intersect(names(a$terms), names(b$terms))
  sum(a$terms[keys] * b$terms[keys])
}

registerS3method("Ops", "uncertain", Ops.uncertain)

test_that("shared input across calls retains covariance", {
  x <- measured(2, .01)
  a <- influence_reaction_a(4, x)
  b <- influence_reaction_b(4, x)
  expect_identical(a$nominal, influence_reaction_a(4, 2))
  expect_equal((a - b)$std_dev, .005)
  expect_equal((a - a)$std_dev, 0)
})

test_that("limits corners jumps and errors preserve C diagnostics", {
  expect_warning(influence_reaction_a(4, measured(.001, .01)), "load_x", class = "near_limit")
  expect_warning(influence_moment(4, 2, measured(2, .01)), class = "near_limit")
  expect_error(influence_reaction_a(4, measured(-1, .01)), "load_x")
  expect_error(influence_shear(4, 2, measured(2, .01)), "unavailable")
  expect_warning(r <- at(simple_point(4, measured(2, .01), 8), 2.001, 2, 3), class = "near_limit")
  expect_true(is.na(r$shear))
  expect_match(r$unavailable[["shear"]], "jump")
  expect_true(inherits(r$moment, "uncertain"))
})

test_that("oracle influence deviations agree with S3 propagation", {
  rows <- readLines("../../../tests/data/uncertain_reference.tsv")
  for (row in rows[!startsWith(rows, "#")]) {
    cells <- strsplit(row, "\t", fixed = TRUE)[[1L]]
    if (!startsWith(cells[1L], "influence")) next
    values <- as.double(strsplit(cells[2L], ",", fixed = TRUE)[[1L]])
    deviations <- as.double(strsplit(cells[3L], ",", fixed = TRUE)[[1L]])
    n <- length(values)
    corr <- if (cells[4L] == "none") diag(n) else matrix(as.double(strsplit(cells[4L], ",", fixed = TRUE)[[1L]]), nrow = n)
    factor <- t(chol(corr))
    inputs <- lapply(seq_len(n), function(k) measured(values[k], terms = stats::setNames(factor[k, ] * deviations[k], paste0("source", seq_len(n)))))
    result <- do.call(get(cells[1L]), inputs)
    expect_equal(result$std_dev, as.double(cells[6L]), tolerance = 1e-9)
  }
})

test_that("invalid standard deviations name the field", {
  for (bad in c(-1, Inf, -Inf, NaN)) {
    x <- measured(2)
    x$std_dev <- bad
    expect_error(influence_reaction_a(4, x), "std_dev")
  }
})

test_that("exact measured search preserves plain nominal bits", {
  plain <- search_extremes(simple_uniform(4.1, 8), 2, 3)
  uncertain <- search_extremes(simple_uniform(measured(4.1), 8), 2, 3)
  for (name in names(plain)) {
    expect_identical(uncertain[[name]]$nominal, unname(plain[[name]]))
    expect_identical(uncertain[[name]]$std_dev, 0)
  }
})

test_that("oracle beam deviations agree in each output field", {
  rows <- readLines("../../../tests/data/uncertain_reference.tsv")
  for (row in rows[!startsWith(rows, "#")]) {
    cells <- strsplit(row, "\t", fixed = TRUE)[[1L]]
    key <- strsplit(cells[1L], ":", fixed = TRUE)[[1L]]
    if (length(key) != 3L) next
    values <- as.double(strsplit(cells[2L], ",", fixed = TRUE)[[1L]])
    deviations <- as.double(strsplit(cells[3L], ",", fixed = TRUE)[[1L]])
    inputs <- Map(measured, values, deviations)
    count <- if (key[1L] %in% c("simple_point", "cantilever_point")) 3L else 2L
    beam <- do.call(get(key[1L]), inputs[seq_len(count)])
    result <- do.call(get(key[2L]), c(list(beam), inputs[-seq_len(count)]))
    field <- if (key[2L] == "extremes" && key[3L] %in% c("moment", "deflection")) paste0(key[3L], "_value") else key[3L]
    expect_equal(result[[field]]$std_dev, as.double(cells[6L]), tolerance = 1e-9)
  }
})
