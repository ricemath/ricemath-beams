# Excel Office.js add-in

## Status

Nothing is published: no AppSource submission and no npm package. The Office.js
chain provides the custom functions, metadata, shared runtime, build, and checked
example. The Excel XLL chain follows; see [Excel XLL](excel-xll.md) for its separate
native add-in. This document describes the Office.js add-in only.

## Functions

Use the namespace `BEAMS`, for example `=BEAMS.INFLUENCE_REACTION_A(6,2)`.
All calculations use double precision (`f64`); there is no Excel `f32` variant.
The crate has no units. Choose consistent force units F and length units L;
`e` is F/L² and `i` is L⁴. All numeric inputs must be finite.

The table lists arguments in formula order. The shared argument rules below are
part of each entry's units and ranges. Rust functions are in the core crate.

| Excel name (id after `BEAMS.`) | Arguments, units and ranges | Rust function | Result |
|---|---|---|---|
| `BEAMS.INFLUENCE_REACTION_A` | `span` (L, > 0), `load_x` (L, [0, span]) | `influence::influence_reaction_a` | Upward reaction per unit force, dimensionless |
| `BEAMS.INFLUENCE_REACTION_B` | `span` (L, > 0), `load_x` (L, [0, span]) | `influence::influence_reaction_b` | Upward reaction per unit force, dimensionless |
| `BEAMS.INFLUENCE_SHEAR` | `span` (L, > 0), `section`, `load_x` (L, [0, span]) | `influence::influence_shear` | Shear per unit force, dimensionless |
| `BEAMS.INFLUENCE_MOMENT` | `span` (L, > 0), `section`, `load_x` (L, [0, span]) | `influence::influence_moment` | Moment per unit force (L) |
| `BEAMS.INFLUENCE_DEFLECTION` | `span` (L, > 0), `section`, `load_x` (L, [0, span]), `e` (F/L², > 0), `i` (L⁴, > 0) | `influence::influence_deflection` | Deflection per unit force (L/F) |
| `BEAMS.INFLUENCE_SLOPE` | `span` (L, > 0), `section`, `load_x` (L, [0, span]), `e` (F/L², > 0), `i` (L⁴, > 0) | `influence::influence_slope` | Slope per unit force (rad/F) |
| `BEAMS.MOVING_MAX_MOMENT_AT` | `span` (L, > 0), `section` (L, [0, span]), `axles` (F, each ≥ 0), `spacings` (L, each > 0) | `moving::moving_max_moment_at` | One row: moment (F·L), section (L), front axle position (L) |
| `BEAMS.MOVING_MAX_MOMENT` | `span` (L, > 0), `axles` (F, each ≥ 0), `spacings` (L, each > 0) | `moving::moving_max_moment` | One row: moment (F·L), section (L), front axle position (L) |
| `BEAMS.SEARCH_EXTREMES` | `beam` (kind and constructor values below), `e` (F/L², > 0), `i` (L⁴, > 0), `couples` (L, each in [0, beam length]) | `search::search_extremes` | One row: moment (F·L), its x (L), deflection (L), its x (L) |
| `BEAMS.CONTINUOUS_SPAN_ENDS` | `spans` (1–16 rows, length/w/p/a below) | `continuous::continuous_span_ends` | One row per span: left/right moment (F·L), left/right shear (F) |
| `BEAMS.CONTINUOUS_AT` | `spans` (1–16 rows), `span` (whole index, 0 to row count − 1), `x` (L, [0, selected length]), `e` (F/L², > 0), `i` (L⁴, > 0) | `continuous::continuous_at` | One row: shear (F), moment (F·L), slope (rad), deflection (L) |
| `BEAMS.CONTINUOUS_EXTREMES` | `spans` (1–16 rows), `e` (F/L², > 0), `i` (L⁴, > 0) | `continuous::continuous_extremes` | One row per span: moment (F·L), local x (L), deflection (L), local x (L) |

Ranges contain numbers only. Axles, spacings and couples are read row by row.
A train has at least one axle and exactly one fewer spacing than axles. In the
Node API an empty list is `[[]]`; `{}` in the printed example denotes this empty
list, not a literal formula to paste into Excel. The current worksheet signature requires a range argument and provides no
special blank-cell convention for an empty list. The numeric example uses two
axles and one spacing.

Each continuous span row is `length, w, p, a`: length (L) > 0, signed uniform
load w (F/L), signed point force p (F), and its position a (L) in [0, length].
Use p = 0 for no point force. `CONTINUOUS_AT` uses a zero-based span index and
measures x from that span's left end.

`SEARCH_EXTREMES` reads a beam row starting with the zero-based index in the
wrapper's `kinds` table, followed by its constructor values:

| Kind | Beam | Constructor values after the kind |
|---|---|---|
| 0 | `SimplePoint` | span, a, p |
| 1 | `SimpleUniform` | span, w |
| 2 | `SimplePartialUniform` | span, a1, a2, w |
| 3 | `SimpleTriangular` | span, w |
| 4 | `SimpleCouple` | span, a, m |
| 5 | `SimpleEndMoments` | span, moment_a, moment_b |
| 6 | `CantileverPoint` | length, a, p |
| 7 | `CantileverUniform` | length, w |
| 8 | `CantileverEndCouple` | length, m |
| 9 | `CantileverPartialUniform` | length, a1, a2, w |
| 10 | `CantileverTriangular` | length, w |
| 11 | `FixedPoint` | span, a, p |
| 12 | `FixedUniform` | span, w |
| 13 | `ProppedPoint` | span, a, p |
| 14 | `ProppedUniform` | span, w |
| 15 | `OverhangPoint` | span, overhang, p |
| 16 | `OverhangUniform` | span, overhang, w |

Lengths span, length and overhang are L and > 0. Positions a, a1 and a2 are L
and inside the total beam length, with a2 > a1. Forces p are F, intensities w
are F/L, and couples m and end moments are F·L; these signed loads can be zero
or negative. The overhang's total length is span + overhang. Supply the positions
of applied couples in `couples`, including end couples, so the search can check
both sides of a moment jump. Search uses a bounded numerical search, not a
closed-form guarantee of every stationary point.

Array results spill into adjacent cells. Keep the spill area clear. In the
example, commas separate columns and semicolons separate rows; array constants
use the English Excel separators. Other locales can use different separators.

Sign conventions are [PLAN.md S1–S7](../PLAN.md): positions run from the left,
positive loads act downward, positive couples act clockwise, and reactions act
upward. Positive moment sags, positive deflection is upward, and slope is
counterclockwise in radians. Shear and moment at a force or couple use the right
side. At the right end, shear excludes the support force. Extremes keep their
sign and choose the smaller position on a tie.

## Errors

| Module status | Excel cell | Meaning |
|---|---|---|
| `INVALID_INPUT` (1) | `#NUM!` | Invalid numeric input: nonpositive length/e/i, out-of-range position, negative axle force, or nonfinite input |
| `NO_VALUE` (3) | `#NUM!` | A result is nonfinite, for example from overflow |
| `LENGTH_MISMATCH` (2) | `#VALUE!` | Spacing count differs from axle count minus one |
| `NULL_POINTER` (4), `PANIC` (5), `UNKNOWN_ERROR` (6), `BAD_CALL` (100) | `#VALUE!` | Other module or wrapper call failures |

The shared runtime wraps module errors in `CustomFunctions.Error`. Hover over an
error cell to read the wrapper's message, including its status, input name and
reason when provided. For example, a zero span produces `#NUM!` with a message
naming `span`. Expected/found counts remain wrapper properties; the current
message does not append them. `#N/A` is supported by the runtime's error factory
but no current module status maps to it. Ordinary JavaScript errors (for example,
a nonnumeric range or an invalid beam-table index) pass through unchanged; the
mapping above applies to `BeamsError` only. A Rust trap also propagates rather
than becoming a module status.

## How it works

The manifest declares namespace `BEAMS`, CustomFunctionsRuntime 1.1 and
SharedRuntime 1.1. The shared runtime page `excel/src/functions.html` loads
Office.js and `register.js`. After Office is ready, registration fetches
`ricemath_beams_wasm.wasm`, calls the wrapper's `load` and `setEngine`, installs
the Office error factory, and associates every id with its TypeScript function.

`excel/tools/addin.mjs functions-json` generates `excel/generated/functions.json`
from the JSDoc in `excel/src/functions.ts`. It includes descriptions, arguments,
and scalar/matrix shapes. The manifest points Excel to this metadata, the
script, and the page. `functions-json --check` detects drift without writing.
Do not edit the generated JSON by hand.

The TypeScript functions reshape ranges and results and dispatch through
`wasm/js/beams.js` to the Rust WebAssembly crate. All beam calculations come from
Rust. One module instance serves the runtime; use a separate instance per worker
when using the wrapper outside Excel. See [WebAssembly](wasm.md) for the ABI.

## Build and sideload

These are **owner steps**, not sideload actions performed by the gate. Use an
Excel host that supports the manifest's custom functions and shared runtime.
The URLs `https://localhost:3000/...` are placeholders for local HTTPS hosting,
not a deployed service. The repository provides no HTTPS server or certificate.

1. Install the Rust target once with `rustup target add wasm32-unknown-unknown`.
   Install the host JavaScript tools shown below and add their `.bin` folder to PATH.
2. Build the module and place it where the add-in builder expects it:

   ```sh
   cargo build --offline --locked -j 2 --release --target wasm32-unknown-unknown -p ricemath-beams-wasm
   mkdir -p target/wasm
   cp target/wasm32-unknown-unknown/release/ricemath_beams_wasm.wasm target/wasm/ricemath_beams_wasm.wasm
   node excel/tools/addin.mjs build target/excel/dist
   ```

3. Serve `target/excel/dist` as the HTTPS root on `localhost:3000`, with a
   certificate trusted by the Excel host. Preserve the output's `excel/` and
   `wasm/` directories. Check that the page, `register.js`, metadata, and
   `excel/src/ricemath_beams_wasm.wasm` are reachable. The build can skip the
   module copy if it is absent; sideloading needs that file.
4. In Excel, use **Insert > Add-ins > Upload My Add-in**, select
   `target/excel/dist/excel/manifest.xml`, and try the numeric formulas below.
   The exact upload entry depends on the host and its add-in policy.
5. The online `office-addin-manifest validate target/excel/dist/excel/manifest.xml`
   is an owner check with separately installed tooling. The gate runs only the
   repository's offline manifest check. Live Excel, HTTPS trust, and online
   validation are not covered by Node tests.

## Lint and tests

Owner tool installation (the gate never runs `npm install`):

```sh
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
export PATH="$HOME/.local/share/ricemath-js-tools/node_modules/.bin:$PATH"
```

`RICEMATH_JS_TOOLS` can override that prefix. The private Excel package has no
runtime npm dependency. TypeScript must support erasable syntax and relative
import-extension rewriting; Node 22 with `--experimental-strip-types` executes
the tests and example directly.

Run `nice -n 10 tools/gate.sh` from the checkout. The Excel steps are:

- `functions-json --check`: generated metadata matches JSDoc.
- `tsc -p excel/tsconfig.json --noEmit`: strict source types; an additional strict
  invocation checks `excel/tests/*.test.ts` with the host's Node types.
- ESLint with `excel/eslint.config.mjs`, strict type checking and zero warnings
  for `excel/src` and `excel/tests`; Prettier checks all of `excel/`.
- `node excel/tools/addin.mjs check-manifest`: offline XML, namespace, version,
  HTTPS URL and resource checks.
- `RICEMATH_BEAMS_WASM=... RICEMATH_BEAMS_RESULTS=... node --experimental-strip-types --test excel/tests/*.test.ts`:
  fixture replay, dispatch, registration, metadata/manifest rejection tests and
  this document's output and source checks; no Excel host is needed.
- `node excel/tools/addin.mjs build target/excel/dist`: compile and copy the
  runtime resources and module built by the earlier WebAssembly step.

The gate reports skipped checks when optional tools or targets are absent. A
complete run ends with `GATE GREEN`. The only lint exception syntax is
`// eslint-disable-next-line <rule> -- <reason>`; name the rule and explain why.
Do not add broad disables. No exception is needed by this example.

## Example

Run from the repository root after building the WebAssembly module:

```sh
node --experimental-strip-types excel/examples/example.ts target/wasm/ricemath_beams_wasm.wasm
```

The example loads the module from its first argument and calls `setEngine`.
Numbers are printed with 12 significant digits. The final two rows intentionally
show error cells; the text after the cell code is the hover message. The empty
`{}` in the final row is a display convention for the invalid empty spacing list.
`docs.test.ts` checks the output line by line and checks the source block exactly.

<!-- expected output of excel/examples/example.ts -->

```text
Formula | Result (spill rows separated by semicolons)
=BEAMS.INFLUENCE_REACTION_A(6,2) | 0.666666666667
=BEAMS.INFLUENCE_DEFLECTION(6,3,2,200,4) | -0.00479166666667
=BEAMS.MOVING_MAX_MOMENT(6,{10,20},{2}) | 35.5555555556, 2.66666666667, 4.66666666667
=BEAMS.SEARCH_EXTREMES({8,4,3},200,4,{4}) | -3.00000000000, 0.00000000000, -0.0300000000000, 4.00000000000
=BEAMS.CONTINUOUS_AT({6,10,0,0},0,3,200,4) | 0.00000000000, 45.0000000000, 0.00000000000, -0.210937500000
=BEAMS.INFLUENCE_REACTION_A(0,0) | #NUM!: invalid_input (status 1): span must be finite and greater than 0
=BEAMS.MOVING_MAX_MOMENT(6,{10,20},{}) | #VALUE!: length_mismatch (status 2): spacings
```

```ts
import { readFileSync } from "node:fs";
import { load } from "../../wasm/js/beams.js";
import { setEngine } from "../src/engine.ts";
import * as beams from "../src/functions.ts";

const modulePath = process.argv[2];
if (!modulePath) throw new Error("Usage: node --experimental-strip-types example.ts module.wasm");
setEngine(await load(readFileSync(modulePath)));

function show(formula: string, calculate: () => number | number[][]): void {
  let result: string;
  try {
    const value = calculate();
    result = (typeof value === "number" ? [[value]] : value)
      .map((row: number[]): string =>
        row.map((cell: number): string => cell.toPrecision(12)).join(", "),
      )
      .join("; ");
  } catch (error: unknown) {
    if (!(error instanceof Error) || !/^#(?:NUM|VALUE)!:/.test(error.message)) throw error;
    result = error.message;
  }
  console.log(`${formula} | ${result}`);
}

console.log("Formula | Result (spill rows separated by semicolons)");
show("=BEAMS.INFLUENCE_REACTION_A(6,2)", (): number => beams.influence_reaction_a(6, 2));
show("=BEAMS.INFLUENCE_DEFLECTION(6,3,2,200,4)", (): number =>
  beams.influence_deflection(6, 3, 2, 200, 4),
);
show("=BEAMS.MOVING_MAX_MOMENT(6,{10,20},{2})", (): number[][] =>
  beams.moving_max_moment(6, [[10, 20]], [[2]]),
);
show("=BEAMS.SEARCH_EXTREMES({8,4,3},200,4,{4})", (): number[][] =>
  beams.search_extremes([[8, 4, 3]], 200, 4, [[4]]),
);
show("=BEAMS.CONTINUOUS_AT({6,10,0,0},0,3,200,4)", (): number[][] =>
  beams.continuous_at([[6, 10, 0, 0]], 0, 3, 200, 4),
);
show("=BEAMS.INFLUENCE_REACTION_A(0,0)", (): number => beams.influence_reaction_a(0, 0));
show("=BEAMS.MOVING_MAX_MOMENT(6,{10,20},{})", (): number[][] =>
  beams.moving_max_moment(6, [[10, 20]], [[]]),
);
```
