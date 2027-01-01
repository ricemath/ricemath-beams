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
