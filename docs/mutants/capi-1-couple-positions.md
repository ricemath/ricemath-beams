Previously not caught: 5; killed by this row: 4; equivalent: 0 (1 more is a timeout, listed below).

Tests are in `capi/tests/mutants_1_couple_positions.rs`. Lines are from the commit named in the row.

| Location | Mutation | Result and checkable reason |
|---|---|---|
| `lib.rs:324`, `couple_positions` | body replaced with `vec![]` | Killed by `couple_positions_keeps_couples_in_load_order`: the real code returns `[2.5, 0.75]`. |
| `lib.rs:327`, `couple_positions` | delete arm `Load::Couple{a, ..}` | Killed by the same test: no couple position is collected. |
| `lib.rs:350`, `span_ends_dyn` | `>` to `>=` | Killed by `span_ends_accepts_exactly_sixteen_spans`: 16 spans must succeed. |
| `lib.rs:350`, `span_ends_dyn` | `>` to `==` | Killed by `span_ends_limit_error_comes_before_length_check`: 17 spans with an empty output must give the `spans` limit error, not `LengthMismatch`. |
| `lib.rs:644`, `continuous_extremes_vec` | `Ok(vec![])` | Killed by `continuous_extremes_export_matches_core`: the export would return the span limit error instead of status 0 and the core values. |

## Timeout

| Location | Mutation | Loop limit |
|---|---|---|
| `lib.rs:151`, `copy_text` | `-=` to `/=` | The loop `while !text.is_char_boundary(end)` has no other limit: with `end /= 1` the value does not change, so a text cut inside a multibyte character runs for ever. The real code stops because `end` falls by 1 each pass and index 0 is always a boundary. The code is not changed in this row. In the present code all `field` and `reason` texts are ASCII, so no test can reach the loop with a cut inside a character through an exported function; the location is reported in the answer.
