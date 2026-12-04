// Replays the rows of the native example under Node and compares the bits.
// Usage: node wasm/tests/replay.mjs <module.wasm> < fixture_results.tsv
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { BeamsError, load } from "../js/beams.js";

const module_ = await WebAssembly.compile(readFileSync(process.argv[2]));
assert.deepEqual(WebAssembly.Module.imports(module_), [], "the module has imports");
const m = await load(module_);

const bits = new DataView(new ArrayBuffer(8));
const fromHex = (text) =>
  text === "-"
    ? []
    : text.split(",").map((h) => {
        bits.setBigUint64(0, BigInt(`0x${h}`));
        return bits.getFloat64(0);
      });
const toHex = (v) => {
  bits.setFloat64(0, v);
  return bits.getBigUint64(0).toString(16).padStart(16, "0");
};

const differences = [];
const seen = new Set();
const perType = { f64: 0, f32: 0 };
let rows = 0;
let end = null;
for (const line of readFileSync(0, "utf8").split("\n")) {
  if (line === "") continue;
  if (line.startsWith("END ")) {
    end = Number(line.slice(4));
    continue;
  }
  const [r, type, name, what, caseNo, args, status, results, input] = line.split("\t");
  if (r !== "R" || !(type in perType)) {
    differences.push(`bad line: ${line}`);
    continue;
  }
  rows += 1;
  perType[type] += 1;
  seen.add(name);
  const at = `${type} ${name} ${what} case ${caseNo}`;
  let gotStatus = 0;
  let gotResults = [];
  let gotInput = "";
  try {
    gotResults = Array.from(m[type].call(name, what, fromHex(args)));
  } catch (e) {
    if (!(e instanceof BeamsError)) throw e;
    gotStatus = e.status;
    gotInput = e.input;
  }
  if (gotStatus !== Number(status)) {
    differences.push(`${at}: status ${gotStatus}, native ${status}`);
  } else if (gotStatus === 0) {
    const want = results === "-" ? "" : results;
    const got = gotResults.map(toHex).join(",");
    if (got !== want) differences.push(`${at}: results ${got || "-"}, native ${results}`);
  } else if (gotInput !== (input === "-" ? "" : input)) {
    differences.push(`${at}: input name ${JSON.stringify(gotInput)}, native ${input}`);
  }
}
if (end !== rows) differences.push(`${rows} R lines, END line says ${end}`);
if (rows !== 10863) differences.push(`${rows} R lines, expected 10863`);
// The functions from index 27 have fixtures in tests/data, replayed by excel/tests.
for (const name of m.functionNames.slice(0, 27)) {
  if (!seen.has(name)) differences.push(`function ${name} has no R line`);
}
if (differences.length > 0) {
  console.error(`wasm replay FAILED: ${differences.length} differences`);
  for (const d of differences.slice(0, 20)) console.error(d);
  process.exit(1);
}

// Named members.
let checks = 0;
const check = (fn) => {
  fn();
  checks += 1;
};
check(() =>
  assert.deepEqual(m.f64.reactions("simple_uniform", [6, 10]), { forceA: 30, forceB: 30, momentA: 0, momentB: 0 }),
);
check(() => assert.equal(m.f64.influenceReactionA(10, 2.5), 0.75));
check(() => assert.equal(m.f64.movingMaxMomentAt(10, 2.5, [10], []).value, 18.75));
check(() =>
  assert.deepEqual(m.f64.continuousSpanEnds([{ length: 5, w: 2, p: 0, a: 0 }]), [
    { momentLeft: 0, momentRight: 0, shearLeft: 5, shearRight: -5 },
  ]),
);
const resp = (a) => ({ shear: a[0], moment: a[1], slope: a[2], deflection: a[3] });
const ext = (a) => ({ moment: { value: a[0], x: a[1] }, deflection: { value: a[2], x: a[3] } });
const loads = [
  { kind: "point", a: 2, p: 5 },
  { kind: "distributed", a1: 1, a2: 4, w1: 2, w2: 3 },
];
const loadNumbers = [2, 0, 2, 5, 0, 0, 2, 1, 4, 2, 3];
const spans = [
  { length: 5, w: 2, p: 1, a: 2 },
  { length: 4, w: 1, p: 0, a: 0 },
];
const spanNumbers = [2, 5, 2, 1, 2, 4, 1, 0, 0];
for (const type of ["f64", "f32"]) {
  const t = m[type];
  const c = (name, what, args) => Array.from(t.call(name, what, args));
  check(() => assert.deepEqual(t.at("simple_point", [6, 2, 3], 1, 200, 4), resp(c("simple_point", "at", [6, 2, 3, 1, 200, 4]))));
  check(() => assert.deepEqual(t.extremes("simple_uniform", [6, 10], 200, 4), ext(c("simple_uniform", "extremes", [6, 10, 200, 4]))));
  check(() =>
    assert.deepEqual(
      t.loadedAt(8, "fixed-simple", loads, 3, 200, 4),
      resp(c("loaded_beam_supports", "at", [3, 8, ...loadNumbers, 3, 200, 4])),
    ),
  );
  check(() =>
    assert.deepEqual(
      t.loadedExtremes(8, "simple-simple", loads, 200, 4),
      ext(c("loaded_beam_supports", "extremes", [0, 8, ...loadNumbers, 200, 4])),
    ),
  );
  check(() => assert.equal(t.influenceMoment(10, 4, 2.5), c("influence_moment", "value", [10, 4, 2.5])[0]));
  check(() =>
    assert.deepEqual(
      t.movingMaxMoment(10, [8, 32, 32], [14, 14]),
      (([value, section, front]) => ({ value, section, front }))(
        c("moving_max_moment", "value", [10, 3, 2, 8, 32, 32, 14, 14]),
      ),
    ),
  );
  check(() => assert.deepEqual(t.continuousAt(spans, 1, 2, 200, 4), resp(c("continuous_at", "value", [...spanNumbers, 1, 2, 200, 4]))));
}
check(() =>
  assert.throws(
    () => m.f64.movingMaxMoment(10, [8, 32, 32], [14]),
    (e) => e instanceof BeamsError && e.status === 2 && e.input === "spacings",
  ),
);
const cargo = readFileSync(new URL("../../Cargo.toml", import.meta.url), "utf8");
const version = cargo.match(/^version\s*=\s*"([^"]+)"/m)[1];
check(() => assert.equal(m.version, version));

console.log(
  `wasm replay: ${rows} fixture rows with equal bits (f64 ${perType.f64}, f32 ${perType.f32}), ${checks} wrapper checks`,
);
