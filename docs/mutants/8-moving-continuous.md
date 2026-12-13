Not caught before this row: 30. Killed by this row: 0. Listed as equivalent: 30.

# Mutation row 8: moving, continuous, overhang, fixed, propped, superposition

The 30 mutants are the same places that `docs/mutants/7-moving-continuous.md` analyses. Row 7 killed the
one that a test could see (`OverhangBothPoint::ratios`). The 30 below were checked in the code again; none
changes any value, status or count that a caller can see. The test
`moving_max_moment_section_and_front_stay_on_the_span_and_match_exact_cases` in
`tests/mutants_8_moving_continuous.rs` adds exact-value cases (one axle, an axle pair, a spacing equal to
the span, an all-zero train) for the moving clamps; it passes with the real code.

cargo-mutants could not be run by this row: the call needed an approval that the session cannot give. The
row was not able to confirm the count of killed mutants by the tool.

## Equivalent mutants

| Location | Mutation | Why it is equal |
|---|---|---|
| src/continuous.rs:99 `continuous_span_ends` | `N - 1` to `N / 1` | The extra pass writes only `diag[N - 1]` and `rhs[N - 1]`, and the back substitution reads only indices `0..=N - 2`. |
| src/continuous.rs:223 `SpanBeam::reactions` | col 34 `+` to `*` | Every simple part gives `moment_a` of `+0` or `-0`, and `(0 * 0) + m` is `+0`, as is `0 + 0 + m`. |
| src/continuous.rs:223 | col 34 `+` to `-` | With zero terms, `(0 - 0) + m` is `+0`, as is `0 + 0 + m`. |
| src/continuous.rs:223 | col 47 `+` to `*` | `0 + (0 * m)` is `+0` for `m = ±0`. |
| src/continuous.rs:223 | col 47 `+` to `-` | `(0 + 0) - m` is `+0` for `m = ±0`. |
| src/continuous.rs:224 | col 34 `+` to `*` | Same as line 223, for `moment_b`. |
| src/continuous.rs:224 | col 34 `+` to `-` | Same as line 223, for `moment_b`. |
| src/continuous.rs:224 | col 47 `+` to `*` | Same as line 223, for `moment_b`. |
| src/continuous.rs:224 | col 47 `+` to `-` | Same as line 223, for `moment_b`. |
| src/fixed.rs:309 `FixedPartialUniform::at` | `x > self.a1` to `>=` | At `x == a1` both branches give `p = a1`. |
| src/fixed.rs:315 `FixedPartialUniform::at` | `x < self.a2` to `<=` | At `x == a2` both branches give `q = a2`. |
| src/moving.rs:162 `moving_max_moment` | `i > 0` to `<` | Removing the lower clamp only adds candidates with an axle off the span; the best candidate is the unclamped one of a group on the span, so the result does not change. |
| src/moving.rs:163 | `+` to `-` | A smaller `lo` only widens the interval; same reason as line 162. |
| src/moving.rs:164 | `>` to `<` | `lo` becomes the smaller bound, so the interval only widens; same reason as line 162. |
| src/moving.rs:164 | `>` to `==` | `lo` is raised only on equality, so the interval only widens; same reason as line 162. |
| src/moving.rs:164 | `>` to `>=` | On equality, `lo = bound` assigns the same value. |
| src/moving.rs:169 | `j < len - 1` to `>` | The upper clamp is removed, so the interval only widens; same reason as line 162. |
| src/moving.rs:171 | `<` to `<=` | On equality, `hi = bound` assigns the same value. |
| src/moving.rs:171 | `<` to `==` | `hi` is lowered only on equality, so the interval only widens; same reason as line 162. |
| src/moving.rs:171 | `<` to `>` | `hi` becomes the larger bound, so the interval only widens; same reason as line 162. |
| src/moving.rs:190 | `front < lo` to `<=` | At `front == lo` both branches give `lo`. |
| src/moving.rs:190 | `front < lo` to `==` | The lower clamp is lost; an axle at `x < 0` has a unit moment of at most 0, so the value is not above the true moment. |
| src/moving.rs:192 | `front > hi` to `>=` | At `front == hi` both branches give `hi`. |
| src/overhang.rs:403 `OverhangBothPoint::at` | delete arm `(false, true, _) \| (true, _, true)` | The fall-through arms give `x - left` with `x == left`, or `end - x` with `x == end`: both are `+0`, the same as `T::ZERO`. |
| src/overhang.rs:418 | `z < 0` to `<=` | At `z == 0` both branches give `0`. |
| src/overhang.rs:419 | `z > limit` to `>=` | At `z == limit` both branches give `limit`. |
| src/propped.rs:274 `ProppedPartialUniform::shapes` | `x < a1` to `<=` | At `x == a1` both branches give `cut = a1`. |
| src/propped.rs:276 | `x > a2` to `>=` | At `x == a2` both branches give `cut = a2`. |
| src/superposition.rs:138 `LoadedBeam::terms` | `p * bracket` to `/` | The branch runs only for `x >= a`, where `bracket(x, a, 0)` is exactly `T::ONE`, and `p / 1 == p * 1`. |
| src/superposition.rs:149 | `-m * bracket` to `/` | The branch runs only for `x >= a`, where `bracket(x, a, 0)` is exactly `T::ONE`. |
