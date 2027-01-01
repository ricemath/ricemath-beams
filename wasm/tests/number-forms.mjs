// Number-form coverage and input checks against the inventory and native wasm calls.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { load } from "../js/beams.js";

const beams = await load(readFileSync(process.argv[2] ?? "target/wasm/ricemath_beams_wasm.wasm"));
const rows = readFileSync(new URL("../../docs/number-forms.tsv", import.meta.url), "utf8")
  .trim().split("\n").slice(1).map(line => line.split("\t"));
const camel = name => name.replace(/_([a-z])/g, (_, c) => c.toUpperCase());
const page = readFileSync(new URL("../js/README.md", import.meta.url), "utf8");

for (const [, name, , f32, , ratio, integer, , example] of rows) {
  if (!name.startsWith("influence_") && !name.startsWith("moving_")) {
    test(`Given ${name}, when coverage runs, then its form limitation is documented`, () => {
      assert.ok(page.includes(`\`${name}\``), name);
    });
    continue;
  }
  // The inventory's examples for these functions contain only numbers and numeric slices.
  const args = JSON.parse(`[${example.replaceAll("_f64", "").replaceAll("&", "")}]`);
  const method = camel(name);
  for (const api of [beams.f64, beams.f32]) {
    for (const [suffix, present] of [["F32", f32], ["Ratio", ratio], ["I64", integer]]) {
      if (present === "-") continue;
      test(`Given ${name}${suffix}, when its inventory example runs, then it matches the plain form (${api === beams.f64 ? "f64" : "f32"})`, () => {
        assert.equal(typeof api[method + suffix], "function");
        const convert = x => Array.isArray(x) ? x.map(convert) : suffix === "F32" ? Math.fround(x) : BigInt(x);
        assert.deepEqual(api[method + suffix](...args.map(convert)),
          (suffix === "F32" ? beams.f32 : beams.f64)[method](...args));
      });
    }
  }
}

test("Given rounded ratio inputs, when integers lose bits or exceed i64, then the call fails", () => {
  const call = beams.f64.influenceReactionARatio;
  for (const value of [2n ** 53n + 1n, 2n ** 63n, -(2n ** 63n) - 1n]) {
    assert.throws(() => call(value, 0n));
    assert.throws(() => call({num: value, den: 1n}, 0n));
  }
  assert.throws(() => call({num: 1n, den: 0n}, 0n));
  assert.throws(() => call({num: 1n, den: 2n ** 63n}, 0n));
  assert.throws(() => call(4, 2n));
  assert.equal(call(4n, {num: 2n, den: 1n}), beams.f64.influenceReactionA(4, 2));
});

test("Given an input above f32 range, when the F32 form runs, then it fails", () => {
  assert.throws(() => beams.f64.influenceReactionAF32(Number.MAX_VALUE, 0));
});
