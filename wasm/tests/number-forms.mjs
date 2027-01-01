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

for (const [module, name, , f32, , ratio, integer, , example] of rows) {
  if (!["influence", "moving", "whole_task"].includes(module)) {
    test(`Given ${name}, when coverage runs, then its form limitation is documented`, () => {
      assert.ok(page.includes(`\`${name}\``), name);
    });
    continue;
  }
  // The inventory's examples for these functions contain only numbers and numeric slices.
  const args = module === "whole_task" ? (() => {
    const match = example.match(/^(.*?), BeamCase::SimpleUniform \{ w: (.*?) \}, (.*)$/);
    assert.ok(match, "the inventory beam-check example is understood");
    const [e, i, extremeFibre] = match[3].split(",").map(Number);
    return [{length: Number(match[1].replace("_f64", "")), support: "simple",
      load: {w: Number(match[2])}, e, i, extremeFibre}];
  })() : JSON.parse(`[${example.replaceAll("_f64", "").replaceAll("&", "")}]`);
  const method = camel(name);
  for (const api of [beams.f64, beams.f32]) {
    for (const [suffix, present] of [["F32", f32], ["Ratio", ratio], ["I64", integer]]) {
      if (present === "-") continue;
      test(`Given ${name}${suffix}, when its inventory example runs, then it matches the plain form (${api === beams.f64 ? "f64" : "f32"})`, () => {
        assert.equal(typeof api[method + suffix], "function");
        const convert = x => {
          if (typeof x === "string") return x;
          if (Array.isArray(x)) return x.map(convert);
          if (typeof x === "object") return Object.fromEntries(Object.entries(x).map(([k,v]) => [k,convert(v)]));
          if (suffix === "F32") return Math.fround(x);
          if (Number.isInteger(x)) return BigInt(x);
          // Preserve the decimal inventory example as an exact fraction, not a binary approximation.
          const [whole, fractional = ""] = String(x).split(".");
          if (suffix === "I64") return BigInt(Math.round(x));
          return {num: BigInt(whole + fractional), den: 10n ** BigInt(fractional.length)};
        };
        const converted = args.map(convert);
        const toPlain = x => {
          if (typeof x === "bigint") return Number(x);
          if (Array.isArray(x)) return x.map(toPlain);
          if (x && typeof x === "object") return "num" in x ? Number(x.num) / Number(x.den)
            : Object.fromEntries(Object.entries(x).map(([k,v]) => [k,toPlain(v)]));
          return x;
        };
        // I64 requires integral fields; fractions in this record are tested through Ratio.
        if (module === "whole_task" && suffix === "I64") {
          converted[0].i = 1n;
          converted[0].extremeFibre = 1n;
        }
        assert.deepEqual(api[method + suffix](...converted),
          (suffix === "F32" ? beams.f32 : beams.f64)[method](...converted.map(toPlain)));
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
