// The stiffness method of the wasm wrapper gives the same bits as native Rust.
// Usage: node wasm/tests/stiffness.mjs <module.wasm> < <results of the stiffness_results example>
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { load } from "../js/beams.js";

const native = JSON.parse(readFileSync(0, "utf8"));
const m = await load(readFileSync(process.argv[2]));

// The inputs of wasm/examples/stiffness_results.rs.
const span = (length) => ({ length, e: 2.1, i: 3, loads: [{ kind: "point", a: 1.3, p: 7.1 }] });
const spans = [span(4), span(5.3)];
const nodes = ["fixed", "pinned", "free"];
const hex = (value) => Buffer.from(Float64Array.of(value).buffer).reverse().toString("hex");

for (const type of ["f64", "f32"]) {
  const s = m.stiffness[type];
  const values = s.stiffnessSolve(spans, nodes).flatMap((v) => {
    const { forceA, forceB, momentA, momentB } = v.ends;
    return [forceA, forceB, momentA, momentB, v.deflectionA, v.slopeA, v.deflectionB, v.slopeB];
  });
  const r = s.stiffnessAt(spans, nodes, 1, 2);
  values.push(r.shear, r.moment, r.slope, r.deflection);
  assert.deepEqual(values.map(hex), native[type], type);
}

const fails = (call, status, input) => assert.throws(call, { name: "BeamsError", status, input });
const { stiffnessSolve, stiffnessAt } = m.stiffness.f64;
fails(() => stiffnessSolve([], ["fixed"]), 1, "spans");
fails(() => stiffnessSolve(Array(17).fill(spans[0]), Array(18).fill("pinned")), 1, "spans");
fails(() => stiffnessSolve(spans, ["fixed"]), 2, "supports");
fails(() => stiffnessSolve(spans, ["free", "free", "free"]), 1, "supports");
fails(() => stiffnessSolve(spans, ["roller", "free", "free"]), 100, "");
fails(() => stiffnessAt(spans, nodes, 2, 1), 1, "span");
fails(() => stiffnessAt(spans, nodes, 0, 9), 1, "x");
console.log("stiffness: wasm agrees with native Rust");
