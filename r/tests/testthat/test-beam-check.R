# Given saved Rust results, when beam_check runs, then every stored field has the same bits.
test_that("beam_check replays the saved Rust results", {
  path <- "../../../tests/data/plain_api.txt"
  if (!file.exists(path)) skip("repository replay data is absent")
  rows <- grep("^bits beam_check::.* f64 ", readLines(path), value = TRUE)
  expect_length(rows, 9L)
  fields <- list(reactions = c("force_a", "force_b", "moment_a", "moment_b"),
                 extremes = c("moment_value", "moment_x", "deflection_value", "deflection_x"),
                 stress = c("largest_shear", "stress"))
  for (row in rows) {
    f <- strsplit(row, " ", fixed = TRUE)[[1L]]
    k <- as.integer(sub("case=", "", f[4L], fixed = TRUE))
    out <- beam_check(10 + k, 1, 0, 2.5 + k, 2100 + k, 3.25 + k, 3 + k)
    group <- sub("beam_check::", "", f[2L], fixed = TRUE)
    for (j in seq_along(fields[[group]])) {
      bytes <- writeBin(unname(out[[fields[[group]][j]]]), raw(), size = 8, endian = "big")
      expect_identical(paste(format(bytes), collapse = ""), f[4L + j])
    }
  }
})

test_that("beam_check preserves missing ratios and errors", {
  out <- beam_check(4, 1, 0, 0, 1, 1, 1)
  expect_equal(out[["has_span_ratio"]], 0)
  expect_true(is.na(out[["span_ratio"]]))
  expect_error(beam_check(0, 1, 0, 1, 1, 1, 1), "length")
  expect_error(beam_check(4, 1.5, 0, 1, 1, 1, 1), "case_kind")
})

# Given each case, when checked, then the reactions equal the component call.
test_that("beam_check handles every support and load case", {
  constructors <- list(simple_point, simple_uniform, cantilever_point, cantilever_uniform,
                       fixed_point, fixed_uniform, propped_point, propped_uniform)
  for (kind in 0:7) {
    args <- if (kind %% 2) list(6, 10) else list(6, 2, 10)
    beam <- do.call(constructors[[kind + 1L]], args)
    out <- beam_check(6, kind, 2, 10, 2100, 3, 0.2)
    expect_equal(out[c("force_a", "force_b", "moment_a", "moment_b")], reactions(beam))
    expect_equal(out[["has_span_ratio"]], 1)
    expect_equal(out[["span_ratio"]], 6 / abs(out[["deflection_value"]]))
  }
  expect_error(beam_check(4, 0, 5, 1, 1, 1, 1), "argument 'a'")
  expect_error(beam_check(4, 1, 0, 1, 0, 1, 1), "argument 'e'")
})
