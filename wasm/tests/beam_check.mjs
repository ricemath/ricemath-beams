// beamCheck: the worked examples, the bits of the raw call, and an invalid input that names its argument.
// Usage: RICEMATH_BEAMS_WASM=<module.wasm> node --test wasm/tests/beam_check.mjs
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { BeamsError, load } from "../js/beams.js";

const wasm = process.env.RICEMATH_BEAMS_WASM ?? new URL("../../target/wasm/ricemath_beams_wasm.wasm", import.meta.url).pathname;
const beams = await load(readFileSync(wasm));
const near = (got, want) => assert.ok(Math.abs(got / want - 1) < 1e-9, `${got} vs ${want}`);

test("simple span with a uniform load", () => {
  const c = beams.f64.beamCheck({ length: 6, case: "simple-uniform", load: 10000, e: 210e9, i: 8.356e-5, extremeFibre: 0.15 });
  near(c.reactions.forceA, 30000);
  near(c.reactions.forceB, 30000);
  near(c.largestShear, 30000);
  near(c.moment, 45000);
  near(c.momentX, 3);
  near(c.deflection, -0.00961669971962);
  near(c.stress, 80780277.6448);
  near(c.spanRatio, 623.914666667);
  const raw = beams.f64.call("beam_check", "value", [6, 1, 0, 10000, 210e9, 8.356e-5, 0.15]);
  assert.equal(Object.is(raw[9], c.stress) && Object.is(raw[7], c.deflection) && Object.is(raw[10], c.spanRatio), true);
});

test("cantilever with a point load at its end", () => {
  const c = beams.f64.beamCheck({ length: 2, case: "cantilever-point", a: 2, load: 5000, e: 11e9, i: (0.1 * 0.2 ** 3) / 12, extremeFibre: 0.1 });
  near(c.reactions.forceA, 5000);
  near(c.reactions.momentA, -10000);
  near(c.moment, -10000);
  near(c.deflection, -0.0181818181818);
  near(c.deflectionX, 2);
  near(c.stress, 15000000);
  near(c.spanRatio, 110);
});

test("absent span ratio is null", () => {
  assert.equal(beams.f64.beamCheck({ length: 6, case: "simple-uniform", load: 0, e: 210e9, i: 8.356e-5, extremeFibre: 0.15 }).spanRatio, null);
});

test("invalid input names its argument", () => {
  const base = { length: 6, case: "simple-uniform", load: 1, e: 210e9, i: 8.356e-5, extremeFibre: 0.15 };
  for (const [field, value, name] of [["length", NaN, "length"], ["load", Infinity, "load"], ["e", 0, "e"], ["i", -1, "i"], ["extremeFibre", 0, "extreme_fibre"]]) {
    assert.throws(() => beams.f64.beamCheck({ ...base, [field]: value }), (e) => e instanceof BeamsError && e.code === "invalid_input" && e.input === name);
  }
  assert.throws(() => beams.f64.beamCheck({ ...base, case: "nope" }), BeamsError);
});
