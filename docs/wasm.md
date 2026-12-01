# WebAssembly module and JavaScript wrapper

The module is a thin layer over the Rust crate, with no import. It is not published.

## Status

| Part | Content | Status |
|---|---|---|
| 1 | Crate `wasm/`: call exports, the 17 beam types | done |
| 2 | The engine, the influence lines, the moving loads, the continuous beam | planned |
| 3 | JavaScript wrapper `wasm/js/` with types | planned |
| 4 | Gate step: build, types check, fixture replay under Node with equal bits | planned |
| 5 | Document, Node example, README | planned |

## Module ABI

All addresses are unsigned 32-bit offsets into exported `memory`. Lists contain f64 values; the f32 call rounds every argument to f32 before calculation and widens results to f64. One instance is for one thread. Rust panics trap (`WebAssembly.RuntimeError`).

| Export | Arguments | Return |
|---|---|---|
| `rm_beams_wasm_args` | count: u32 | argument address: u32; 0 above 16777216 |
| `rm_beams_wasm_call` | function: u32, what: u32 | status: i32 (f64 arithmetic) |
| `rm_beams_wasm_call_f32` | function: u32, what: u32 | status: i32 (f32 arithmetic) |
| `rm_beams_wasm_result_ptr` | none | result address: u32 |
| `rm_beams_wasm_result_len` | none | result count: u32 |
| `rm_beams_wasm_error_ptr` | none | error record address: u32 |
| `rm_beams_wasm_function_count` | none | 27: u32 |
| `rm_beams_wasm_function_name` | function: u32 | nul-terminated name address: u32; 0 above 26 |
| `rm_beams_wasm_status_name` | status: i32 | nul-terminated name address: u32 |
| `rm_beams_wasm_version` | none | nul-terminated core version address: u32 |

Call `rm_beams_wasm_args`, write the arguments, call `rm_beams_wasm_call` (or its f32 form), then read the results on status 0 or the error record otherwise. Argument allocation zeros the list. Reacquire JavaScript memory views after an allocating call: memory growth detaches old views. The next allocation may invalidate argument addresses; the next call may invalidate result addresses. Copy results before another call.

The 128-byte error record is little-endian: `expected` u64 at 0, `found` u64 at 8, `status` i32 at 16, `name` nul-terminated bytes[28] at 20, `reason` nul-terminated bytes[80] at 48. Success zeros the record; failures empty the result list. Status codes are 0 `ok`, 1 `invalid_input`, 2 `length_mismatch`, 3 `no_value`, 4 `null_pointer`, 5 `panic`, 6 `unknown_error` (shared with `capi/`), and 100 `bad_call`; unknown status names are `unknown`. A WASM panic traps rather than returning 5.

The `what` codes are 0 `new`, 1 `reactions`, 2 `at`, 3 `extremes`, 4 `value`. For functions 0–16, append no values for `new` or `reactions`, `x, e, i` for `at`, and `e, i` for `extremes` to the constructor list below. Results are: `new`: empty; `reactions`: `force_a, force_b, moment_a, moment_b`; `at`: `shear, moment, slope, deflection`; `extremes`: `moment value, moment x, deflection value, deflection x`. Every argument count must match exactly. `value` is reserved and returns 100.

| Number | Function | Constructor arguments | Results |
|---|---|---|---|
| 0 | simple_point | span, a, p | by `what`, as above |
| 1 | simple_uniform | span, w | by `what`, as above |
| 2 | simple_partial_uniform | span, a1, a2, w | by `what`, as above |
| 3 | simple_triangular | span, w | by `what`, as above |
| 4 | simple_couple | span, a, m | by `what`, as above |
| 5 | simple_end_moments | span, moment_a, moment_b | by `what`, as above |
| 6 | cantilever_point | length, a, p | by `what`, as above |
| 7 | cantilever_uniform | length, w | by `what`, as above |
| 8 | cantilever_end_couple | length, m | by `what`, as above |
| 9 | cantilever_partial_uniform | length, a1, a2, w | by `what`, as above |
| 10 | cantilever_triangular | length, w | by `what`, as above |
| 11 | fixed_point | span, a, p | by `what`, as above |
| 12 | fixed_uniform | span, w | by `what`, as above |
| 13 | propped_point | span, a, p | by `what`, as above |
| 14 | propped_uniform | span, w | by `what`, as above |
| 15 | overhang_point | span, overhang, p | by `what`, as above |
| 16 | overhang_uniform | span, overhang, w | by `what`, as above |
| 17 | loaded_beam | reserved | bad_call |
| 18 | loaded_beam_supports | reserved | bad_call |
| 19 | influence_reaction_a | reserved | bad_call |
| 20 | influence_reaction_b | reserved | bad_call |
| 21 | influence_shear | reserved | bad_call |
| 22 | influence_moment | reserved | bad_call |
| 23 | moving_max_moment_at | reserved | bad_call |
| 24 | moving_max_moment | reserved | bad_call |
| 25 | continuous_span_ends | reserved | bad_call |
| 26 | continuous_at | reserved | bad_call |
