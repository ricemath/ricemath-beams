// The whole-beam check of the wasm module: the worked examples, the errors and the absent value.
// Usage: node wasm/tests/beam_check.mjs <module.wasm>
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { load } from "../js/beams.js";

const m = await load(readFileSync(process.argv[2]));
const near = (got, want, tol = 1e-9) => assert.ok(Math.abs(got / want - 1) < tol, `${got} against ${want}`);

const simple = { length: 6, support: "simple", load: { kind: "uniform", w: 10000 }, e: 210e9, i: 8.356e-5, extremeFibre: 0.15 };
const r = m.f64.beamCheck(simple);
near(r.forceA, 30000); near(r.forceB, 30000); near(r.largestShear, 30000);
near(r.moment.value, 45000); near(r.moment.x, 3);
near(r.deflection.value, -0.00961669971962); near(r.deflection.x, 3);
near(r.stress, 80780277.6448); near(r.spanRatio, 623.914666667);
// The single precision twin gives the same record to single precision.
near(m.f32.beamCheck(simple).stress, 80780277.6448, 1e-5);

const c = m.f64.beamCheck({ length: 2, support: "cantilever", load: { kind: "point", a: 2, p: 5000 }, e: 11e9, i: 0.1 * 0.2 ** 3 / 12, extremeFibre: 0.1 });
near(c.forceA, 5000); near(c.momentA, -10000); near(c.moment.value, -10000);
assert.equal(c.moment.x, 0);
near(c.deflection.value, -0.0181818181818); near(c.deflection.x, 2);
near(c.stress, 15000000); near(c.spanRatio, 110);

// A load of 0 does not bend the beam: the span ratio is absent, or the input is refused.
try {
  const z = m.f64.beamCheck({ length: 2, support: "cantilever", load: { kind: "uniform", w: 0 }, e: 11e9, i: 1e-4, extremeFibre: 0.1 });
  assert.equal(z.spanRatio, null);
} catch (error) {
  assert.equal(error.name, "BeamsError");
}

const fails = (input, name) => assert.throws(() => m.f64.beamCheck(input), { name: "BeamsError", status: 1, input: name });
fails({ ...simple, length: NaN }, "length");
fails({ ...simple, e: Infinity }, "e");
fails({ ...simple, i: -1 }, "i");
fails({ ...simple, extremeFibre: 0 }, "extreme_fibre");
fails({ ...simple, load: { kind: "uniform", w: NaN } }, "w");
fails({ ...simple, load: { kind: "point", a: 1, p: NaN } }, "p");
fails({ ...simple, support: "unknown" }, "case");
console.log("beam_check: ok");
