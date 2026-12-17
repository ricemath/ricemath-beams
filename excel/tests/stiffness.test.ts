import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/beams.js";
import { setEngine, setErrorFactory } from "../src/engine.ts";
import { stiffness_at, stiffness_solve } from "../src/functions.ts";

const wasmPath = process.env.RICEMATH_BEAMS_WASM;
assert.ok(wasmPath, "RICEMATH_BEAMS_WASM must name the wasm module");
const beams = await load(await readFile(wasmPath));
setEngine(beams);
setErrorFactory((code): unknown => ({ code }));

// Two equal spans, pinned at the three nodes, a uniform load of 1 on both: loads are rows of
// span index, kind (2 is distributed), a1, a2, w1, w2.
const spans = [
  [4, 200, 3],
  [4, 200, 3],
];
const supports = [[1, 1, 1]];
const loads = [
  [0, 2, 0, 4, 1, 1],
  [1, 2, 0, 4, 1, 1],
];
const model = [
  {
    length: 4,
    e: 200,
    i: 3,
    loads: [{ kind: "distributed" as const, a1: 0, a2: 4, w1: 1, w2: 1 }],
  },
  {
    length: 4,
    e: 200,
    i: 3,
    loads: [{ kind: "distributed" as const, a1: 0, a2: 4, w1: 1, w2: 1 }],
  },
];
const nodes = ["pinned", "pinned", "pinned"] as const;

await test("stiffness_solve gives the same numbers as the wasm wrapper", (): void => {
  const want = beams.stiffness.f64.stiffnessSolve(model, [...nodes]);
  const got = stiffness_solve(spans, supports, loads);
  assert.equal(got.length, 2);
  want.forEach((w, k) => {
    assert.deepEqual(got[k], [
      w.ends.forceA,
      w.ends.forceB,
      w.ends.momentA,
      w.ends.momentB,
      w.deflectionA,
      w.slopeA,
      w.deflectionB,
      w.slopeB,
    ]);
  });
  // Equal spans and loads: the middle node holds 10/8 of the total load of 8 (table value).
  const middle = (got[0]?.[1] ?? NaN) + (got[1]?.[0] ?? NaN);
  assert.ok(Math.abs(middle - 5) < 1e-9, `middle reaction ${String(middle)}`);
});

await test("stiffness_at gives the same numbers as the wasm wrapper", (): void => {
  const want = beams.stiffness.f64.stiffnessAt(model, [...nodes], 1, 1.5);
  assert.deepEqual(stiffness_at(spans, supports, loads, 1, 1.5), [
    [want.shear, want.moment, want.slope, want.deflection],
  ]);
});

await test("bad input gives #NUM! or a range error", (): void => {
  assert.throws(() => stiffness_at(spans, supports, loads, 5, 1), { code: "#NUM!" });
  assert.throws(() => stiffness_solve(spans, [[1, 1, 3]], loads), RangeError);
  assert.throws(() => stiffness_solve(spans, supports, [[2, 2, 0, 4, 1, 1]]), RangeError);
});
