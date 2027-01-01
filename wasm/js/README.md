# @ricemath/beams, for JavaScript and TypeScript

**Languages:** [Rust](https://github.com/ricemath/ricemath-beams/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-beams/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-beams/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-beams/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-beams/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-beams/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-beams/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-beams/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-beams/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-beams/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-beams/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-beams/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-beams/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-beams/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-beams/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-beams/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-beams/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-beams/blob/main/cobol/README.md)

A beam is a long, stiff bar that carries weight, like a joist under a floor or a shelf on a wall. When a weight sits on a beam, the beam bends a little. This library tells you how much it bends and how hard the beam and its supports work. You give it the length of the beam, how it is held and what weight it carries. It gives back numbers that you can check against a limit. Engineers, builders, students and design programs use it. For example, give it a 4 metre beam on two supports with a weight of 10 kilonewtons in the middle (a kilonewton is a force of about 100 kilograms of weight). It answers that each support carries 5 kilonewtons.

`@ricemath/beams` is the JavaScript and TypeScript package of this library. It works in Node and in the browser. It has types for TypeScript. The JavaScript wrapper computes nothing. Every number comes from the packaged `.wasm` file, and it is the same number that the Rust library gives.

## Install

```sh
npm install @ricemath/beams
```

- Package: `@ricemath/beams` on npm, release 0.1.1 (2026-12-10).
- Use Node 22 or later, or a browser that runs WebAssembly. The package is an ES module only.
- Import line: `import { load } from "@ricemath/beams";`

In a browser, `load()` fetches `beams.wasm` from the URL next to `beams.js`. A bundler can move the file. Then give `load()` the bytes or a compiled module:

```js
import { load } from "@ricemath/beams";

const bytes = await (await fetch("/assets/beams.wasm")).arrayBuffer();
const beams = await load(bytes);
// Or: await load(await WebAssembly.compileStreaming(fetch("/assets/beams.wasm")));
```

## Quick start

This program runs in Node. It gets reactions and the largest moment of a simple span of 6 with an even load of 10. `E` and `I` are 1 here.

```js
import { load } from "@ricemath/beams";

const beams = await load();
const r = beams.f64.reactions("simple_uniform", [6, 10]);
console.log(r.forceA, r.forceB);

const e = beams.f64.extremes("simple_uniform", [6, 10], 1, 1);
console.log(e.moment.value, e.moment.x);
```

```text
30 30
45 3
```

This program shows an error. A span below 0 throws a `BeamsError`.

```js
import { BeamsError, load } from "@ricemath/beams";

const beams = await load();

try {
  beams.f64.reactions("simple_uniform", [-6, 10]);
} catch (error) {
  console.log(error instanceof BeamsError, error.code, error.input, error.reason);
}
```

```text
true invalid_input span must be finite and greater than 0
```

## Functions

These are the functions. `f64` and `f32` have the same members. Click a name to read its section.

- Beam types (a `kind` for `reactions`, `at`, `extremes` and `searchExtremes`): [`simple_point`](#simple_point), [`simple_uniform`](#simple_uniform), [`simple_partial_uniform`](#simple_partial_uniform), [`simple_triangular`](#simple_triangular), [`simple_couple`](#simple_couple), [`simple_end_moments`](#simple_end_moments), [`cantilever_point`](#cantilever_point), [`cantilever_uniform`](#cantilever_uniform), [`cantilever_end_couple`](#cantilever_end_couple), [`cantilever_partial_uniform`](#cantilever_partial_uniform), [`cantilever_triangular`](#cantilever_triangular), [`fixed_point`](#fixed_point), [`fixed_uniform`](#fixed_uniform), [`propped_point`](#propped_point), [`propped_uniform`](#propped_uniform), [`overhang_point`](#overhang_point), [`overhang_uniform`](#overhang_uniform).
- Results of a beam: [`reactions`](#reactions), [`at`](#at), [`extremes`](#extremes), [`searchExtremes`](#searchExtremes).
- Many loads on one beam: [`loaded_beam`](#loaded_beam) (`loadedReactions`, `loadedAt`, `loadedExtremes`).
- Influence lines: [`influenceReactionA`](#influencereactiona), [`influenceReactionB`](#influencereactionb), [`influenceShear`](#influenceshear), [`influenceMoment`](#influencemoment), [`influenceDeflection`](#influencedeflection), [`influenceSlope`](#influenceslope).
- Moving loads: [`movingMaxMomentAt`](#movingmaxmomentat), [`movingMaxMoment`](#movingmaxmoment).
- Continuous beams: [`continuousSpanEnds`](#continuousspanends), [`continuousAt`](#continuousat), [`continuousExtremes`](#continuousextremes).
- General stiffness method: [`stiffnessSolve`](#stiffnesssolve), [`stiffnessAt`](#stiffnessat).
- Whole check of one beam: [`beamCheck`](#beamcheck).
- Raw call: [`call`](#call).

`load()` returns `version`, `exports`, `functionNames`, `kinds`, `f64`, `f32` and `stiffness`. The package also exports `STATUS` and `BeamsError`.

Not in this language: ExactNumber, Fraction, length

### `simple_point`

- **In plain words:** Answers: what happens in a beam that rests on two supports, with one heavy weight on it? Use it for a plank on two blocks with one load.

- **Call:** `beams.f64.reactions("simple_point", [span, a, p])`, `beams.f64.at("simple_point", [span, a, p], x, e, i)` and `beams.f64.extremes("simple_point", [span, a, p], e, i)`. Use `beams.f32` for single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `kind` | `string` | none | The name of the beam type: `"simple_point"`. | A name from `beams.kinds`. |
| `args` | `ArrayLike<number>` | see rows below | The values `[span, a, p]`, in this order. | Exactly 3 values. |
| `args` item `span` | `number` | length | Length of the beam between its supports. | Above 0, finite. |
| `args` item `a` | `number` | length | Where the force or couple acts, measured from the left end (from the wall for a cantilever). | From 0 up to the span or length, finite. |
| `args` item `p` | `number` | force | The force. Positive means down. | Any finite number. |

- **Result:** `reactions` gives `{ forceA, forceB, momentA, momentB }`: forces are positive up, moments are in force times length. `at` gives `{ shear, moment, slope, deflection }`, with the slope in radians. `extremes` gives `{ moment: { value, x }, deflection: { value, x } }`. All are numbers. The sections `reactions`, `at` and `extremes` give the details.

- **Errors:** It throws `BeamsError` with `code` `invalid_input` when an input is not a finite number, `span` is 0 or less, or `a` is outside the beam. The error names the input. Inputs are checked in the order of the argument list. An unknown `kind`, or a wrong number of values in `args`, throws code `bad_call` (status 100).

- **Example:**

```js
import { load } from "@ricemath/beams";

const beams = await load();
const r = beams.f64.reactions("simple_point", [6, 2, 10]);
console.log(JSON.stringify(r));
const e = beams.f64.extremes("simple_point", [6, 2, 10], 210e6, 8e-5);
console.log(JSON.stringify(e));
```

```text
{"forceA":6.666666666666666,"forceB":3.333333333333333,"momentA":0,"momentB":0}
{"moment":{"value":13.333333333333332,"x":2},"deflection":{"value":-0.0023040467892140415,"x":2.734013676289096}}
```

- **Method:** Uses the standard textbook equations for a simply supported beam with one point force.

### `simple_uniform`

- **In plain words:** Answers: what happens in a beam on two supports when a load is spread evenly along its whole length? Use it for a floor joist that carries a floor.

- **Call:** `beams.f64.reactions("simple_uniform", [span, w])`, `beams.f64.at("simple_uniform", [span, w], x, e, i)` and `beams.f64.extremes("simple_uniform", [span, w], e, i)`. Use `beams.f32` for single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `kind` | `string` | none | The name of the beam type: `"simple_uniform"`. | A name from `beams.kinds`. |
| `args` | `ArrayLike<number>` | see rows below | The values `[span, w]`, in this order. | Exactly 2 values. |
| `args` item `span` | `number` | length | Length of the beam between its supports. | Above 0, finite. |
| `args` item `w` | `number` | force per length | The even load for each unit of length. Positive means down. | Any finite number. |

- **Result:** `reactions` gives `{ forceA, forceB, momentA, momentB }`: forces are positive up, moments are in force times length. `at` gives `{ shear, moment, slope, deflection }`, with the slope in radians. `extremes` gives `{ moment: { value, x }, deflection: { value, x } }`. All are numbers. The sections `reactions`, `at` and `extremes` give the details.

- **Errors:** It throws `BeamsError` with `code` `invalid_input` when an input is not a finite number, or `span` is 0 or less. The error names the input. Inputs are checked in the order of the argument list. An unknown `kind`, or a wrong number of values in `args`, throws code `bad_call` (status 100).

- **Example:**

```js
import { load } from "@ricemath/beams";

const beams = await load();
const r = beams.f64.reactions("simple_uniform", [6, 10]);
console.log(JSON.stringify(r));
const e = beams.f64.extremes("simple_uniform", [6, 10], 210e6, 8e-5);
console.log(JSON.stringify(e));
```

```text
{"forceA":30,"forceB":30,"momentA":0,"momentB":0}
{"moment":{"value":45,"x":3},"deflection":{"value":-0.010044642857142856,"x":3}}
```

- **Method:** Uses the standard textbook equations for a simply supported beam with an even load.

### `simple_partial_uniform`

- **In plain words:** Answers: what happens in a beam on two supports when an even load covers only a part of it? Use it for a pile of bricks that lies on a part of a plank.

- **Call:** `beams.f64.reactions("simple_partial_uniform", [span, a1, a2, w])`, `beams.f64.at("simple_partial_uniform", [span, a1, a2, w], x, e, i)` and `beams.f64.extremes("simple_partial_uniform", [span, a1, a2, w], e, i)`. Use `beams.f32` for single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `kind` | `string` | none | The name of the beam type: `"simple_partial_uniform"`. | A name from `beams.kinds`. |
| `args` | `ArrayLike<number>` | see rows below | The values `[span, a1, a2, w]`, in this order. | Exactly 4 values. |
| `args` item `span` | `number` | length | Length of the beam between its supports. | Above 0, finite. |
| `args` item `a1` | `number` | length | Where the load starts, measured from the left end (from the wall for a cantilever). | 0 <= a1 < a2, finite. |
| `args` item `a2` | `number` | length | Where the load ends. It is a position, not a width. | a1 < a2 <= span or length, finite. |
| `args` item `w` | `number` | force per length | The even load for each unit of length. Positive means down. | Any finite number. |

- **Result:** `reactions` gives `{ forceA, forceB, momentA, momentB }`: forces are positive up, moments are in force times length. `at` gives `{ shear, moment, slope, deflection }`, with the slope in radians. `extremes` gives `{ moment: { value, x }, deflection: { value, x } }`. All are numbers. The sections `reactions`, `at` and `extremes` give the details.

- **Errors:** It throws `BeamsError` with `code` `invalid_input` when an input is not a finite number, `span` is 0 or less, a position is outside the beam, or `a2` is not greater than `a1`. The error names the input. Inputs are checked in the order of the argument list. An unknown `kind`, or a wrong number of values in `args`, throws code `bad_call` (status 100).

- **Example:**

```js
import { load } from "@ricemath/beams";

const beams = await load();
const r = beams.f64.reactions("simple_partial_uniform", [6, 1, 4, 10]);
console.log(JSON.stringify(r));
const e = beams.f64.extremes("simple_partial_uniform", [6, 1, 4, 10], 210e6, 8e-5);
console.log(JSON.stringify(e));
```

```text
{"forceA":17.5,"forceB":12.5,"momentA":0,"momentB":0}
{"moment":{"value":32.81250000000001,"x":2.7499999999999996},"deflection":{"value":-0.0069139460575786465,"x":2.9169028234799885}}
```

- **Method:** Uses the standard textbook equations for a simply supported beam with an even load on a part of the span.

### `simple_triangular`

- **In plain words:** Answers: what happens in a beam on two supports when the load grows in a straight line from zero at the left support to a peak at the right support? Use it for water that pushes on a sloping beam.

- **Call:** `beams.f64.reactions("simple_triangular", [span, w])`, `beams.f64.at("simple_triangular", [span, w], x, e, i)` and `beams.f64.extremes("simple_triangular", [span, w], e, i)`. Use `beams.f32` for single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `kind` | `string` | none | The name of the beam type: `"simple_triangular"`. | A name from `beams.kinds`. |
| `args` | `ArrayLike<number>` | see rows below | The values `[span, w]`, in this order. | Exactly 2 values. |
| `args` item `span` | `number` | length | Length of the beam between its supports. | Above 0, finite. |
| `args` item `w` | `number` | force per length | The load at the right support: the peak, not the average. Positive means down. | Any finite number. |

- **Result:** `reactions` gives `{ forceA, forceB, momentA, momentB }`: forces are positive up, moments are in force times length. `at` gives `{ shear, moment, slope, deflection }`, with the slope in radians. `extremes` gives `{ moment: { value, x }, deflection: { value, x } }`. All are numbers. The sections `reactions`, `at` and `extremes` give the details.

- **Errors:** It throws `BeamsError` with `code` `invalid_input` when an input is not a finite number, or `span` is 0 or less. The error names the input. Inputs are checked in the order of the argument list. An unknown `kind`, or a wrong number of values in `args`, throws code `bad_call` (status 100).

- **Example:**

```js
import { load } from "@ricemath/beams";

const beams = await load();
const r = beams.f64.reactions("simple_triangular", [6, 10]);
console.log(JSON.stringify(r));
const e = beams.f64.extremes("simple_triangular", [6, 10], 210e6, 8e-5);
console.log(JSON.stringify(e));
```

```text
{"forceA":10,"forceB":20,"momentA":0,"momentB":0}
{"moment":{"value":23.094010767585033,"x":3.464101615137755},"deflection":{"value":-0.005031399264623507,"x":3.1159777341553694}}
```

- **Method:** Uses the standard textbook equations for a simply supported beam with a triangular load.

### `simple_couple`

- **In plain words:** Answers: what happens in a beam on two supports when a pure twist (a couple) acts at one point? Use it for a bracket that twists the beam.

- **Call:** `beams.f64.reactions("simple_couple", [span, a, m])`, `beams.f64.at("simple_couple", [span, a, m], x, e, i)` and `beams.f64.extremes("simple_couple", [span, a, m], e, i)`. Use `beams.f32` for single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `kind` | `string` | none | The name of the beam type: `"simple_couple"`. | A name from `beams.kinds`. |
| `args` | `ArrayLike<number>` | see rows below | The values `[span, a, m]`, in this order. | Exactly 3 values. |
| `args` item `span` | `number` | length | Length of the beam between its supports. | Above 0, finite. |
| `args` item `a` | `number` | length | Where the force or couple acts, measured from the left end (from the wall for a cantilever). | From 0 up to the span or length, finite. |
| `args` item `m` | `number` | force times length | The couple. Positive means clockwise. | Any finite number. |

- **Result:** `reactions` gives `{ forceA, forceB, momentA, momentB }`: forces are positive up, moments are in force times length. `at` gives `{ shear, moment, slope, deflection }`, with the slope in radians. `extremes` gives `{ moment: { value, x }, deflection: { value, x } }`. All are numbers. The sections `reactions`, `at` and `extremes` give the details.

- **Errors:** It throws `BeamsError` with `code` `invalid_input` when an input is not a finite number, `span` is 0 or less, or `a` is outside the beam. The error names the input. Inputs are checked in the order of the argument list. An unknown `kind`, or a wrong number of values in `args`, throws code `bad_call` (status 100).

- **Example:**

```js
import { load } from "@ricemath/beams";

const beams = await load();
const r = beams.f64.reactions("simple_couple", [6, 2, 10]);
console.log(JSON.stringify(r));
const e = beams.f64.extremes("simple_couple", [6, 2, 10], 210e6, 8e-5);
console.log(JSON.stringify(e));
```

```text
{"forceA":-1.6666666666666667,"forceB":1.6666666666666667,"momentA":0,"momentB":0}
{"moment":{"value":6.666666666666666,"x":2},"deflection":{"value":-0.0007482611441127489,"x":3.1715728752538097}}
```

- **Method:** Uses the standard textbook equations for a simply supported beam with one couple.

### `simple_end_moments`

- **In plain words:** Answers: what happens in a beam on two supports when the two ends are pushed by given bending moments and nothing else loads the beam? Use it when a joint at each end holds a known bending moment.

- **Call:** `beams.f64.reactions("simple_end_moments", [span, ma, mb])`, `beams.f64.at("simple_end_moments", [span, ma, mb], x, e, i)` and `beams.f64.extremes("simple_end_moments", [span, ma, mb], e, i)`. Use `beams.f32` for single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `kind` | `string` | none | The name of the beam type: `"simple_end_moments"`. | A name from `beams.kinds`. |
| `args` | `ArrayLike<number>` | see rows below | The values `[span, ma, mb]`, in this order. | Exactly 3 values. |
| `args` item `span` | `number` | length | Length of the beam between its supports. | Above 0, finite. |
| `args` item `ma` | `number` | force times length | Bending moment at the left end. Positive means the beam sags. | Any finite number. |
| `args` item `mb` | `number` | force times length | Bending moment at the right end. Positive means the beam sags. | Any finite number. |

- **Result:** `reactions` gives `{ forceA, forceB, momentA, momentB }`: forces are positive up, moments are in force times length. `at` gives `{ shear, moment, slope, deflection }`, with the slope in radians. `extremes` gives `{ moment: { value, x }, deflection: { value, x } }`. All are numbers. The sections `reactions`, `at` and `extremes` give the details.

- **Errors:** It throws `BeamsError` with `code` `invalid_input` when an input is not a finite number, or `span` is 0 or less. The error names the input. Inputs are checked in the order of the argument list. An unknown `kind`, or a wrong number of values in `args`, throws code `bad_call` (status 100).

- **Example:**

```js
import { load } from "@ricemath/beams";

const beams = await load();
const r = beams.f64.reactions("simple_end_moments", [6, 5, -5]);
console.log(JSON.stringify(r));
const e = beams.f64.extremes("simple_end_moments", [6, 5, -5], 210e6, 8e-5);
console.log(JSON.stringify(e));
```

```text
{"forceA":-1.6666666666666667,"forceB":1.6666666666666667,"momentA":0,"momentB":0}
{"moment":{"value":5,"x":0},"deflection":{"value":-0.00017183043725881736,"x":1.2679491924311226}}
```

- **Method:** Uses the standard textbook equations for a simply supported beam with end moments.

### `cantilever_point`

- **In plain words:** Answers: what happens in a beam that is built into a wall at one end, with one weight on it? Use it for a shelf bracket with one load.

- **Call:** `beams.f64.reactions("cantilever_point", [length, a, p])`, `beams.f64.at("cantilever_point", [length, a, p], x, e, i)` and `beams.f64.extremes("cantilever_point", [length, a, p], e, i)`. Use `beams.f32` for single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `kind` | `string` | none | The name of the beam type: `"cantilever_point"`. | A name from `beams.kinds`. |
| `args` | `ArrayLike<number>` | see rows below | The values `[length, a, p]`, in this order. | Exactly 3 values. |
| `args` item `length` | `number` | length | Length of the beam. | Above 0, finite. |
| `args` item `a` | `number` | length | Where the force acts, measured from the wall. | From 0 up to the span or length, finite. |
| `args` item `p` | `number` | force | The force. Positive means down. | Any finite number. |

- **Result:** `reactions` gives `{ forceA, forceB, momentA, momentB }`: forces are positive up, moments are in force times length. `at` gives `{ shear, moment, slope, deflection }`, with the slope in radians. `extremes` gives `{ moment: { value, x }, deflection: { value, x } }`. All are numbers. The sections `reactions`, `at` and `extremes` give the details.

- **Errors:** It throws `BeamsError` with `code` `invalid_input` when an input is not a finite number, `length` is 0 or less, or `a` is outside the beam. The error names the input. Inputs are checked in the order of the argument list. An unknown `kind`, or a wrong number of values in `args`, throws code `bad_call` (status 100).

- **Example:**

```js
import { load } from "@ricemath/beams";

const beams = await load();
const r = beams.f64.reactions("cantilever_point", [3, 2, 10]);
console.log(JSON.stringify(r));
const e = beams.f64.extremes("cantilever_point", [3, 2, 10], 210e6, 8e-5);
console.log(JSON.stringify(e));
```

```text
{"forceA":10,"forceB":0,"momentA":-20,"momentB":0}
{"moment":{"value":-20,"x":0},"deflection":{"value":-0.0027777777777777775,"x":3}}
```

- **Method:** Uses the standard textbook equations for a cantilever with one point force.

### `cantilever_uniform`

- **In plain words:** Answers: what happens in a beam built into a wall when an even load covers its whole length? Use it for a balcony slab that carries its own weight.

- **Call:** `beams.f64.reactions("cantilever_uniform", [length, w])`, `beams.f64.at("cantilever_uniform", [length, w], x, e, i)` and `beams.f64.extremes("cantilever_uniform", [length, w], e, i)`. Use `beams.f32` for single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `kind` | `string` | none | The name of the beam type: `"cantilever_uniform"`. | A name from `beams.kinds`. |
| `args` | `ArrayLike<number>` | see rows below | The values `[length, w]`, in this order. | Exactly 2 values. |
| `args` item `length` | `number` | length | Length of the beam. | Above 0, finite. |
| `args` item `w` | `number` | force per length | The even load for each unit of length. Positive means down. | Any finite number. |

- **Result:** `reactions` gives `{ forceA, forceB, momentA, momentB }`: forces are positive up, moments are in force times length. `at` gives `{ shear, moment, slope, deflection }`, with the slope in radians. `extremes` gives `{ moment: { value, x }, deflection: { value, x } }`. All are numbers. The sections `reactions`, `at` and `extremes` give the details.

- **Errors:** It throws `BeamsError` with `code` `invalid_input` when an input is not a finite number, or `length` is 0 or less. The error names the input. Inputs are checked in the order of the argument list. An unknown `kind`, or a wrong number of values in `args`, throws code `bad_call` (status 100).

- **Example:**

```js
import { load } from "@ricemath/beams";

const beams = await load();
const r = beams.f64.reactions("cantilever_uniform", [3, 10]);
console.log(JSON.stringify(r));
const e = beams.f64.extremes("cantilever_uniform", [3, 10], 210e6, 8e-5);
console.log(JSON.stringify(e));
```

```text
{"forceA":30,"forceB":0,"momentA":-45,"momentB":0}
{"moment":{"value":-45,"x":0},"deflection":{"value":-0.006026785714285714,"x":3}}
```

- **Method:** Uses the standard textbook equations for a cantilever with an even load.

### `cantilever_end_couple`

- **In plain words:** Answers: what happens in a beam built into a wall when a twist (a couple) acts at the free end? Use it for a lever that you turn at its tip.

- **Call:** `beams.f64.reactions("cantilever_end_couple", [length, m])`, `beams.f64.at("cantilever_end_couple", [length, m], x, e, i)` and `beams.f64.extremes("cantilever_end_couple", [length, m], e, i)`. Use `beams.f32` for single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `kind` | `string` | none | The name of the beam type: `"cantilever_end_couple"`. | A name from `beams.kinds`. |
| `args` | `ArrayLike<number>` | see rows below | The values `[length, m]`, in this order. | Exactly 2 values. |
| `args` item `length` | `number` | length | Length of the beam. | Above 0, finite. |
| `args` item `m` | `number` | force times length | The couple at the free end. Positive means clockwise. | Any finite number. |

- **Result:** `reactions` gives `{ forceA, forceB, momentA, momentB }`: forces are positive up, moments are in force times length. `at` gives `{ shear, moment, slope, deflection }`, with the slope in radians. `extremes` gives `{ moment: { value, x }, deflection: { value, x } }`. All are numbers. The sections `reactions`, `at` and `extremes` give the details.

- **Errors:** It throws `BeamsError` with `code` `invalid_input` when an input is not a finite number, or `length` is 0 or less. The error names the input. Inputs are checked in the order of the argument list. An unknown `kind`, or a wrong number of values in `args`, throws code `bad_call` (status 100).

- **Example:**

```js
import { load } from "@ricemath/beams";

const beams = await load();
const r = beams.f64.reactions("cantilever_end_couple", [3, 10]);
console.log(JSON.stringify(r));
const e = beams.f64.extremes("cantilever_end_couple", [3, 10], 210e6, 8e-5);
console.log(JSON.stringify(e));
```

```text
{"forceA":0,"forceB":0,"momentA":-10,"momentB":0}
{"moment":{"value":-10,"x":0},"deflection":{"value":-0.0026785714285714286,"x":3}}
```

- **Method:** Uses the standard textbook equations for a cantilever with an end couple.

### `cantilever_partial_uniform`

- **In plain words:** Answers: what happens in a beam built into a wall when an even load covers only a part of it? Use it for a shelf with books on the middle part.

- **Call:** `beams.f64.reactions("cantilever_partial_uniform", [length, a1, a2, w])`, `beams.f64.at("cantilever_partial_uniform", [length, a1, a2, w], x, e, i)` and `beams.f64.extremes("cantilever_partial_uniform", [length, a1, a2, w], e, i)`. Use `beams.f32` for single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `kind` | `string` | none | The name of the beam type: `"cantilever_partial_uniform"`. | A name from `beams.kinds`. |
| `args` | `ArrayLike<number>` | see rows below | The values `[length, a1, a2, w]`, in this order. | Exactly 4 values. |
| `args` item `length` | `number` | length | Length of the beam. | Above 0, finite. |
| `args` item `a1` | `number` | length | Where the load starts, measured from the left end (from the wall for a cantilever). | 0 <= a1 < a2, finite. |
| `args` item `a2` | `number` | length | Where the load ends. It is a position, not a width. | a1 < a2 <= span or length, finite. |
| `args` item `w` | `number` | force per length | The even load for each unit of length. Positive means down. | Any finite number. |

- **Result:** `reactions` gives `{ forceA, forceB, momentA, momentB }`: forces are positive up, moments are in force times length. `at` gives `{ shear, moment, slope, deflection }`, with the slope in radians. `extremes` gives `{ moment: { value, x }, deflection: { value, x } }`. All are numbers. The sections `reactions`, `at` and `extremes` give the details.

- **Errors:** It throws `BeamsError` with `code` `invalid_input` when an input is not a finite number, `length` is 0 or less, a position is outside the beam, or `a2` is not greater than `a1`. The error names the input. Inputs are checked in the order of the argument list. An unknown `kind`, or a wrong number of values in `args`, throws code `bad_call` (status 100).

- **Example:**

```js
import { load } from "@ricemath/beams";

const beams = await load();
const r = beams.f64.reactions("cantilever_partial_uniform", [3, 1, 2, 10]);
console.log(JSON.stringify(r));
const e = beams.f64.extremes("cantilever_partial_uniform", [3, 1, 2, 10], 210e6, 8e-5);
console.log(JSON.stringify(e));
```

```text
{"forceA":10,"forceB":0,"momentA":-15,"momentB":0}
{"moment":{"value":-15,"x":0},"deflection":{"value":-0.0017113095238095236,"x":3}}
```

- **Method:** Uses the standard textbook equations for a cantilever with an even load on a part of it.

### `cantilever_triangular`

- **In plain words:** Answers: what happens in a beam built into a wall when the load is largest at the wall and falls in a straight line to zero at the free end? Use it for loose soil that leans on a short wall.

- **Call:** `beams.f64.reactions("cantilever_triangular", [length, w])`, `beams.f64.at("cantilever_triangular", [length, w], x, e, i)` and `beams.f64.extremes("cantilever_triangular", [length, w], e, i)`. Use `beams.f32` for single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `kind` | `string` | none | The name of the beam type: `"cantilever_triangular"`. | A name from `beams.kinds`. |
| `args` | `ArrayLike<number>` | see rows below | The values `[length, w]`, in this order. | Exactly 2 values. |
| `args` item `length` | `number` | length | Length of the beam. | Above 0, finite. |
| `args` item `w` | `number` | force per length | The load at the wall: the peak, not the total. Positive means down. | Any finite number. |

- **Result:** `reactions` gives `{ forceA, forceB, momentA, momentB }`: forces are positive up, moments are in force times length. `at` gives `{ shear, moment, slope, deflection }`, with the slope in radians. `extremes` gives `{ moment: { value, x }, deflection: { value, x } }`. All are numbers. The sections `reactions`, `at` and `extremes` give the details.

- **Errors:** It throws `BeamsError` with `code` `invalid_input` when an input is not a finite number, or `length` is 0 or less. The error names the input. Inputs are checked in the order of the argument list. An unknown `kind`, or a wrong number of values in `args`, throws code `bad_call` (status 100).

- **Example:**

```js
import { load } from "@ricemath/beams";

const beams = await load();
const r = beams.f64.reactions("cantilever_triangular", [3, 10]);
console.log(JSON.stringify(r));
const e = beams.f64.extremes("cantilever_triangular", [3, 10], 210e6, 8e-5);
console.log(JSON.stringify(e));
```

```text
{"forceA":15,"forceB":0,"momentA":-15,"momentB":0}
{"moment":{"value":-15,"x":0},"deflection":{"value":-0.001607142857142857,"x":3}}
```

- **Method:** Uses the standard textbook equations for a cantilever with a triangular load.

### `fixed_point`

- **In plain words:** Answers: what happens in a beam that is held firmly at both ends, with one weight on it? Use it for a beam that is cast into two walls.

- **Call:** `beams.f64.reactions("fixed_point", [span, a, p])`, `beams.f64.at("fixed_point", [span, a, p], x, e, i)` and `beams.f64.extremes("fixed_point", [span, a, p], e, i)`. Use `beams.f32` for single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `kind` | `string` | none | The name of the beam type: `"fixed_point"`. | A name from `beams.kinds`. |
| `args` | `ArrayLike<number>` | see rows below | The values `[span, a, p]`, in this order. | Exactly 3 values. |
| `args` item `span` | `number` | length | Length of the beam between its supports. | Above 0, finite. |
| `args` item `a` | `number` | length | Where the force or couple acts, measured from the left end (from the wall for a cantilever). | From 0 up to the span or length, finite. |
| `args` item `p` | `number` | force | The force. Positive means down. | Any finite number. |

- **Result:** `reactions` gives `{ forceA, forceB, momentA, momentB }`: forces are positive up, moments are in force times length. `at` gives `{ shear, moment, slope, deflection }`, with the slope in radians. `extremes` gives `{ moment: { value, x }, deflection: { value, x } }`. All are numbers. The sections `reactions`, `at` and `extremes` give the details.

- **Errors:** It throws `BeamsError` with `code` `invalid_input` when an input is not a finite number, `span` is 0 or less, or `a` is outside the beam. The error names the input. Inputs are checked in the order of the argument list. An unknown `kind`, or a wrong number of values in `args`, throws code `bad_call` (status 100).

- **Example:**

```js
import { load } from "@ricemath/beams";

const beams = await load();
const r = beams.f64.reactions("fixed_point", [6, 3, 10]);
console.log(JSON.stringify(r));
const e = beams.f64.extremes("fixed_point", [6, 3, 10], 210e6, 8e-5);
console.log(JSON.stringify(e));
```

```text
{"forceA":5,"forceB":5,"momentA":-7.5,"momentB":-7.5}
{"moment":{"value":-7.5,"x":0},"deflection":{"value":-0.000669642857142857,"x":3}}
```

- **Method:** Uses the standard textbook equations for a beam fixed at both ends with one point force.

### `fixed_uniform`

- **In plain words:** Answers: what happens in a beam that is held firmly at both ends when an even load covers it? Use it for a slab that is cast into two walls.

- **Call:** `beams.f64.reactions("fixed_uniform", [span, w])`, `beams.f64.at("fixed_uniform", [span, w], x, e, i)` and `beams.f64.extremes("fixed_uniform", [span, w], e, i)`. Use `beams.f32` for single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `kind` | `string` | none | The name of the beam type: `"fixed_uniform"`. | A name from `beams.kinds`. |
| `args` | `ArrayLike<number>` | see rows below | The values `[span, w]`, in this order. | Exactly 2 values. |
| `args` item `span` | `number` | length | Length of the beam between its supports. | Above 0, finite. |
| `args` item `w` | `number` | force per length | The even load for each unit of length. Positive means down. | Any finite number. |

- **Result:** `reactions` gives `{ forceA, forceB, momentA, momentB }`: forces are positive up, moments are in force times length. `at` gives `{ shear, moment, slope, deflection }`, with the slope in radians. `extremes` gives `{ moment: { value, x }, deflection: { value, x } }`. All are numbers. The sections `reactions`, `at` and `extremes` give the details.

- **Errors:** It throws `BeamsError` with `code` `invalid_input` when an input is not a finite number, or `span` is 0 or less. The error names the input. Inputs are checked in the order of the argument list. An unknown `kind`, or a wrong number of values in `args`, throws code `bad_call` (status 100).

- **Example:**

```js
import { load } from "@ricemath/beams";

const beams = await load();
const r = beams.f64.reactions("fixed_uniform", [6, 10]);
console.log(JSON.stringify(r));
const e = beams.f64.extremes("fixed_uniform", [6, 10], 210e6, 8e-5);
console.log(JSON.stringify(e));
```

```text
{"forceA":30,"forceB":30,"momentA":-30,"momentB":-30}
{"moment":{"value":-30,"x":0},"deflection":{"value":-0.0020089285714285712,"x":3}}
```

- **Method:** Uses the standard textbook equations for a beam fixed at both ends with an even load.

### `propped_point`

- **In plain words:** Answers: what happens in a beam that is built into a wall at the left and rests on a support at the right, with one weight on it? Use it for a beam with a post under its far end.

- **Call:** `beams.f64.reactions("propped_point", [span, a, p])`, `beams.f64.at("propped_point", [span, a, p], x, e, i)` and `beams.f64.extremes("propped_point", [span, a, p], e, i)`. Use `beams.f32` for single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `kind` | `string` | none | The name of the beam type: `"propped_point"`. | A name from `beams.kinds`. |
| `args` | `ArrayLike<number>` | see rows below | The values `[span, a, p]`, in this order. | Exactly 3 values. |
| `args` item `span` | `number` | length | Length of the beam between its supports. | Above 0, finite. |
| `args` item `a` | `number` | length | Where the force or couple acts, measured from the left end (from the wall for a cantilever). | From 0 up to the span or length, finite. |
| `args` item `p` | `number` | force | The force. Positive means down. | Any finite number. |

- **Result:** `reactions` gives `{ forceA, forceB, momentA, momentB }`: forces are positive up, moments are in force times length. `at` gives `{ shear, moment, slope, deflection }`, with the slope in radians. `extremes` gives `{ moment: { value, x }, deflection: { value, x } }`. All are numbers. The sections `reactions`, `at` and `extremes` give the details.

- **Errors:** It throws `BeamsError` with `code` `invalid_input` when an input is not a finite number, `span` is 0 or less, or `a` is outside the beam. The error names the input. Inputs are checked in the order of the argument list. An unknown `kind`, or a wrong number of values in `args`, throws code `bad_call` (status 100).

- **Example:**

```js
import { load } from "@ricemath/beams";

const beams = await load();
const r = beams.f64.reactions("propped_point", [6, 3, 10]);
console.log(JSON.stringify(r));
const e = beams.f64.extremes("propped_point", [6, 3, 10], 210e6, 8e-5);
console.log(JSON.stringify(e));
```

```text
{"forceA":6.875,"forceB":3.125,"momentA":-11.25,"momentB":0}
{"moment":{"value":-11.25,"x":0},"deflection":{"value":-0.0011978935593748873,"x":3.316718427000252}}
```

- **Method:** Uses the standard textbook equations for a propped cantilever with one point force.

### `propped_uniform`

- **In plain words:** Answers: what happens in a beam that is built into a wall at the left and rests on a support at the right when an even load covers it? Use it for a floor beam with a post at one end.

- **Call:** `beams.f64.reactions("propped_uniform", [span, w])`, `beams.f64.at("propped_uniform", [span, w], x, e, i)` and `beams.f64.extremes("propped_uniform", [span, w], e, i)`. Use `beams.f32` for single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `kind` | `string` | none | The name of the beam type: `"propped_uniform"`. | A name from `beams.kinds`. |
| `args` | `ArrayLike<number>` | see rows below | The values `[span, w]`, in this order. | Exactly 2 values. |
| `args` item `span` | `number` | length | Length of the beam between its supports. | Above 0, finite. |
| `args` item `w` | `number` | force per length | The even load for each unit of length. Positive means down. | Any finite number. |

- **Result:** `reactions` gives `{ forceA, forceB, momentA, momentB }`: forces are positive up, moments are in force times length. `at` gives `{ shear, moment, slope, deflection }`, with the slope in radians. `extremes` gives `{ moment: { value, x }, deflection: { value, x } }`. All are numbers. The sections `reactions`, `at` and `extremes` give the details.

- **Errors:** It throws `BeamsError` with `code` `invalid_input` when an input is not a finite number, or `span` is 0 or less. The error names the input. Inputs are checked in the order of the argument list. An unknown `kind`, or a wrong number of values in `args`, throws code `bad_call` (status 100).

- **Example:**

```js
import { load } from "@ricemath/beams";

const beams = await load();
const r = beams.f64.reactions("propped_uniform", [6, 10]);
console.log(JSON.stringify(r));
const e = beams.f64.extremes("propped_uniform", [6, 10], 210e6, 8e-5);
console.log(JSON.stringify(e));
```

```text
{"forceA":37.5,"forceB":22.5,"momentA":-45,"momentB":0}
{"moment":{"value":-45,"x":0},"deflection":{"value":-0.004178150953067877,"x":3.4707890075482393}}
```

- **Method:** Uses the standard textbook equations for a propped cantilever with an even load.

### `overhang_point`

- **In plain words:** Answers: what happens in a beam that rests on two supports and reaches past the right one, with one weight at the tip? Use it for a diving board with a person at the end.

- **Call:** `beams.f64.reactions("overhang_point", [span, overhang, p])`, `beams.f64.at("overhang_point", [span, overhang, p], x, e, i)` and `beams.f64.extremes("overhang_point", [span, overhang, p], e, i)`. Use `beams.f32` for single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `kind` | `string` | none | The name of the beam type: `"overhang_point"`. | A name from `beams.kinds`. |
| `args` | `ArrayLike<number>` | see rows below | The values `[span, overhang, p]`, in this order. | Exactly 3 values. |
| `args` item `span` | `number` | length | Length of the beam between its supports. | Above 0, finite. |
| `args` item `overhang` | `number` | length | How far the beam reaches past the right support. It is not the total length. | Above 0, finite. |
| `args` item `p` | `number` | force | The force. Positive means down. | Any finite number. |

- **Result:** `reactions` gives `{ forceA, forceB, momentA, momentB }`: forces are positive up, moments are in force times length. `at` gives `{ shear, moment, slope, deflection }`, with the slope in radians. `extremes` gives `{ moment: { value, x }, deflection: { value, x } }`. All are numbers. The sections `reactions`, `at` and `extremes` give the details.

- **Errors:** It throws `BeamsError` with `code` `invalid_input` when an input is not a finite number, `span` or `overhang` is 0 or less. The error names the input. Inputs are checked in the order of the argument list. An unknown `kind`, or a wrong number of values in `args`, throws code `bad_call` (status 100).

- **Example:**

```js
import { load } from "@ricemath/beams";

const beams = await load();
const r = beams.f64.reactions("overhang_point", [6, 2, 10]);
console.log(JSON.stringify(r));
const e = beams.f64.extremes("overhang_point", [6, 2, 10], 210e6, 8e-5);
console.log(JSON.stringify(e));
```

```text
{"forceA":-3.333333333333333,"forceB":13.333333333333332,"momentA":0,"momentB":0}
{"moment":{"value":-20,"x":6},"deflection":{"value":-0.006349206349206348,"x":8}}
```

- **Method:** Uses the standard textbook equations for a beam with one overhang and a force at its tip.

### `overhang_uniform`

- **In plain words:** Answers: what happens in a beam that rests on two supports and reaches past the right one, when an even load covers the whole beam? Use it for a roof beam that sticks out over a porch.

- **Call:** `beams.f64.reactions("overhang_uniform", [span, overhang, w])`, `beams.f64.at("overhang_uniform", [span, overhang, w], x, e, i)` and `beams.f64.extremes("overhang_uniform", [span, overhang, w], e, i)`. Use `beams.f32` for single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `kind` | `string` | none | The name of the beam type: `"overhang_uniform"`. | A name from `beams.kinds`. |
| `args` | `ArrayLike<number>` | see rows below | The values `[span, overhang, w]`, in this order. | Exactly 3 values. |
| `args` item `span` | `number` | length | Length of the beam between its supports. | Above 0, finite. |
| `args` item `overhang` | `number` | length | How far the beam reaches past the right support. It is not the total length. | Above 0, finite. |
| `args` item `w` | `number` | force per length | The even load for each unit of length. Positive means down. | Any finite number. |

- **Result:** `reactions` gives `{ forceA, forceB, momentA, momentB }`: forces are positive up, moments are in force times length. `at` gives `{ shear, moment, slope, deflection }`, with the slope in radians. `extremes` gives `{ moment: { value, x }, deflection: { value, x } }`. All are numbers. The sections `reactions`, `at` and `extremes` give the details.

- **Errors:** It throws `BeamsError` with `code` `invalid_input` when an input is not a finite number, `span` or `overhang` is 0 or less. The error names the input. Inputs are checked in the order of the argument list. An unknown `kind`, or a wrong number of values in `args`, throws code `bad_call` (status 100).

- **Example:**

```js
import { load } from "@ricemath/beams";

const beams = await load();
const r = beams.f64.reactions("overhang_uniform", [6, 2, 10]);
console.log(JSON.stringify(r));
const e = beams.f64.extremes("overhang_uniform", [6, 2, 10], 210e6, 8e-5);
console.log(JSON.stringify(e));
```

```text
{"forceA":26.666666666666668,"forceB":53.33333333333333,"momentA":0,"momentB":0}
{"moment":{"value":35.55555555555556,"x":2.6666666666666665},"deflection":{"value":-0.007387244566360218,"x":2.8579670512821496}}
```

- **Method:** Uses the standard textbook equations for a beam with one overhang and an even load. This type has no exact extremes, so use `search_extremes`.

### `reactions`

- **In plain words:** Answers: how hard does each support push or hold the beam? Use it to size a post or a bolt.

- **Call:** `beams.f64.reactions(kind, args)`. Use `beams.f32` for single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `kind` | `string` | none | The name of the beam type. | A name from `beams.kinds`. |
| `args` | `ArrayLike<number>` | see the section of the kind | The values that make the beam, in the order of the kind. | Exactly the number that the kind needs. |

- **Result:** `{ forceA, forceB, momentA, momentB }`, all numbers. `forceA` and `forceB` are in force units, positive up. `momentA` and `momentB` are the holding moments of fixed ends, in force times length. They are 0 for simple supports.

- **Errors:** It throws `BeamsError` with `code` `no_value` when a result is not finite. An unknown `kind`, or a wrong number of values in `args`, throws code `bad_call` (status 100).

- **Example:**

```js
import { load } from "@ricemath/beams";

const beams = await load();
const r = beams.f64.reactions("simple_uniform", [6, 10]);
console.log(JSON.stringify(r));
const s = beams.f32.reactions("simple_uniform", [6, 10]);
console.log(JSON.stringify(s));
```

```text
{"forceA":30,"forceB":30,"momentA":0,"momentB":0}
{"forceA":30,"forceB":30,"momentA":0,"momentB":0}
```

- **Method:** Uses the statics of the beam and the textbook equations of its type.

### `at`

- **In plain words:** Answers: what are shear, bending moment, slope and deflection at one place of the beam? Use it to draw a diagram.

- **Call:** `beams.f64.at(kind, args, x, e, i)`. Use `beams.f32` for single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `kind` | `string` | none | The name of the beam type. | A name from `beams.kinds`. |
| `args` | `ArrayLike<number>` | see the section of the kind | The values that make the beam, in the order of the kind. | Exactly the number that the kind needs. |
| `x` | `number` | length | The place, measured from the left end. | From 0 up to the length, finite. |
| `e` | `number` | force per area | Modulus of elasticity: how stiff the material is. | Above 0, finite. |
| `i` | `number` | length to the fourth power | Second moment of area: how stiff the cross-section shape is. | Above 0, finite. |

- **Result:** `{ shear, moment, slope, deflection }`, all numbers. `shear` is in force units. `moment` is in force times length. `slope` is in radians. `deflection` is in length units. A downward load gives a negative deflection.

- **Errors:** It throws `BeamsError` with `code` `invalid_input` when `x` is outside the beam or not finite; `e` or `i` is not above 0 or not finite; or a result is not finite. An unknown `kind`, or a wrong number of values in `args`, throws code `bad_call` (status 100).

- **Example:**

```js
import { load } from "@ricemath/beams";

const beams = await load();
const r = beams.f64.at("simple_point", [6, 2, 10], 3, 210e6, 8e-5);
console.log(JSON.stringify(r));
const s = beams.f32.at("simple_point", [6, 2, 10], 3, 210e6, 8e-5);
console.log(JSON.stringify(s));
```

```text
{"shear":-3.333333333333333,"moment":10,"slope":0.00016534391534391525,"deflection":-0.0022817460317460314}
{"shear":-3.3333334922790527,"moment":10,"slope":0.000165344012202695,"deflection":-0.0022817463614046574}
```

- **Method:** Evaluates the textbook equations of the beam type at `x`.

### `extremes`

- **In plain words:** Answers: what is the largest bending moment, and the largest bend, of this beam, and where are they? Types that have an exact form give it directly.

- **Call:** `beams.f64.extremes(kind, args, e, i)`. Use `beams.f32` for single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `kind` | `string` | none | The name of the beam type. | A name from `beams.kinds`. |
| `args` | `ArrayLike<number>` | see the section of the kind | The values that make the beam, in the order of the kind. | Exactly the number that the kind needs. |
| `e` | `number` | force per area | Modulus of elasticity: how stiff the material is. | Above 0, finite. |
| `i` | `number` | length to the fourth power | Second moment of area: how stiff the cross-section shape is. | Above 0, finite. |

- **Result:** `{ moment: { value, x }, deflection: { value, x } }`, all numbers. Each `value` is the largest one. `x` is its place, measured from the left end.

- **Errors:** It throws `BeamsError` with `code` `invalid_input` when `e` or `i` is not above 0 or not finite; or a result is not finite. An unknown `kind`, or a wrong number of values in `args`, throws code `bad_call` (status 100).

- **Example:**

```js
import { load } from "@ricemath/beams";

const beams = await load();
const r = beams.f64.extremes("simple_uniform", [6, 10], 210e6, 8e-5);
console.log(JSON.stringify(r));
const s = beams.f32.extremes("simple_uniform", [6, 10], 210e6, 8e-5);
console.log(JSON.stringify(s));
```

```text
{"moment":{"value":45,"x":3},"deflection":{"value":-0.010044642857142856,"x":3}}
{"moment":{"value":45,"x":3},"deflection":{"value":-0.010044642724096775,"x":3}}
```

- **Method:** Uses the exact textbook equations for the peak of that beam type. Types without this method use `search_extremes`.

### `searchExtremes`

- **In plain words:** Answers: where is the bending moment largest, and where does the beam bend most? Use it for a beam type that has no exact answer.

- **Call:** `beams.f64.searchExtremes(kind, args, e, i, couples)`. Use `beams.f32` for single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `kind` | `string` | none | The name of the beam type. | A name from `beams.kinds`. |
| `args` | `ArrayLike<number>` | see the section of the kind | The values that make the beam, in the order of the kind. | Exactly the number that the kind needs. |
| `e` | `number` | force per area | Modulus of elasticity: how stiff the material is. | Above 0, finite. |
| `i` | `number` | length to the fourth power | Second moment of area: how stiff the cross-section shape is. | Above 0, finite. |
| `couples` | `ArrayLike<number>` | length | The places of all couples on the beam. | Each from 0 up to the length. An empty array when there are none. |

- **Result:** The same `{ moment: { value, x }, deflection: { value, x } }` as `extremes`.

- **Errors:** It throws `BeamsError` with `code` `invalid_input` when `e` or `i` is not above 0 or not finite; a couple position is outside the beam; the beam gives an error; or a result is not finite. An unknown `kind`, or a wrong number of values in `args`, throws code `bad_call` (status 100).

- **Example:**

```js
import { load } from "@ricemath/beams";

const beams = await load();
const r = beams.f64.searchExtremes("simple_couple", [6, 2, 10], 210e6, 8e-5, [2]);
console.log(JSON.stringify(r));
```

```text
{"moment":{"value":6.666666666666666,"x":2},"deflection":{"value":-0.0007482611441127489,"x":3.1715728752538097}}
```

- **Method:** Looks at many points of the beam and refines the best ones. It can miss two peaks very close together.

### `loaded_beam`

- **In plain words:** Answers: what happens in a beam that carries many loads at the same time? Use it when one load type is not enough. It adds the effect of each load.

- **Call:** `beams.f64.loadedReactions(length, supports, loads)`, `beams.f64.loadedAt(length, supports, loads, x, e, i)` and `beams.f64.loadedExtremes(length, supports, loads, e, i)`. Use `beams.f32` for single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `length` | `number` | length | Length of the beam. | Above 0, finite. |
| `supports` | `SupportName` | none | How the beam is held. | `"simple-simple"`, `"fixed-free"` (a cantilever), `"fixed-fixed"` or `"fixed-simple"` (a propped cantilever). |
| `loads` | `LoadSpec[]` | see below | The loads. `{ kind: "point", a, p }` is a force. `{ kind: "couple", a, m }` is a twist. `{ kind: "distributed", a1, a2, w1, w2 }` is a load that goes from `w1` at `a1` to `w2` at `a2`. | All numbers finite. Positions from 0 up to the length. `a2` above `a1`. The array may be empty. |
| `x` | `number` | length | The place, measured from the left end. | From 0 up to the length, finite. |
| `e` | `number` | force per area | Modulus of elasticity: how stiff the material is. | Above 0, finite. |
| `i` | `number` | length to the fourth power | Second moment of area: how stiff the cross-section shape is. | Above 0, finite. |

- **Result:** `loadedReactions` gives the same object as `reactions`. `loadedAt` gives the same object as `at`. `loadedExtremes` gives the same object as `extremes`.

- **Errors:** It throws `BeamsError` with `code` `invalid_input` when `length` is not finite or is 0 or less; or a load number is not finite, a position is outside the beam, or a distributed load ends before it starts. An unknown `supports` name or load `kind` throws code `bad_call` (status 100).

- **Example:**

```js
import { load } from "@ricemath/beams";

const beams = await load();
const loads = [
  { kind: "point", a: 2, p: 10 },
  { kind: "distributed", a1: 0, a2: 6, w1: 4, w2: 4 },
];
const r = beams.f64.loadedReactions(6, "simple-simple", loads);
console.log(JSON.stringify(r));
const a = beams.f64.loadedAt(6, "simple-simple", loads, 3, 210e6, 8e-5);
console.log(JSON.stringify(a));
const e = beams.f64.loadedExtremes(6, "fixed-fixed", loads, 210e6, 8e-5);
console.log(JSON.stringify(e));
```

```text
{"forceA":18.666666666666668,"forceB":15.333333333333332,"momentA":0,"momentB":0}
{"shear":-3.333333333333332,"moment":28,"slope":0.0001653439153439154,"deflection":-0.006299603174603174}
{"moment":{"value":-20.888888888888893,"x":0},"deflection":{"value":-0.001308328825601961,"x":2.8252871646391347}}
```

- **Method:** Adds the effect of each load with the superposition rule: the effects of single loads add up.

### `influenceReactionA`

- **In plain words:** Answers: how much of a moving weight does the left support carry? You get a number for each place of the weight. Multiply it by the weight.

- **Call:** `beams.f64.influenceReactionA(span, loadX)`. Use `beams.f32` for single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `span` | `number` | length | Length of the beam between its supports. | Above 0, finite. |
| `loadX` | `number` | length | Where the unit force is, measured from the left support. | From 0 up to the span, finite. |

- **Result:** A `number` for one unit force. 1 means the left support carries all of it.

- **Errors:** It throws `BeamsError` with `code` `invalid_input` when `span` is 0 or less or not finite; `load_x` is outside the span or not finite.

- **Example:**

```js
import { load } from "@ricemath/beams";

const beams = await load();
console.log(beams.f64.influenceReactionA(10, 3));
console.log(beams.f32.influenceReactionA(10, 3));
```

```text
0.7
0.699999988079071
```

- **Method:** Uses the statics of a simple span: the two supports share the force by the distance to the force.

### `influenceReactionB`

- **In plain words:** Answers: how much of a moving weight does the right support carry? You get a number for each place of the weight. Multiply it by the weight.

- **Call:** `beams.f64.influenceReactionB(span, loadX)`. Use `beams.f32` for single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `span` | `number` | length | Length of the beam between its supports. | Above 0, finite. |
| `loadX` | `number` | length | Where the unit force is, measured from the left support. | From 0 up to the span, finite. |

- **Result:** A `number` for one unit force. 1 means the right support carries all of it.

- **Errors:** It throws `BeamsError` with `code` `invalid_input` when `span` is 0 or less or not finite; `load_x` is outside the span or not finite.

- **Example:**

```js
import { load } from "@ricemath/beams";

const beams = await load();
console.log(beams.f64.influenceReactionB(10, 3));
console.log(beams.f32.influenceReactionB(10, 3));
```

```text
0.3
0.30000001192092896
```

- **Method:** Uses the statics of a simple span: the two supports share the force by the distance to the force.

### `influenceShear`

- **In plain words:** Answers: how much shear (the sideways cutting force) does a moving weight cause at one chosen section of the beam? Multiply the result by the weight.

- **Call:** `beams.f64.influenceShear(span, section, loadX)`. Use `beams.f32` for single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `span` | `number` | length | Length of the beam between its supports. | Above 0, finite. |
| `section` | `number` | length | The place that you look at, measured from the left support. | From 0 up to the span, finite. |
| `loadX` | `number` | length | Where the unit force is, measured from the left support. | From 0 up to the span, finite. |

- **Result:** A `number`: the shear at the section for one unit force, in force units for a force of 1.

- **Errors:** It throws `BeamsError` with `code` `invalid_input` when `span` is 0 or less or not finite; `section` or `load_x` is outside the span or not finite.

- **Example:**

```js
import { load } from "@ricemath/beams";

const beams = await load();
console.log(beams.f64.influenceShear(10, 4, 3));
console.log(beams.f32.influenceShear(10, 4, 3));
```

```text
-0.3
-0.30000001192092896
```

- **Method:** Uses the statics of a simple span: the shear is the left support force, less the unit force when it is left of the section.

### `influenceMoment`

- **In plain words:** Answers: how much bending moment does a moving weight cause at one chosen section of the beam? Multiply the result by the weight.

- **Call:** `beams.f64.influenceMoment(span, section, loadX)`. Use `beams.f32` for single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `span` | `number` | length | Length of the beam between its supports. | Above 0, finite. |
| `section` | `number` | length | The place that you look at, measured from the left support. | From 0 up to the span, finite. |
| `loadX` | `number` | length | Where the unit force is, measured from the left support. | From 0 up to the span, finite. |

- **Result:** A `number`: the bending moment at the section for one unit force, in length units for a force of 1.

- **Errors:** It throws `BeamsError` with `code` `invalid_input` when `span` is 0 or less or not finite; `section` or `load_x` is outside the span or not finite.

- **Example:**

```js
import { load } from "@ricemath/beams";

const beams = await load();
console.log(beams.f64.influenceMoment(10, 4, 3));
console.log(beams.f32.influenceMoment(10, 4, 3));
```

```text
1.7999999999999998
1.8000000715255737
```

- **Method:** Uses the statics of a simple span: the moment is the moment of the forces on one side of the section.

### `influenceDeflection`

- **In plain words:** Answers: how far does the beam bend at one chosen section when a moving weight stands at a given place? Multiply the result by the weight.

- **Call:** `beams.f64.influenceDeflection(span, section, loadX, e, i)`. Use `beams.f32` for single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `span` | `number` | length | Length of the beam between its supports. | Above 0, finite. |
| `section` | `number` | length | The place that you look at, measured from the left support. | From 0 up to the span, finite. |
| `loadX` | `number` | length | Where the unit force is, measured from the left support. | From 0 up to the span, finite. |
| `e` | `number` | force per area | Modulus of elasticity: how stiff the material is. | Above 0, finite. |
| `i` | `number` | length to the fourth power | Second moment of area: how stiff the cross-section shape is. | Above 0, finite. |

- **Result:** A `number`: the deflection at the section for one unit force.

- **Errors:** It throws `BeamsError` with `code` `invalid_input` when `span`, `e` or `i` is not above 0 or not finite, or when `section` or `loadX` is outside the span.

- **Example:**

```js
import { load } from "@ricemath/beams";

const beams = await load();
console.log(beams.f64.influenceDeflection(10, 4, 3, 210e6, 8e-5));
console.log(beams.f32.influenceDeflection(10, 4, 3, 210e6, 8e-5));
```

```text
-0.000982142857142857
-0.0009821428684517741
```

- **Method:** Uses the textbook deflection equations of a simple span for one unit force.

### `influenceSlope`

- **In plain words:** Answers: how much is the beam tilted at one chosen section when a moving weight stands at a given place? Multiply the result by the weight.

- **Call:** `beams.f64.influenceSlope(span, section, loadX, e, i)`. Use `beams.f32` for single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `span` | `number` | length | Length of the beam between its supports. | Above 0, finite. |
| `section` | `number` | length | The place that you look at, measured from the left support. | From 0 up to the span, finite. |
| `loadX` | `number` | length | Where the unit force is, measured from the left support. | From 0 up to the span, finite. |
| `e` | `number` | force per area | Modulus of elasticity: how stiff the material is. | Above 0, finite. |
| `i` | `number` | length to the fourth power | Second moment of area: how stiff the cross-section shape is. | Above 0, finite. |

- **Result:** A `number`: the slope at the section for one unit force, in radians.

- **Errors:** It throws `BeamsError` with `code` `invalid_input` when `span`, `e` or `i` is not above 0 or not finite, or when `section` or `loadX` is outside the span.

- **Example:**

```js
import { load } from "@ricemath/beams";

const beams = await load();
console.log(beams.f64.influenceSlope(10, 4, 3, 210e6, 8e-5));
console.log(beams.f32.influenceSlope(10, 4, 3, 210e6, 8e-5));
```

```text
-0.000050595238095238064
-0.00005059525938122533
```

- **Method:** Uses the textbook slope equations of a simple span for one unit force.

### `movingMaxMomentAt`

- **In plain words:** Answers: what is the largest bending moment at one chosen section when a train of wheel loads drives over a beam? Use it to check one place of a bridge.

- **Call:** `beams.f64.movingMaxMomentAt(span, section, axles, spacings)`. Use `beams.f32` for single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `span` | `number` | length | Length of the beam between its supports. | Above 0, finite. |
| `section` | `number` | length | The place that you look at, measured from the left support. | From 0 up to the span, finite. |
| `axles` | `ArrayLike<number>` | force | The forces of the axles, front axle first. | At least one axle. Each is 0 or more, finite. |
| `spacings` | `ArrayLike<number>` | length | The distances between neighbouring axles. They are not positions. | One fewer than the axles. Each is above 0, finite. |

- **Result:** `{ value, section, front }`, all numbers: the largest bending moment `value` (force times length), the `section` and the place of the first axle (`front`, length).

- **Errors:** It throws `BeamsError` with `code` `invalid_input` when an input is not valid or the train is empty; the number of spacings is not one fewer than the axles (code `length_mismatch`); or the result is not finite.

- **Example:**

```js
import { load } from "@ricemath/beams";

const beams = await load();
console.log(JSON.stringify(beams.f64.movingMaxMomentAt(10, 5, [8, 32, 32], [4, 4])));
console.log(JSON.stringify(beams.f32.movingMaxMomentAt(10, 5, [8, 32, 32], [4, 4])));
```

```text
{"value":100,"section":5,"front":9}
{"value":100,"section":5,"front":9}
```

- **Method:** Tries the train at the places where an axle is at the section or at a support, and keeps the largest moment.

### `movingMaxMoment`

- **In plain words:** Answers: what is the largest bending moment anywhere in the beam when a train of wheel loads drives over it, and where is it? The answer is not always at the middle.

- **Call:** `beams.f64.movingMaxMoment(span, axles, spacings)`. Use `beams.f32` for single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `span` | `number` | length | Length of the beam between its supports. | Above 0, finite. |
| `axles` | `ArrayLike<number>` | force | The forces of the axles, front axle first. | At least one axle. Each is 0 or more, finite. |
| `spacings` | `ArrayLike<number>` | length | The distances between neighbouring axles. They are not positions. | One fewer than the axles. Each is above 0, finite. |

- **Result:** `{ value, section, front }`, all numbers: the largest bending moment `value` (force times length), its `section` and the place of the first axle (`front`, length).

- **Errors:** It throws `BeamsError` with `code` `invalid_input` when an input is not valid or the train is empty; the number of spacings is not one fewer than the axles (code `length_mismatch`); or the result is not finite.

- **Example:**

```js
import { load } from "@ricemath/beams";

const beams = await load();
console.log(JSON.stringify(beams.f64.movingMaxMoment(10, [8, 32, 32], [4, 4])));
console.log(JSON.stringify(beams.f32.movingMaxMoment(10, [8, 32, 32], [4, 4])));
```

```text
{"value":103.20000000000002,"section":5.666666666666666,"front":9.666666666666666}
{"value":103.19999694824219,"section":5.6666669845581055,"front":9.666666984558105}
```

- **Method:** Searches the places of the train that can give the largest moment and keeps the largest one.

### `continuousSpanEnds`

- **In plain words:** Answers: what bending moments and shear forces act at the supports of a beam that lies over three or more supports? Use it for a floor beam that rests on several walls.

- **Call:** `beams.f64.continuousSpanEnds(spans)`. Use `beams.f32` for single precision. Prefer `f64`: long spans can overflow `f32`.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `spans` | `SpanLoad[]` | see below | One `{ length, w, p, a }` for each span. `length` is the span length. `w` is an even load. `p` is one point force (0 for none). `a` is where `p` acts, from the left support of that span. | At least 1 and at most 16 spans. `length` above 0. `a` from 0 up to `length`. All finite. The two outer supports are simple. |

- **Result:** An array with one `{ momentLeft, momentRight, shearLeft, shearRight }` for each span: the bending moments and shear forces at its left and right ends.

- **Errors:** It throws `BeamsError` with `code` `invalid_input` when the list is empty; a length is 0 or less; a number is not finite; `a` is outside its span; or a result is not finite. More than 16 spans throws code `invalid_input` with `input` `spans`.

- **Example:**

```js
import { load } from "@ricemath/beams";

const beams = await load();
const spans = [
  { length: 4, w: 3, p: 0, a: 0 },
  { length: 4, w: 3, p: 0, a: 0 },
];
console.log(JSON.stringify(beams.f64.continuousSpanEnds(spans)));
```

```text
[{"momentLeft":0,"momentRight":-6,"shearLeft":4.5,"shearRight":-7.5},{"momentLeft":-6,"momentRight":0,"shearLeft":7.5,"shearRight":-4.5}]
```

- **Method:** Uses the three-moment equation: a set of equations that links the moments at neighbouring supports.

### `continuousAt`

- **In plain words:** Answers: what are shear, moment, slope and deflection at one place of a beam over several supports?

- **Call:** `beams.f64.continuousAt(spans, span, x, e, i)`. Use `beams.f32` for single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `spans` | `SpanLoad[]` | see below | One `{ length, w, p, a }` for each span. `length` is the span length. `w` is an even load. `p` is one point force (0 for none). `a` is where `p` acts, from the left support of that span. | At least 1 and at most 16 spans. `length` above 0. `a` from 0 up to `length`. All finite. The two outer supports are simple. |
| `span` | `number` | none | The number of the span, counted from 0. | A whole number below the number of spans. |
| `x` | `number` | length | The place, measured from the left support of that span. | From 0 up to the length of that span. |
| `e` | `number` | force per area | Modulus of elasticity: how stiff the material is. | Above 0, finite. |
| `i` | `number` | length to the fourth power | Second moment of area: how stiff the cross-section shape is. | Above 0, finite. |

- **Result:** `{ shear, moment, slope, deflection }`, all numbers, as for `at`.

- **Errors:** It throws `BeamsError` with `code` `invalid_input` when the spans are not valid (as for `continuous_span_ends`); `span` is not below the number of spans; `x` is outside the span; or `e` or `i` is not above 0 or not finite. More than 16 spans throws code `invalid_input` with `input` `spans`.

- **Example:**

```js
import { load } from "@ricemath/beams";

const beams = await load();
const spans = [
  { length: 4, w: 3, p: 0, a: 0 },
  { length: 4, w: 3, p: 0, a: 0 },
];
console.log(JSON.stringify(beams.f64.continuousAt(spans, 0, 2, 210e6, 8e-5)));
```

```text
{"shear":-1.5,"moment":3,"slope":0.00005952380952380951,"deflection":-0.0002380952380952381}
```

- **Method:** Solves the three-moment equation for all spans, then adds the effect of the loads on the chosen span.

### `continuousExtremes`

- **In plain words:** Answers: where is the bending moment largest, and where does the beam bend most, in each span of a beam over several supports?

- **Call:** `beams.f64.continuousExtremes(spans, e, i)`. Use `beams.f32` for single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `spans` | `SpanLoad[]` | see below | One `{ length, w, p, a }` for each span. `length` is the span length. `w` is an even load. `p` is one point force (0 for none). `a` is where `p` acts, from the left support of that span. | At least 1 and at most 16 spans. `length` above 0. `a` from 0 up to `length`. All finite. The two outer supports are simple. |
| `e` | `number` | force per area | Modulus of elasticity: how stiff the material is. | Above 0, finite. |
| `i` | `number` | length to the fourth power | Second moment of area: how stiff the cross-section shape is. | Above 0, finite. |

- **Result:** An array with one `{ moment: { value, x }, deflection: { value, x } }` for each span.

- **Errors:** It throws `BeamsError` with `code` `invalid_input` when the spans are not valid (as for `continuousSpanEnds`), or `e` or `i` is not above 0 or not finite.

- **Example:**

```js
import { load } from "@ricemath/beams";

const beams = await load();
const spans = [
  { length: 4, w: 3, p: 0, a: 0 },
  { length: 4, w: 3, p: 0, a: 0 },
];
console.log(JSON.stringify(beams.f64.continuousExtremes(spans, 210e6, 8e-5)));
```

```text
[{"moment":{"value":-6,"x":4},"deflection":{"value":-0.00024759413055217027,"x":1.6861406616345067}},{"moment":{"value":-6,"x":0},"deflection":{"value":-0.0002475941305521704,"x":2.313859338365493}}]
```

- **Method:** Solves the three-moment equation, then looks for the peaks inside each span.

### `call`

- **In plain words:** Answers: what does one named module function give? Use it when you want the raw list of numbers.

- **Call:** `beams.f64.call(name, what, args)`. Use `beams.f32` for single precision.

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `name` | `string` | none | The name of a function of the module, such as `"simple_uniform"`. | A name from `beams.functionNames`. |
| `what` | `What` | none | What to do: `"new"`, `"reactions"`, `"at"`, `"extremes"` or `"value"`. | One of these five words. |
| `args` | `ArrayLike<number>` | see the function | All values of the call, in the order of the module. | Exactly the count that the call needs. |

- **Result:** A `Float64Array`: a copy of the result list of the module.

- **Errors:** It throws `BeamsError` with `code` `bad_call` for an unknown name or `what`, or a wrong number of values. Other codes come from the checks of the function.

- **Example:**

```js
import { load } from "@ricemath/beams";

const beams = await load();
const result = beams.f64.call("simple_uniform", "reactions", [6, 10]);
console.log(Array.from(result));
```

```text
[ 30, 30, 0, 0 ]
```

- **Method:** Writes the values into the module, calls the function and copies the result list.

### `stiffnessSolve`

`beams.stiffness.f64.stiffnessSolve(spans, supports)` (also `.f32`) gives the end forces and movements of each span of a beam over several supports. `spans` is 1 to 16 objects `{ length, e, i, loads }`; `supports` has one more entry, each `"free"`, `"pinned"` or `"fixed"`.

### `stiffnessAt`

`beams.stiffness.f64.stiffnessAt(spans, supports, span, x)` (also `.f32`) gives shear, moment, slope and deflection at `x` in span number `span`, from 0.

### `beamCheck`

- **In plain words:** Answers: what do the supports carry, how large is the shear, where and how large are the moment and the deflection, and how large is the bending stress? One call gives one record, so you do not select and join small functions.

- **Call:** `beams.f64.beamCheck({ length, support, load, e, i, extremeFibre })`. Use `beams.f32` for single precision.

- **Inputs:** One object. `length`: length of the beam, above 0, finite. `support`: `"simple"`, `"cantilever"`, `"fixed"` or `"propped"`. `load`: `{ a, p }` for a point force (`a` from 0 up to `length`) or `{ w }` for a uniform load; positive means down. `e`: modulus of elasticity, above 0. `i`: second moment of area, above 0. `extremeFibre`: distance from the neutral axis to the outer edge, above 0.

- **Result:** A plain object `{ forceA, forceB, momentA, momentB, largestShear, moment: { value, x }, deflection: { value, x }, stress, spanRatio }`. `spanRatio` is `null` when the deflection is 0. A downward load gives a negative deflection.

- **Errors:** It throws `BeamsError` that names the argument when an input is not finite or is outside its limits (the error names the argument: `length`, `a`, `p` or `w`, `e`, `i`, `extreme_fibre`), or a result is not finite.

- **Uncertainty:** Plain numbers only. A caller with measured inputs uses the measured beam types (`new_u`, `reactions_u`, `extremes_u`) where the language has them.

- **Example:**

```js
import { load } from "@ricemath/beams";
const beams = await load();
const r = beams.f64.beamCheck({ length: 6, support: "simple", load: { w: 10000 }, e: 210e9, i: 8.356e-5, extremeFibre: 0.15 });
console.log(r.forceA, r.largestShear, r.moment.value, r.moment.x);
```

```text
30000 30000 45000 3
```

- **Method:** Joins the single functions of this library; no formula is written twice.

## Errors

A failed call throws `BeamsError`. It has `name`, `status`, `code`, `input` (the name of the wrong input), `reason` (the cause in words), `expected` and `found` (counts, for a length mismatch). `status` is a value of `STATUS`. `code` is the status name.

| Status | Code | When it is thrown |
|---|---|---|
| 0 | `ok` | Never thrown. |
| 1 | `invalid_input` | An input is not finite or breaks its limit. Correct the input that `input` names. |
| 2 | `length_mismatch` | Two lists have lengths that do not match, for example the spacings of a train. `expected` and `found` give the counts. |
| 3 | `no_value` | The result is not a finite number. Use smaller values. |
| 4 | `null_pointer` | An internal pointer is null. |
| 5 | `panic` | The module had an internal error. |
| 6 | `unknown_error` | An error that the module does not name. |
| 100 | `bad_call` | An unknown function name, `what`, beam kind, support name or load kind, or a wrong number of values in `args`. The module is not called. |

An internal Rust panic is a `WebAssembly.RuntimeError` (a trap).

## Number types

Plain calls take JavaScript `number` values. The `f64` namespace computes with double
precision; `f32` computes with single precision. The additional endings `F32`, `Ratio`
and `I64` are available on both namespaces for the influence functions, moving-load
functions and `beamCheck`. They always select single precision for `F32` and double
precision for `Ratio` and `I64`, regardless of the namespace.

`F32` rounds every real input with `Math.fround` before calling the single precision
kernel. Its numeric results are single precision values. An input outside that range
is an error. `Ratio` takes a `bigint` or `{ num, den }` with bigint parts for each real
input; these can be mixed, including in lists and the numeric fields of `beamCheck`.
`I64` takes only bigint numeric inputs. Each bigint must fit a signed 64-bit integer.
A zero denominator is an error. An integer that double precision cannot hold exactly
(such as `9007199254740993n`) is an error, including an integer-valued ratio. Other
ratios round once to double precision before the native calculation. These inventory
forms all have rounded results: they return numbers or the existing result records,
not exact fractions. TypeScript declares the inputs and results in `beams.d.ts`.

```js
import { load } from "@ricemath/beams";

const beams = await load();
console.log(beams.f64.influenceReactionA(4, 2));
console.log(beams.f64.influenceReactionAF32(4, 2));
console.log(beams.f64.influenceReactionARatio(4n, { num: 2n, den: 1n }));
console.log(beams.f64.influenceReactionAI64(4n, 2n));
```

```text
0.5
0.5
0.5
0.5
```

The inventory gives no suffix forms for `batch_kernel`, `influence_reaction_a_batch`,
`influence_reaction_b_batch`, `influence_shear_batch`, `influence_moment_batch`,
`continuous_span_ends`, `continuous_at`, `continuous_extremes`, `search_extremes`,
`stiffness_solve` or `stiffness_at`. Batch calls take caller-owned output slices;
continuous and stiffness calls use const generic arrays, and search takes a beam
object. Those Rust forms cannot pass through the existing flat wasm call interface.
Their existing plain and single precision namespace calls remain available where
already provided. Beam-type dispatchers (`call`, `reactions`, `at`, `extremes`,
`loadedReactions`, `loadedAt`, `loadedExtremes`) have no separate function rows in
the inventory; they retain their existing `f64` and `f32` namespace calls.

## Accuracy

Every function gives the same bits as the Rust library. The package test compares each result of every test case with a native Rust run, for f64 and for f32, and checks that the expected errors are thrown. The Rust library was compared with an 80-digit reference calculation and with exact rational statics. The report with the largest error of each function is at [docs/validation-report.json](https://github.com/ricemath/ricemath-beams/blob/main/docs/validation-report.json). The largest error in the report is 1.135 for f64 and 1.123 for f32. The unit is the rounding step of the number type times the size of the result.

Not in this language: influence_reaction_a_batch, influence_reaction_b_batch, influence_shear_batch, influence_moment_batch, BatchError, batch_kernel

The batch functions are in the Rust library only.

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-beams/blob/main/CHANGELOG.md).

- Unreleased: no change to the functions. This page now has a section for each function.
- 0.1.1 (2026-12-10): first release on npm. It runs the beam functions as a WebAssembly module, in Node and in the browser. Every function gives the same bits as the Rust library.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-beams/issues).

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

## Technical notes

These notes are for maintainers.

- The package is `wasm/js/`: `beams.js`, the hand-written types `beams.d.ts`, and `beams.wasm`. The module has no import and no allocator beyond its own.
- The module ABI (exports, `what` codes, the function numbers, the 128-byte error record) is in [docs/wasm.md](https://github.com/ricemath/ricemath-beams/blob/main/docs/wasm.md).
- Build: `cargo build --release --target wasm32-unknown-unknown -p ricemath-beams-wasm`. The output is `target/wasm32-unknown-unknown/release/ricemath_beams_wasm.wasm`. There is no wasm-bindgen, wasm-pack or npm step.
- Test: `node --test wasm/tests/readme.mjs` runs each example of this page and compares its output with the block after it.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-beams/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-beams/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

