Not caught before this row: 31. Killed by this row: 1. Listed as equivalent: 30.

# Mutation row 7: moving, continuous, overhang, fixed, propped, superposition

Killed: `src/overhang.rs` `OverhangBothPoint::ratios`, `self.a < self.left` to `>`. For an interior load the
mutant computes `1 + (left - a) / span` in place of `(end - a) / span`; the test
`overhang_both_point_interior_reactions_are_the_correctly_rounded_lever_ratios` in
`tests/mutants_7_moving_continuous.rs` compares the bits (span 3, a 2 differs by one ulp). It was applied
by hand and the test failed; then the change was undone.

The test `moving_max_moment_is_attained_and_not_beaten_by_any_section_on_a_grid` also passed with the
lines 162 and 169 bounds removed together (applied by hand, then undone). This supports the moving entries
below.

## Equivalent mutants

| Location | Mutation | Why it is equal |
|---|---|---|
| src/continuous.rs:99 `continuous_span_ends` | `N - 1` to `N / 1` | The extra pass `q = N - 1` writes only `diag[N - 1]` and `rhs[N - 1]`, and the back substitution reads only indices `0..=N - 2`. |
| src/continuous.rs:223 `SpanBeam::reactions` | col 34 `+` to `*` | Every simple part gives `moment_a` of `+0` or `-0` (`r * T::ZERO` in `SimpleEndMoments`), and `(0 * 0) + m` is `+0`, as is `0 + 0 + m`. |
| src/continuous.rs:223 | col 34 `+` to `-` | With zero terms, `(0 - 0) + m` is `+0`, as is `0 + 0 + m`. |
| src/continuous.rs:223 | col 47 `+` to `*` | `0 + (0 * m)` is `+0` for `m = ±0`. |
| src/continuous.rs:223 | col 47 `+` to `-` | `(0 + 0) - m` is `+0` for `m = ±0`. |
| src/continuous.rs:224 | col 34 `+` to `*` | Same as line 223, for `moment_b`. |
| src/continuous.rs:224 | col 34 `+` to `-` | Same as line 223, for `moment_b`. |
| src/continuous.rs:224 | col 47 `+` to `*` | Same as line 223, for `moment_b`. |
| src/continuous.rs:224 | col 47 `+` to `-` | Same as line 223, for `moment_b`. |
| src/fixed.rs:309 `FixedPartialUniform::at` | `x > self.a1` to `>=` | At `x == a1` both branches give `p = a1`. |
| src/fixed.rs:315 `FixedPartialUniform::at` | `x < self.a2` to `<=` | At `x == a2` both branches give `q = a2`. |
| src/moving.rs:162 `moving_max_moment` | `i > 0` to `<` | Removing the lower clamp only adds candidates with an axle off the span or a loaded axle left out; their value is at most the true moment there. Moment against front is concave between entry and exit events with convex kinks, so the maximum is always the unclamped candidate of the group on the span, which does not change. |
| src/moving.rs:163 | `+` to `-` | A smaller `lo` only widens the interval; same reason as line 162. |
| src/moving.rs:164 | `>` to `<` | `lo` becomes the smaller bound, so the interval only widens; same reason as line 162. |
| src/moving.rs:164 | `>` to `==` | `lo` is raised only on equality, so the interval only widens; same reason as line 162. |
| src/moving.rs:164 | `>` to `>=` | On equality, `lo = bound` assigns the same value. |
| src/moving.rs:169 | `j < len - 1` to `>` | The upper clamp is removed, so the interval only widens; same reason as line 162. |
| src/moving.rs:171 | `<` to `<=` | On equality, `hi = bound` assigns the same value. |
| src/moving.rs:171 | `<` to `==` | `hi` is lowered only on equality, so the interval only widens; same reason as line 162. |
| src/moving.rs:171 | `<` to `>` | `hi` becomes the larger bound, so the interval only widens; same reason as line 162. |
| src/moving.rs:190 | `front < lo` to `<=` | At `front == lo` both branches give `lo`. |
| src/moving.rs:190 | `front < lo` to `==` | The lower clamp is lost; an unclamped front puts a group axle at `x < 0`, where `unit_moment` is at most 0. The value is not above the true moment there; same reason as line 162. |
| src/moving.rs:192 | `front > hi` to `>=` | At `front == hi` both branches give `hi`. |
| src/overhang.rs:403 `OverhangBothPoint::at` | delete arm `(false, true, _) \| (true, _, true)` | The fall-through arms give `x - left` with `x == left`, or `end - x` with `x == end`: both are `+0`, the same as `T::ZERO`. |
| src/overhang.rs:418 | `z < 0` to `<=` | At `z == 0` both branches give `0`. |
| src/overhang.rs:419 | `z > limit` to `>=` | At `z == limit` both branches give `limit`. |
| src/propped.rs:274 `ProppedPartialUniform::shapes` | `x < a1` to `<=` | At `x == a1` both branches give `cut = a1`. |
| src/propped.rs:276 | `x > a2` to `>=` | At `x == a2` both branches give `cut = a2`. |
| src/superposition.rs:138 `LoadedBeam::terms` | `p * bracket` to `/` | The branch runs only for `x >= a`, where `bracket(x, a, 0)` returns exactly `T::ONE`, and `p / 1 == p * 1`. |
| src/superposition.rs:149 | `-m * bracket` to `/` | The branch runs only for `x >= a`, where `bracket(x, a, 0)` is exactly `T::ONE`. |

cargo-mutants was not run by this row: the call needed an approval that the session cannot give. The mutants
were applied by hand where a test was in doubt.
