# WebAssembly module and JavaScript wrapper

The module is a thin layer over the Rust crate, with no import. The npm package `@ricemath/beams` holds it.

## Status

| Part | Content | Status |
|---|---|---|
| 1 | Crate `wasm/`: call exports, the 17 beam types | done |
| 2 | The engine, the influence lines, the moving loads, the continuous beam | done |
| 3 | JavaScript wrapper `wasm/js/` with types | done |
| 4 | Gate step: build, types check, fixture replay under Node with equal bits | done |
| 5 | Document, Node example, README | done |

## Install from npm

The package is on the npm registry. Use Node 22 or later. Run:

```sh
npm install @ricemath/beams
```

The npm page is https://www.npmjs.com/package/@ricemath/beams. The package has the `.wasm` file inside. `load()` with no argument reads it.

## Build from source

From the repository root, the owner installs the Rust target once:

```sh
rustup target add wasm32-unknown-unknown
```

The gate does not install the target. Build the module with:

```sh
cargo build --release --target wasm32-unknown-unknown -p ricemath-beams-wasm
```

The output is `target/wasm32-unknown-unknown/release/ricemath_beams_wasm.wasm`.
There is no wasm-bindgen, wasm-pack or npm step.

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
| `rm_beams_wasm_function_count` | none | 31: u32 |
| `rm_beams_wasm_function_name` | function: u32 | nul-terminated name address: u32; 0 above 26 |
| `rm_beams_wasm_status_name` | status: i32 | nul-terminated name address: u32 |
| `rm_beams_wasm_version` | none | nul-terminated core version address: u32 |

Call `rm_beams_wasm_args`, write the arguments, call `rm_beams_wasm_call` (or its f32 form), then read the results on status 0 or the error record otherwise. Argument allocation zeros the list. Reacquire JavaScript memory views after an allocating call: memory growth detaches old views. The next allocation may invalidate argument addresses; the next call may invalidate result addresses. Copy results before another call.

The 128-byte error record is little-endian: `expected` u64 at 0, `found` u64 at 8, `status` i32 at 16, `name` nul-terminated bytes[28] at 20, `reason` nul-terminated bytes[80] at 48. Success zeros the record; failures empty the result list. Status codes are 0 `ok`, 1 `invalid_input`, 2 `length_mismatch`, 3 `no_value`, 4 `null_pointer`, 5 `panic`, 6 `unknown_error` (shared with `capi/`), and 100 `bad_call`; unknown status names are `unknown`. A WASM panic traps rather than returning 5.

The `what` codes are 0 `new`, 1 `reactions`, 2 `at`, 3 `extremes`, 4 `value`. For functions 0–16, append no values for `new` or `reactions`, `x, e, i` for `at`, and `e, i` for `extremes` to the constructor list below. Results are: `new`: empty; `reactions`: `force_a, force_b, moment_a, moment_b`; `at`: `shear, moment, slope, deflection`; `extremes`: `moment value, moment x, deflection value, deflection x`. Every argument count must match exactly. For functions 0–16, `value` returns 100.

Functions 17 and 18 take the same `what` codes 0–3, with the same values appended after their argument list and the same results. Functions 19–26 take only `what = 4` (`value`). Any other `what` returns 100.

A count or a code (`n`, `ns`, `N`, `kind`, `support code`, `span index`) is a whole number from 0 to 4294967295; anything else returns 100, as does a list that is shorter or longer than its counts say. Each load is 5 values, `kind` and 4 numbers: kind 0 point `a, p, 0, 0`; kind 1 couple `a, m, 0, 0`; kind 2 distributed `a1, a2, w1, w2`. Support codes are 0 simple-simple, 1 fixed-free, 2 fixed-fixed, 3 fixed-simple. An unknown load kind or support code returns status 1 with the name `loads` or `supports`. A continuous beam has at most 16 spans; a larger `N` (with a complete list) returns status 1 with the name `spans`. The argument list holds at most 16777216 values.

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
| 17 | loaded_beam | length, n, then n × (kind, 4 numbers) | by `what`, as above |
| 18 | loaded_beam_supports | support code, length, n, then n × (kind, 4 numbers) | by `what`, as above |
| 19 | influence_reaction_a | span, load_x | value |
| 20 | influence_reaction_b | span, load_x | value |
| 21 | influence_shear | span, section, load_x | value |
| 22 | influence_moment | span, section, load_x | value |
| 23 | moving_max_moment_at | span, section, n, ns, n axle loads, ns spacings | value, section, front |
| 24 | moving_max_moment | span, n, ns, n axle loads, ns spacings | value, section, front |
| 25 | continuous_span_ends | N, then N × (length, w, p, a) | N × (moment_left, moment_right, shear_left, shear_right) |
| 26 | continuous_at | N, then N × (length, w, p, a), span index, x, e, i | shear, moment, slope, deflection |

## JavaScript wrapper

`wasm/js/beams.js` is an ES module for Node 22 and browsers, with hand-written types in `wasm/js/beams.d.ts`. It computes nothing: every number comes from the module. The package is published on npm as `@ricemath/beams`. Its exports are `STATUS`, `BeamsError` and `load`.

`load(source)` takes the `.wasm` bytes (an `ArrayBuffer` or typed array) or a `WebAssembly.Module`. It returns `version`, `exports` (the instance exports), `functionNames` (the 31 names), `kinds` (the first 17 names: the beam kinds), `f64` and `f32`.

`f64` and `f32` have the same members. `kind` is a name of `kinds`; for `reactions`, `at` and `extremes`, `args` holds the constructor arguments in the table above.

| Member | Arguments | Result |
|---|---|---|
| `call` | name, what, args | `Float64Array` copy of the result list |
| `reactions` | kind, args | `{ forceA, forceB, momentA, momentB }` |
| `at` | kind, args, x, e, i | `{ shear, moment, slope, deflection }` |
| `extremes` | kind, args, e, i | `{ moment: { value, x }, deflection: { value, x } }` |
| `loadedReactions` | length, supports, loads | as `reactions` |
| `loadedAt` | length, supports, loads, x, e, i | as `at` |
| `loadedExtremes` | length, supports, loads, e, i | as `extremes` |
| `influenceReactionA` | span, loadX | number |
| `influenceReactionB` | span, loadX | number |
| `influenceShear` | span, section, loadX | number |
| `influenceMoment` | span, section, loadX | number |
| `movingMaxMomentAt` | span, section, axles, spacings | `{ value, section, front }` |
| `movingMaxMoment` | span, axles, spacings | `{ value, section, front }` |
| `continuousSpanEnds` | spans | array of `{ momentLeft, momentRight, shearLeft, shearRight }` |
| `continuousAt` | spans, span, x, e, i | as `at` |

`what` is `"new"`, `"reactions"`, `"at"`, `"extremes"` or `"value"`. `supports` is `"simple-simple"`, `"fixed-free"`, `"fixed-fixed"` or `"fixed-simple"`. Each load is `{ kind: "point", a, p }`, `{ kind: "couple", a, m }` or `{ kind: "distributed", a1, a2, w1, w2 }`. `spans` is an array of `{ length, w, p, a }`.

A failed call throws `BeamsError` with `name`, `status` (a value of `STATUS`), `code` (the status name), `input`, `reason`, `expected` and `found`. An unknown function name, `what`, beam kind, support name or load kind throws status 100 without a call of the module.

With `f32`, each argument is rounded to f32 and each result is an f32 value (held in a JavaScript number).

## Use from Node

Run this ES module from the repository root with Node 22. `readFileSync` supplies the module bytes to
`load`; the returned object gives access to both precisions.

```js
import { readFileSync } from "node:fs";
import { load } from "./wasm/js/beams.js";

const beams = await load(readFileSync("target/wasm32-unknown-unknown/release/ricemath_beams_wasm.wasm"));
const { forceA, forceB } = beams.f64.reactions("simple_uniform", [6, 10]);
console.log(forceA, forceB);
```

## Rules

- One instance is for one thread. Use a separate instance in each worker.
- The module has no import.
- The `f32` object rounds each argument to f32 and returns f32 values held in JavaScript numbers.
- A count or code must be a whole number from 0 to 4294967295.
- An argument list has at most 16777216 values. A continuous beam has at most 16 spans.
- A Rust panic is a `WebAssembly.RuntimeError` (a trap).
- The crate has no units. Use one consistent unit system; sign rules S1 to S7 of [PLAN.md](../PLAN.md) hold.
- `@ricemath/beams` in `wasm/js/package.json` is public on npm.
- A browser example page is not made yet.

## Tests and proof of equal bits

`tools/gate.sh` builds the module when Node and the Rust target are installed. It runs
`wasm/tests/check-types.mjs` to check the declared names, then `wasm/tests/replay.mjs` to replay every
fixture row under Node against native results from `wasm/examples/fixture_results.rs`, for f64 and f32.
The replay compares the bits of successful results and checks expected errors. The gate also runs the
example below and compares its output with this document. Without Node or the target, it prints
`SKIPPED:` lines for the WebAssembly checks and example.

## Example

The ES module [wasm/js/example.mjs](../wasm/js/example.mjs) prints reactions, extremes, responses in
both precisions, combined loads, a moving train, continuous span ends and a `BeamsError` record.
Numbers use `toPrecision(15)` for f64 and `toPrecision(6)` for f32; the error status is an integer.
The gate copies the built module to `target/wasm/` and runs:

```sh
node wasm/js/example.mjs target/wasm/ricemath_beams_wasm.wasm
```

<!-- expected output of wasm/js/example.mjs -->
```text
reactions 30.0000000000000 30.0000000000000 0.00000000000000 0.00000000000000
extremes 45.0000000000000 3.00000000000000 -0.0100446428571429 3.00000000000000
at -3.33333333333333 10.0000000000000 0.000165343915343915 -0.00228174603174603
at_f32 -3.33333 10.0000 0.000165344 -0.00228175
loaded extremes -20.8888888888889 0.00000000000000 -0.00130832882560196 2.82528716463913
moving 80.0000000000000 5.00000000000000 19.0000000000000
span ends 0.00000000000000 -6.00000000000000 4.50000000000000 -7.50000000000000 -6.00000000000000 0.00000000000000 7.50000000000000 -4.50000000000000
error 1 invalid_input span must be finite and greater than 0
```


## Numbers with uncertainty

Plain calls do not change. For the six influence functions and the supported closed-form beam
kinds, replace any numeric argument with `{ value, stdDev }`. Inputs count as independent.

```js
const plain = beams.f64.influenceReactionA(4, 2);
const measured = beams.f64.influenceReactionA(4, { value: 2, stdDev: 0.01 });
// measured.value === plain; measured.stdDev; measured.gradient (plain input order)
```

For linked inputs, use the returned full gradient with the covariance matrix:
`variance = sum(g[i] * g[j] * covariance[i][j])`. Do not pass a RiceMath `Uncertain`
object: it is rejected because its correlations would be lost. A zero standard deviation
marks an exact input. Negative, infinite or NaN standard deviations are errors naming `std_dev`.

Beam methods accept mixed inputs, for example
`beams.f64.at("simple_point", [4, {value: 2, stdDev: 0.01}, 3], 2, 21, 3)`.
Result fields are measured records; a jump makes that field `null` and adds its reason to
`unavailable`. Other fields remain available. A scalar jump throws. A `near_limit` warning
is returned in `warnings` and sent to `console.warn`; it preserves the result.
The supported beam kinds are simple point, uniform, triangular and end moments;
cantilever point, uniform, triangular and end couple; fixed uniform; and propped uniform.
End moments have no uncertain extremes. Slice-based functions have no uncertain form.

See [Numbers with an uncertainty](https://github.com/ricemath/ricemath-beams/blob/main/docs/guide/numbers-with-an-uncertainty.md) for plain and uncertain calls,
`near_limit` warnings, unavailable outputs and correlated inputs.
