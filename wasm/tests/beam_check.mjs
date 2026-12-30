// The whole beam check of the wasm wrapper: the worked examples, the same bits as native Rust, refused inputs.
// Usage: node wasm/tests/beam_check.mjs <module.wasm> < <results of the beam_check_results example>
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { load } from "../js/beams.js";

const native = JSON.parse(readFileSync(0, "utf8"));
const m = await load(readFileSync(process.argv[2]));
const hex = (value) => Buffer.from(Float64Array.of(value).buffer).reverse().toString("hex");
const near = (got, want) => assert.ok(Math.abs(got - want) <= 1e-9 * Math.abs(want), `${got} is not ${want}`);

const uniform = { length: 6, support: "simple", load: { w: 10000 }, e: 210e9, i: 8.356e-5, extremeFibre: 0.15 };
const cantilever = { length: 2, support: "cantilever", load: { a: 2, p: 5000 }, e: 11e9, i: (0.1 * 0.2 ** 3) / 12, extremeFibre: 0.1 };

const a = m.f64.beamCheck(uniform);
near(a.forceA, 30000);
near(a.forceB, 30000);
near(a.largestShear, 30000);
near(a.moment.value, 45000);
near(a.moment.x, 3);
near(a.deflection.value, -0.00961669971962);
near(a.deflection.x, 3);
near(a.stress, 80780277.6448);
near(a.spanRatio, 623.914666667);
const b = m.f64.beamCheck(cantilever);
near(b.forceA, 5000);
near(b.momentA, -10000);
near(b.moment.value, -10000);
assert.equal(b.moment.x, 0);
near(b.deflection.value, -0.0181818181818);
near(b.deflection.x, 2);
near(b.stress, 15000000);
near(b.spanRatio, 110);

const flat = (c) => [c.forceA, c.forceB, c.momentA, c.momentB, c.largestShear, c.moment.value, c.moment.x, c.deflection.value, c.deflection.x, c.stress, c.spanRatio];
for (const type of ["f64", "f32"]) {
  const values = [...flat(m[type].beamCheck(uniform)), ...flat(m[type].beamCheck(cantilever))];
  assert.deepEqual(values.map(hex), native[type], type);
}

// No deflection: the span ratio is null.
assert.equal(m.f64.beamCheck({ ...uniform, load: { w: 0 } }).spanRatio, null);

const fails = (call, status, input) => assert.throws(call, { name: "BeamsError", status, input });
for (const bad of [Number.NaN, Number.POSITIVE_INFINITY, -1, 0]) {
  fails(() => m.f64.beamCheck({ ...uniform, length: bad }), 1, "length");
  fails(() => m.f64.beamCheck({ ...uniform, e: bad }), 1, "e");
  fails(() => m.f64.beamCheck({ ...uniform, i: bad }), 1, "i");
  fails(() => m.f64.beamCheck({ ...uniform, extremeFibre: bad }), 1, "extreme_fibre");
}
fails(() => m.f64.beamCheck({ ...uniform, load: { w: Number.NaN } }), 1, "w");
fails(() => m.f64.beamCheck({ ...cantilever, load: { a: 5, p: 1 } }), 1, "a");
fails(() => m.f64.beamCheck({ ...cantilever, load: { a: 1, p: Number.POSITIVE_INFINITY } }), 1, "p");
fails(() => m.f64.beamCheck({ ...uniform, support: "roller" }), 100, "");
console.log("beam_check: wasm agrees with native Rust");
