# Given each function of the header, when called from R, then its result agrees with
# the textbook closed form (computed here from the formula) or with a direct C result.
tol <- 1e-9
E <- 200e9
I <- 8e-5

test_that("simple uniform beam: reactions, response and extremes", {
  b <- simple_uniform(6, 10)
  r <- reactions(b)
  expect_equal(unname(r[["force_a"]]), 30, tolerance = tol)
  expect_equal(unname(r[["force_b"]]), 30, tolerance = tol)
  s <- at(b, 3, E, I)
  expect_equal(s[["moment"]], 10 * 6^2 / 8, tolerance = tol)
  expect_equal(s[["deflection"]], -5 * 10 * 6^4 / (384 * E * I), tolerance = 1e-8)
  x <- extremes(b, E, I)
  expect_equal(x[["moment_value"]], 45, tolerance = tol)
  expect_equal(x[["moment_x"]], 3, tolerance = tol)
})

test_that("simple point load and a search for extremes", {
  b <- simple_point(6, 2, 10)
  r <- reactions(b)
  expect_equal(r[["force_a"]], 10 * 4 / 6, tolerance = tol)
  expect_equal(r[["force_b"]], 10 * 2 / 6, tolerance = tol)
  s <- search_extremes(simple_uniform(6, 10), E, I)
  expect_equal(s[["moment_value"]], 45, tolerance = 1e-6)
})

test_that("cantilever and fixed beams give the textbook values", {
  expect_equal(reactions(cantilever_uniform(4, 5))[["moment_a"]] |> abs(), 5 * 16 / 2, tolerance = tol)
  expect_equal(at(cantilever_point(4, 4, 8), 4, E, I)[["deflection"]],
               -8 * 4^3 / (3 * E * I), tolerance = 1e-8)
  expect_equal(abs(reactions(fixed_uniform(6, 10))[["moment_a"]]), 10 * 36 / 12, tolerance = tol)
})

test_that("all 17 beam kinds can be made and give reactions", {
  beams <- list(simple_point(6, 2, 1), simple_uniform(6, 1), simple_partial_uniform(6, 1, 3, 1),
                simple_triangular(6, 1), simple_couple(6, 2, 1), simple_end_moments(6, 1, 1),
                cantilever_point(6, 2, 1), cantilever_uniform(6, 1), cantilever_end_couple(6, 1),
                cantilever_partial_uniform(6, 1, 3, 1), cantilever_triangular(6, 1),
                fixed_point(6, 2, 1), fixed_uniform(6, 1), propped_point(6, 2, 1),
                propped_uniform(6, 1), overhang_point(6, 2, 1), overhang_uniform(6, 2, 1))
  for (b in beams) expect_length(reactions(b), 4L)
})

test_that("loaded beam superposition equals the single-load beam", {
  lb <- loaded_beam(6, "simple_simple", list(load_point(2, 10)))
  expect_equal(reactions(lb), reactions(simple_point(6, 2, 10)), tolerance = tol)
  expect_equal(at(lb, 3, E, I), at(simple_point(6, 2, 10), 3, E, I), tolerance = 1e-8)
  expect_equal(extremes(lb, E, I)[["moment_value"]], 10 * 4 * 2 / 6, tolerance = 1e-6)
  d <- loaded_beam(6, "simple_simple", list(load_distributed(0, 6, 10, 10), load_couple(3, 0)))
  expect_equal(reactions(d)[["force_a"]], 30, tolerance = tol)
})

test_that("influence lines match the statics of a simple span", {
  expect_equal(influence_reaction_a(6, 1.5), 1 - 1.5 / 6, tolerance = tol)
  expect_equal(influence_reaction_b(6, 1.5), 1.5 / 6, tolerance = tol)
  expect_equal(influence_moment(6, 3, 2), 2 * 3 / 6 * 1, tolerance = tol)
  expect_equal(influence_shear(6, 3, 1), -1 / 6, tolerance = tol)
  expect_true(is.finite(influence_deflection(6, 3, 2, E, I)))
  expect_true(is.finite(influence_slope(6, 3, 2, E, I)))
})

test_that("moving loads: one axle at mid span gives P L / 4", {
  m <- moving_max_moment(6, 10, numeric(0))
  expect_equal(m[["value"]], 10 * 6 / 4, tolerance = tol)
  m2 <- moving_max_moment_at(6, 3, c(10, 10), 1.5)
  expect_true(m2[["value"]] >= 10 * 6 / 4 - tol)
})

test_that("continuous beam: one span equals the simple span", {
  sp <- data.frame(length = 6, w = 10, p = 0, a = 0)
  ends <- continuous_span_ends(sp)
  expect_equal(unname(ends[1, "moment_left"]), 0, tolerance = tol)
  expect_equal(abs(unname(ends[1, "shear_left"])), 30, tolerance = tol)
  expect_equal(continuous_at(sp, 0, 3, E, I)[["moment"]], 45, tolerance = 1e-8)
  expect_equal(continuous_extremes(sp, E, I)[1, "moment_value"], 45, ignore_attr = TRUE, tolerance = 1e-6)
})

test_that("stiffness method: a pinned span gives the simple reactions", {
  s <- list(stiffness_span(6, E, I, list(load_distributed(0, 6, 10, 10))))
  sol <- stiffness_solve(s, c("pinned", "pinned"))
  expect_equal(sol[["force_a"]], 30, tolerance = 1e-8)
  expect_equal(sol[["force_b"]], 30, tolerance = 1e-8)
  expect_equal(stiffness_at(s, c("pinned", "pinned"), 0, 3)[["moment"]], 45, tolerance = 1e-8)
})

test_that("version is a text", {
  expect_type(version(), "character")
})

# Given input the C library rejects, when a function is called, then R gets an error
# and the session goes on.
test_that("rejected input gives an R error", {
  expect_error(reactions(simple_point(0, 2, 10)), "invalid_input")
  expect_error(at(simple_uniform(6, 10), 7, E, I), "x")
  expect_error(at(simple_uniform(6, 10), 3, -1, I))
  expect_error(influence_reaction_a(-1, 0))
  expect_error(influence_reaction_a(6, NaN))
  expect_error(moving_max_moment(6, c(1, 2), numeric(0)), "length_mismatch")
  expect_error(loaded_beam(6, "bad"), "supports")
  expect_error(continuous_span_ends(data.frame(length = -1, w = 1, p = 0, a = 0)))
  expect_error(stiffness_solve(list(stiffness_span(6, E, I)), c("pinned")))
  expect_equal(unname(reactions(simple_uniform(6, 10))[["force_a"]]), 30)
})
