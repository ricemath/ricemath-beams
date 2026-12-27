# Given the page r/README.md, when its examples run in order in one new environment,
# then each example runs without error. An example is an r block that is followed by
# a text block with its printed output. Install commands and call-only blocks are left out.
test_that("the examples of r/README.md run in order", {
  page <- test_path("..", "..", "README.md")
  expect_true(file.exists(page), info = "r/README.md is missing")

  lines <- readLines(page, warn = FALSE)
  examples <- list()
  i <- 1
  while (i <= length(lines)) {
    if (identical(lines[i], "```r")) {
      close <- i + which(lines[(i + 1):length(lines)] == "```")[1]
      after <- close + 1
      while (after <= length(lines) && (!nzchar(lines[after]) || identical(lines[after], "It prints:"))) {
        after <- after + 1
      }
      if (after <= length(lines) && identical(lines[after], "```text")) {
        examples[[length(examples) + 1]] <- paste(lines[(i + 1):(close - 1)], collapse = "\n")
      }
      i <- close + 1
    } else {
      i <- i + 1
    }
  }
  expect_gt(length(examples), 0, label = "examples found on the page")

  env <- new.env(parent = globalenv())
  for (k in seq_along(examples)) {
    expr <- parse(text = examples[[k]], keep.source = FALSE)
    for (e in expr) {
      expect_no_error(
        capture.output(eval(e, envir = env)),
        message = paste("example", k, "stopped:", examples[[k]])
      )
    }
  }
})
