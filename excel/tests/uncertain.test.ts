import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { load } from "../../wasm/js/beams.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";

const path = process.env.RICEMATH_BEAMS_WASM;
assert.ok(path);
setEngine(await load(readFileSync(path)));
type UCall = (...args: number[]) => (number | string)[][];
const uncertain = functions as unknown as Record<string, UCall>;

await test("Given reference inputs, When Excel _U runs, Then values keep plain bits and deviations match", () => {
  let count = 0;
  for (const line of readFileSync("tests/data/uncertain_reference.tsv", "utf8").split("\n")) {
    if (!line.startsWith("influence_")) continue;
    const [name = "", vs = "", us = "", corr, , sigma = ""] = line.split("\t");
    if (corr !== "none") continue;
    const values = vs.split(",").map(Number);
    const deviations = us.split(",").map(Number);
    const fn = uncertain[`${name}_u`];
    assert.ok(fn, `${name}_u must exist`);
    const [value, stdDev, note] = fn(...values, ...deviations)[0] ?? [];
    const plain = (functions as unknown as Record<string, (...args: number[]) => number>)[name];
    assert.ok(plain);
    assert.ok(Object.is(value, plain(...values)));
    assert.equal(typeof stdDev, "number");
    assert.ok(Math.abs(Number(stdDev) - Number(sigma)) <= 1e-9 * Number(sigma));
    assert.equal(note, "");
    const exact = fn(...values, ...values.map(() => 0))[0];
    assert.ok(exact);
    assert.ok(Object.is(exact[0], plain(...values)));
    assert.equal(exact[1], 0);
    assert.equal(exact[2], "");
    count++;
  }
  assert.equal(count, 30);
});

await test("Given exact, invalid and seam inputs, When Excel _U runs, Then zeros, named errors and warnings survive", () => {
  const fn = uncertain.influence_reaction_a_u;
  assert.ok(fn);
  assert.deepEqual(fn(4, 2, 0, 0), [[0.5, 0, ""]]);
  assert.deepEqual(fn(4, 2, null as unknown as number, null as unknown as number), [[0.5, 0, ""]]);
  for (const deviation of [-1, Infinity, NaN])
    assert.throws(() => fn(4, 2, 0, deviation), /#VALUE!.*std_dev/);
  assert.throws(() => fn(-1, 2, 0, 0), /#NUM!.*span/);
  assert.match(String(fn(4, 0.1, 0, 0.1)[0]?.[2]), /near_limit.*load_x/);
  const moment = uncertain.influence_moment_u;
  const shear = uncertain.influence_shear_u;
  assert.ok(moment && shear);
  assert.match(String(moment(4, 2, 2, 0, 0, 0.01)[0]?.[2]), /near_limit/);
  assert.throws(() => shear(4, 2, 2, 0, 0, 0.01), /jump/);
});
