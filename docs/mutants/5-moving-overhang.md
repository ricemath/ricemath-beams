Not caught before this row: 39; killed by this row: 10; listed as equivalent: 28 (1 more is open, see below).

The locations are the line and column numbers from the mutation report. The production code is not changed.
The new tests are in `tests/mutants_5_moving_overhang.rs`.

## How the mutants were checked

This run did not use `cargo mutants`: the session could not start the tool. The mutants were applied by hand,
in two rounds. The tests ran against each round and then the source was restored. Each mutant listed
"verified" below made one of the new tests fail. Each new test also passes on the real code.

## Killed

| Location | Mutation | Test that fails | Check |
|---|---|---|---|
| `fixed.rs:305:29` | `-` to `+` | `fixed_partial_uniform_end_shear_equals_the_reaction_outside_the_load` | verified |
| `fixed.rs:308:14` | `<` to `<=` | `fixed_partial_uniform_full_load_keeps_the_signed_zero_at_each_clamped_end` (x = L) | verified |
| `fixed.rs:314:14` | `>` to `>=` | `fixed_partial_uniform_full_load_keeps_the_signed_zero_at_each_clamped_end` (x = 0) | verified |
| `overhang.rs:368:19` | `>` to `>=` | `overhang_both_point_load_on_a_support_gives_no_reaction_at_the_other_support` | verified |
| `overhang.rs:376:26` | `<` to `<=` | `overhang_both_point_load_on_a_support_gives_no_reaction_at_the_other_support` | by reading: at a = left, g = +0, so force_b = p * (-0) = -0 and the +0 assertion fails |
| `overhang.rs:376:26` | `<` to `==` | `overhang_both_point_load_on_a_support_gives_no_reaction_at_the_other_support` | by reading: same path as `<=` when a = left |
| `overhang.rs:401:27` | `<` to `<=` | `overhang_both_point_load_on_a_support_keeps_the_signed_zero_states` (slope) | verified |
| `overhang.rs:404:13` | delete arm `(false, _, true) \| (true, true, _)` | `overhang_both_point_support_deflection_is_exactly_zero_when_end_minus_left_rounds` | verified |
| `overhang.rs:432:45` | `>` to `==` | `overhang_both_point_load_on_a_support_keeps_the_signed_zero_states` (moment) | verified |
| `overhang.rs:432:45` | `>` to `>=` | `overhang_both_point_load_on_a_support_keeps_the_signed_zero_states` (moment) | verified |

## Open (not killed, not equivalent)

| Location | Mutation | Why it is still open |
|---|---|---|
| `overhang.rs:376:26` | `<` to `>` | An interior load then takes the reflected branch `(-g, 1 + g)`. That branch is the same as the real one in exact mathematics, so the two differ only by rounding. The thirds case in `overhang_both_point_interior_reactions_sum_to_the_load_for_thirds` still rounds to the same bits. A case that splits the two by rounding is still needed. |

## Equivalent

The first 21 rows are the same mutants that `docs/mutants/1-moving-continuous.md` lists as equivalent. The
code at those lines has not changed since then, so the same reasons apply.

| Location | Mutation | Code fact that makes it equal |
|---|---|---|
| `continuous.rs:99:23` | `-` to `/` | The extra elimination pass writes only the last diagonal and right-hand-side slots, and back substitution starts at index N-2, so it never reads them. |
| `continuous.rs:223:34` | `+` to `*` | Every `Simple*` part returns `moment_a = T::ZERO`, and +0 * +0 = +0 + +0. |
| `continuous.rs:223:34` | `+` to `-` | Every `Simple*` part returns `moment_a = T::ZERO`, and +0 - +0 = +0 + +0. |
| `continuous.rs:223:47` | `+` to `*` | All three parts are +0, so `u + p * m` is +0, the same as the sum. |
| `continuous.rs:223:47` | `+` to `-` | All three parts are +0, so +0 - +0 is +0, the same as the sum. |
| `continuous.rs:224:34` | `+` to `*` | Every `Simple*` part returns `moment_b = T::ZERO`, and +0 * +0 = +0 + +0. |
| `continuous.rs:224:34` | `+` to `-` | Every `Simple*` part returns `moment_b = T::ZERO`, and +0 - +0 = +0 + +0. |
| `continuous.rs:224:47` | `+` to `*` | All three parts are +0, so `u + p * m` is +0, the same as the sum. |
| `continuous.rs:224:47` | `+` to `-` | All three parts are +0, so +0 - +0 is +0, the same as the sum. |
| `moving.rs:162:18` | `>` to `<` | `i` is unsigned, so this only removes the preceding-axle bound. The candidates it adds leave out an axle that is on the span, so they cannot beat the best real candidate. |
| `moving.rs:163:34` | `+` to `-` | Offsets are not negative, so the lower bound only gets smaller and the extra candidates are the same redundant ones as at 162:18. |
| `moving.rs:164:26` | `>` to `<` | Taking the smaller bound only widens the group interval and adds redundant candidates. |
| `moving.rs:164:26` | `>` to `==` | Assigning an equal bound changes nothing, so this only removes the redundant preceding-axle bound. |
| `moving.rs:164:26` | `>` to `>=` | When `bound == lo`, writing `bound` to `lo` keeps the same bits. |
| `moving.rs:169:18` | `<` to `>` | `j` is never greater than `len - 1`, so this only removes the following-axle bound, which adds redundant candidates. |
| `moving.rs:171:26` | `<` to `<=` | When `bound == hi`, writing `bound` to `hi` keeps the same bits. |
| `moving.rs:171:26` | `<` to `==` | Assigning an equal bound changes nothing, so this only removes the redundant following-axle bound. |
| `moving.rs:171:26` | `<` to `>` | Taking the larger upper bound only widens the group interval and adds redundant candidates. |
| `moving.rs:190:34` | `<` to `<=` | When `front == lo`, clamping writes the same value. |
| `moving.rs:190:34` | `<` to `==` | Without the lower clamp, the only extra candidates leave out an axle that is on the span, so they cannot beat the best real candidate. |
| `moving.rs:192:33` | `>` to `>=` | When `front == hi`, clamping writes the same value. |
| `fixed.rs:309:26` | `>` to `>=` | When `x == a1`, `p` is `x` or `a1`, and those are the same bits. |
| `fixed.rs:315:26` | `<` to `<=` | When `x == a2`, `q` is `x` or `a2`, and those are the same bits. |
| `overhang.rs:403:13` | delete arm `(false, true, _) \| (true, _, true)` | The fallback arms give `x - left` with `x == left`, or `end - x` with `x == end`, and both are +0 like `T::ZERO`. |
| `overhang.rs:418:20` | `<` to `<=` | When `z == 0`, `z` is +0 (a difference of equal values), the same as `T::ZERO`. |
| `overhang.rs:419:20` | `>` to `>=` | When `z == limit`, clamping returns `limit`, which is the same value as `z`. |
| `propped.rs:274:24` | `<` to `<=` | When `x == a1`, `cut` is `a1` or `x`, and those are the same bits. |
| `propped.rs:276:21` | `>` to `>=` | When `x == a2`, `cut` is `a2` or `x`, and those are the same bits. |
