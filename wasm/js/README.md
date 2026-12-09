# @ricemath/beams

This package calculates reactions, shear, moment, slope and deflection of beams, in f64 and f32. The JavaScript wrapper computes nothing. Every number comes from the packaged `.wasm` file.

## Install

```sh
npm install @ricemath/beams
```

Use Node 22 or later. The package is an ES module only.

## Example (Node)

```js
import { load } from "@ricemath/beams";

// With no argument, load() reads the beams.wasm file of the package.
const beams = await load();

// Simple span of 6 with a uniform load of 10.
const r = beams.f64.reactions("simple_uniform", [6, 10]);
console.log(r.forceA, r.forceB); // 30 30

// Largest moment and its position (E and I are 1 here).
const e = beams.f64.extremes("simple_uniform", [6, 10], 1, 1);
console.log(e.moment.value, e.moment.x); // 45 3

// An invalid span throws a BeamsError.
try {
  beams.f64.reactions("simple_uniform", [-6, 10]);
} catch (error) {
  console.log(error.name, error.code); // BeamsError invalid_input
}
```

## Example (browser)

In a browser, `load()` fetches `beams.wasm` from the URL next to `beams.js`.
A bundler can move the file. Then give `load()` the bytes or a compiled module.

```js
import { load } from "@ricemath/beams";

const bytes = await (await fetch("/assets/beams.wasm")).arrayBuffer();
const beams = await load(bytes);
// Or: await load(await WebAssembly.compileStreaming(fetch("/assets/beams.wasm")));
```

## Functions

`load()` returns `version`, `exports`, `functionNames`, `kinds`, `f64` and `f32`. The objects `f64` and `f32` have the same members. `kind` is a name from `kinds`, for example `simple_uniform`.

| Member | Arguments | Result |
|---|---|---|
| `call` | name, what, args | `Float64Array` copy of the result list |
| `reactions` | kind, args | `{ forceA, forceB, momentA, momentB }` |
| `at` | kind, args, x, e, i | `{ shear, moment, slope, deflection }` |
| `extremes` | kind, args, e, i | `{ moment: { value, x }, deflection: { value, x } }` |
| `loadedReactions` | length, supports, loads | as `reactions` |
| `loadedAt` | length, supports, loads, x, e, i | as `at` |
| `loadedExtremes` | length, supports, loads, e, i | as `extremes` |
| `influenceReactionA`, `influenceReactionB` | span, loadX | number |
| `influenceShear`, `influenceMoment` | span, section, loadX | number |
| `influenceDeflection`, `influenceSlope` | span, section, loadX, e, i | number |
| `searchExtremes` | kind, args, e, i, couples | as `extremes` |
| `continuousExtremes` | spans, e, i | array of `extremes` |
| `movingMaxMomentAt` | span, section, axles, spacings | `{ value, section, front }` |
| `movingMaxMoment` | span, axles, spacings | `{ value, section, front }` |
| `continuousSpanEnds` | spans | array of `{ momentLeft, momentRight, shearLeft, shearRight }` |
| `continuousAt` | spans, span, x, e, i | as `at` |

The package also exports `STATUS` and `BeamsError`.

## Errors

A failed call throws `BeamsError`. It has `name`, `status`, `code`, `input`, `reason`, `expected` and `found`. `status` is a value of `STATUS`. `code` is the status name.

| Status | Code |
|---|---|
| 0 | `ok` |
| 1 | `invalid_input` |
| 2 | `length_mismatch` |
| 3 | `no_value` |
| 4 | `null_pointer` |
| 5 | `panic` |
| 6 | `unknown_error` |
| 100 | `bad_call` |

An unknown function name, `what`, beam kind, support name or load kind throws status 100. The module is not called in that case.

## Numbers and accuracy

All values are JavaScript numbers. The `f64` object uses f64 arithmetic. The `f32` object rounds each argument to f32 and returns f32 values held in JavaScript numbers.

The crate has no units. Use one consistent unit system.

A count or a code must be a whole number from 0 to 4294967295. An argument list has at most 16777216 values. A continuous beam has at most 16 spans. One instance is for one thread.

## Documentation

All functions, units, sign rules and errors:
[https://github.com/ricemath/ricemath-beams/blob/HEAD/docs/wasm.md](https://github.com/ricemath/ricemath-beams/blob/HEAD/docs/wasm.md).

## Licence

MIT OR Apache-2.0, at your option. See `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE`.
