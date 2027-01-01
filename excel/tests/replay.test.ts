import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load, STATUS } from "../../wasm/js/beams.js";
import { engine, setEngine, setErrorFactory } from "../src/engine.ts";
import * as f from "../src/functions.ts";
import { numberToBits, readFixture, readResults } from "./lib/fixtures.ts";

const resultsPath = process.env.RICEMATH_BEAMS_RESULTS;
assert.ok(resultsPath, "RICEMATH_BEAMS_RESULTS must name the results file");
const wasmPath = process.env.RICEMATH_BEAMS_WASM;
assert.ok(wasmPath, "RICEMATH_BEAMS_WASM must name the wasm module");
setEngine(await load(await readFile(wasmPath)));
setErrorFactory((code): unknown => ({ code }));

type Range = number[][];
type Adapter = (a: number[]) => number[];
const column = (a: number[]): Range => a.map((v): number[] => [v]);
const spanRows = (a: number[]): [Range, number[]] => {
  const n = a[0] ?? 0;
  const rows: Range = [];
  for (let k = 0; k < n; k += 1) rows.push(a.slice(1 + 4 * k, 5 + 4 * k));
  return [rows, a.slice(1 + 4 * n)];
};
const train = (a: number[], from: number): [Range, Range] => {
  const [n = 0] = a.slice(from, from + 2);
  return [column(a.slice(from + 2, from + 2 + n)), column(a.slice(from + 2 + n))].map((r) =>
    r.length === 0 ? [[]] : r,
  ) as [Range, Range];
};
const flat = (r: Range): number[] => r.flat();

// The custom function that replays each function of the results file, by its name.
const bound: Record<string, Adapter> = {
  influence_reaction_a: (a) => [f.influence_reaction_a(a[0] ?? 0, a[1] ?? 0)],
  influence_reaction_b: (a) => [f.influence_reaction_b(a[0] ?? 0, a[1] ?? 0)],
  influence_shear: (a) => [f.influence_shear(a[0] ?? 0, a[1] ?? 0, a[2] ?? 0)],
  influence_moment: (a) => [f.influence_moment(a[0] ?? 0, a[1] ?? 0, a[2] ?? 0)],
  influence_deflection: (a) => [
    f.influence_deflection(a[0] ?? 0, a[1] ?? 0, a[2] ?? 0, a[3] ?? 0, a[4] ?? 0),
  ],
  influence_slope: (a) => [
    f.influence_slope(a[0] ?? 0, a[1] ?? 0, a[2] ?? 0, a[3] ?? 0, a[4] ?? 0),
  ],
  moving_max_moment_at: (a) => flat(f.moving_max_moment_at(a[0] ?? 0, a[1] ?? 0, ...train(a, 2))),
  moving_max_moment: (a) => flat(f.moving_max_moment(a[0] ?? 0, ...train(a, 1))),
  continuous_span_ends: (a) => flat(f.continuous_span_ends(spanRows(a)[0])),
  continuous_at: (a) => {
    const [rows, rest] = spanRows(a);
    return flat(f.continuous_at(rows, rest[0] ?? 0, rest[1] ?? 0, rest[2] ?? 0, rest[3] ?? 0));
  },
  continuous_extremes: (a) => {
    const [rows, rest] = spanRows(a);
    return flat(f.continuous_extremes(rows, rest[0] ?? 0, rest[1] ?? 0));
  },
};

// Members of the wrapper's f64 side without an Excel custom function: the generic
// dispatchers and the whole-beam check, which has a separate replay.
// Every other member needs a custom function.
const unboundMembers = new Set(["call", "reactions", "at", "extremes", "beamCheck"]);
const customOf: Record<string, string> = {
  loadedReactions: "loaded_reactions",
  loadedAt: "loaded_at",
  loadedExtremes: "loaded_extremes",
  influenceReactionA: "influence_reaction_a",
  influenceReactionB: "influence_reaction_b",
  influenceShear: "influence_shear",
  influenceMoment: "influence_moment",
  influenceDeflection: "influence_deflection",
  influenceSlope: "influence_slope",
  movingMaxMomentAt: "moving_max_moment_at",
  movingMaxMoment: "moving_max_moment",
  searchExtremes: "search_extremes",
  continuousSpanEnds: "continuous_span_ends",
  continuousAt: "continuous_at",
  continuousExtremes: "continuous_extremes",
};

await test("every bound member of the f64 wrapper has a custom function", (): void => {
  const exports = f as Record<string, unknown>;
  for (const member of Object.keys(engine().f64)) {
    if (unboundMembers.has(member)) continue;
    // Excel cells cannot carry bigint inputs; precision uses the existing namespace.
    if (
      /^(influence(Reaction[AB]|Shear|Moment|Deflection|Slope)|movingMaxMoment(At)?|beamCheck)(F32|Ratio|I64)$/.test(
        member,
      )
    )
      continue;
    const name = customOf[member];
    assert.ok(name, `wrapper member ${member} has no custom function`);
    assert.equal(
      typeof exports[name],
      "function",
      `wrapper member ${member} has no custom function`,
    );
  }
});

const mapped = (status: number): string =>
  status === STATUS.INVALID_INPUT || status === STATUS.NO_VALUE ? "#NUM!" : "#VALUE!";

await test("every R line of a bound function gives the same bits or the mapped error", (): void => {
  const { rows, end } = readResults(resultsPath);
  assert.equal(rows.length, end, "R lines and END line");
  let replayed = 0;
  const unbound = new Map<string, number>();
  for (const row of rows) {
    const adapter = row.type === "f64" ? bound[row.fn] : undefined;
    if (adapter === undefined || row.what !== "value") {
      unbound.set(row.fn, (unbound.get(row.fn) ?? 0) + 1);
      continue;
    }
    const at = `${row.fn} case ${row.caseNo}`;
    let got: number[] = [];
    let code = "";
    try {
      got = adapter(row.args);
    } catch (error) {
      code = (error as { code?: string }).code ?? String(error);
    }
    if (row.status === 0) {
      assert.equal(code, "", at);
      assert.equal(
        got.map(numberToBits).join(","),
        (row.values ?? []).map(numberToBits).join(","),
        at,
      );
    } else {
      assert.equal(code, mapped(row.status), at);
    }
    replayed += 1;
  }
  console.log(
    `replayed ${String(replayed)} R lines; not bound yet: ${JSON.stringify([...unbound])}`,
  );
  assert.ok(replayed > 0);
});

const eps = 2 ** -52;
await test("fixture rows of the new functions agree within k eps scale", (): void => {
  let checked = 0;
  for (const name of ["influence_deflection.tsv", "continuous_extremes.tsv"]) {
    for (const row of readFixture(new URL(`../../tests/data/${name}`, import.meta.url).pathname)) {
      const adapter = bound[row.fn];
      assert.ok(adapter, `no custom function for ${row.fn}`);
      const [left = "", right = ""] = row.args.split(";");
      const args = [...left.split(","), ...right.split(",")].filter((t) => t !== "-").map(Number);
      if (row.expected.startsWith("err:")) {
        assert.throws((): number[] => adapter(args), `${row.fn} case ${row.caseNo}`);
      } else {
        const want = row.expected.split(",").map(Number);
        const scale = row.scale.split(",").map(Number);
        const got = adapter(args);
        assert.equal(got.length, want.length, `${row.fn} case ${row.caseNo}`);
        want.forEach((w, k) => {
          const bound_ = row.k * eps * (scale[k] ?? 0);
          assert.ok(
            Math.abs((got[k] ?? NaN) - w) <= bound_,
            `${row.fn} case ${row.caseNo} value ${String(k)}`,
          );
        });
      }
      checked += 1;
    }
  }
  assert.ok(checked > 100, `${String(checked)} rows`);
  console.log(`checked ${String(checked)} fixture rows of tests/data`);
});

// Given the C header, when each loaded_ function is looked up, then the add-in has a custom function.
// Exceptions: none.
await test("every loaded_ function of the C header is a custom function", async (): Promise<void> => {
  const header = await readFile(
    new URL("../../capi/include/ricemath_beams.h", import.meta.url).pathname,
    "utf8",
  );
  const names = [...header.matchAll(/int32_t rm_beams_(loaded_[a-z]+)\(/g)].map((m) => m[1] ?? "");
  assert.ok(names.length >= 3);
  const exports = f as Record<string, unknown>;
  for (const name of names) assert.equal(typeof exports[name], "function", `missing ${name}`);
});

// Given a loaded beam, when the custom function runs, then it equals the wrapper; a bad length is an error.
await test("loaded functions equal the wrapper and refuse a bad length", (): void => {
  const loads = [[0, 2, 10, 0, 0]];
  const wrapper = engine().f64.loadedReactions(6, "simple-simple", [
    { kind: "point", a: 2, p: 10 },
  ]);
  const row = f.loaded_reactions(6, 0, loads)[0] ?? [];
  assert.deepEqual(row, [wrapper.forceA, wrapper.forceB, wrapper.momentA, wrapper.momentB]);
  assert.equal(f.loaded_at(6, 0, loads, 3, 1, 1)[0]?.length, 4);
  assert.equal(f.loaded_extremes(6, 0, loads, 1, 1)[0]?.length, 4);
  assert.throws(() => f.loaded_reactions(-1, 0, loads), { code: "#NUM!" });
});

await test("Given plain API reference rows, beam_check preserves reactions, extremes and stress", async () => {
  const text = await readFile(new URL("../../tests/data/plain_api.txt", import.meta.url), "utf8");
  let rows = 0;
  for (const line of text.split("\n")) {
    const match = /^bits beam_check::(reactions|extremes|stress) f64 case=(\d+) (.*)$/.exec(line);
    if (!match) continue;
    const k = Number(match[2]);
    const row = f.beam_check(10 + k, 1, 0, 2.5 + k, 2100 + k, 3.25 + k, 3 + k)[0] ?? [];
    const got =
      match[1] === "reactions"
        ? row.slice(0, 4)
        : match[1] === "extremes"
          ? row.slice(5, 9)
          : [row[4], row[9]];
    assert.equal(got.map((v) => numberToBits(Number(v))).join(" "), match[3]);
    rows++;
  }
  assert.equal(rows, 9);
  const zero = f.beam_check(10, 1, 0, 0, 2100, 3.25, 3)[0] ?? [];
  assert.deepEqual(zero.slice(10), ["", 0]);
  for (const code of [-1, 8, 0.5, NaN, Infinity])
    assert.throws(() => f.beam_check(10, code, 0, 1, 1, 1, 1));
  assert.throws(() => f.beam_check(0, 1, 0, 1, 1, 1, 1));
});
