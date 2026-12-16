// The stiffness method of the wasm wrapper gives the same bits as native Rust.
// Usage: node wasm/tests/stiffness.mjs <module.wasm> < stiffness_results.json
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { load, BeamsError } from "../js/beams.js";

const native = JSON.parse(readFileSync(0, "utf8"));
const m = await load(readFileSync(process.argv[2]));

// The inputs of wasm/examples/stiffness_results.rs.
const spans = [
  {
    length: 4,
    e: 2.1,
    i: 3,
    loads: [
      { kind: "point", a: 1.3, p: 7.1 },
      { kind: "distributed", a1: 0.5, a2: 3, w1: 2, w2: 4 },
    ],
  },
  { length: 5.3, e: 1, i: 7, loads: [{ kind: "couple", a: 2.1, m: 3 }] },
  { length: 2, e: 1, i: 1, loads: [] },
];
const nodes = ["fixed", "pinned", "pinned", "free"];

const hex = (value) => {
  const view = new DataView(new ArrayBuffer(8));
  view.setFloat64(0, value);
  return view.getBigUint64(0).toString(16).padStart(16, "0");
};

for (const type of ["f64", "f32"]) {
  const s = m.stiffness[type];
  const solve = s
    .stiffnessSolve(spans, nodes)
    .flatMap((v) => [
      v.ends.forceA,
      v.ends.forceB,
      v.ends.momentA,
      v.ends.momentB,
      v.deflectionA,
      v.slopeA,
      v.deflectionB,
      v.slopeB,
    ]);
  assert.deepEqual(solve.map(hex), native[type].solve, `${type} solve`);
  assert.equal(native[type].at.length, 3);
  for (const { span, x, values } of native[type].at) {
    const r = s.stiffnessAt(spans, nodes, span, x);
    assert.deepEqual([r.shear, r.moment, r.slope, r.deflection].map(hex), values, `${type} at ${span} ${x}`);
  }
}

const fails = (call, status, input) =>
  assert.throws(call, (error) => error instanceof BeamsError && error.status === status && error.input === input);
const { stiffnessSolve, stiffnessAt } = m.stiffness.f64;
fails(() => stiffnessSolve([], ["fixed"]), 1, "spans");
fails(() => stiffnessSolve(Array(17).fill(spans[2]), Array(18).fill("pinned")), 1, "spans");
fails(() => stiffnessSolve(spans, ["fixed"]), 2, "supports");
fails(() => stiffnessSolve(spans, ["free", "free", "free", "free"]), 1, "supports");
fails(() => stiffnessSolve(spans, ["roller", "free", "free", "free"]), 100, "");
fails(() => stiffnessAt(spans, nodes, 3, 1), 1, "span");
fails(() => stiffnessAt(spans, nodes, 0, 9), 1, "x");
console.log("stiffness: wasm agrees with native Rust");
