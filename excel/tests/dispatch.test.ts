import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { BeamsError, load, STATUS } from "../../wasm/js/beams.js";
import { call, engine, setEngine, setErrorFactory } from "../src/engine.ts";
import type { ExcelErrorCode } from "../src/engine.ts";
import {
  kind_name,
  influence_reaction_a,
  influence_reaction_b,
  influence_shear,
  influence_moment,
} from "../src/functions.ts";

await test("engine throws before setEngine", (): void => {
  assert.throws((): unknown => engine(), /engine.*not set/i);
});

const wasmPath = process.env.RICEMATH_BEAMS_WASM;
assert.ok(wasmPath, "RICEMATH_BEAMS_WASM must name the wasm module");
const beams = await load(await readFile(wasmPath));
setEngine(beams);

await test("influence functions equal f64 wrapper bits at endpoints and shear jump", (): void => {
  assert.equal(engine(), beams);
  for (const span of [1, 7.3, 1e100]) {
    for (const section of [0, span / 3, span]) {
      for (const load_x of [0, section, span / 2, span]) {
        assert.ok(
          Object.is(influence_reaction_a(span, load_x), beams.f64.influenceReactionA(span, load_x)),
        );
        assert.ok(
          Object.is(influence_reaction_b(span, load_x), beams.f64.influenceReactionB(span, load_x)),
        );
        assert.ok(
          Object.is(
            influence_shear(span, section, load_x),
            beams.f64.influenceShear(span, section, load_x),
          ),
        );
        assert.ok(
          Object.is(
            influence_moment(span, section, load_x),
            beams.f64.influenceMoment(span, section, load_x),
          ),
        );
      }
    }
  }
});

await test("invalid inputs map to NUM and preserve input names", (): void => {
  assert.throws((): number => influence_reaction_a(0, 0), /#NUM!.*span/);
  assert.throws((): number => influence_reaction_b(1, NaN), /#NUM!.*load_x/);
  assert.throws((): number => influence_shear(1, -1, 0), /#NUM!.*section/);
  assert.throws((): number => influence_moment(1, 0, Infinity), /#NUM!.*load_x/);
});

await test("error factory maps BeamsError kinds and preserves other exceptions", (): void => {
  const translated = { code: "#VALUE!" as ExcelErrorCode, message: "" };
  const factory = (code: ExcelErrorCode, message: string): typeof translated => {
    translated.code = code;
    translated.message = message;
    return translated;
  };
  setErrorFactory(factory);
  for (const status of [
    STATUS.INVALID_INPUT,
    STATUS.NO_VALUE,
    STATUS.LENGTH_MISMATCH,
    STATUS.NULL_POINTER,
    STATUS.PANIC,
    STATUS.UNKNOWN_ERROR,
    STATUS.BAD_CALL,
  ]) {
    const failure = new BeamsError({
      status,
      code: "test",
      input: "load_x",
      reason: "test reason",
    });
    const expected =
      status === STATUS.INVALID_INPUT || status === STATUS.NO_VALUE ? "#NUM!" : "#VALUE!";
    assert.throws(
      (): never =>
        call((): never => {
          throw failure;
        }),
      (error: unknown): boolean =>
        error === translated &&
        translated.code === expected &&
        translated.message.includes("load_x"),
    );
  }
  const failure = new TypeError("unrelated exception");
  assert.throws(
    (): never =>
      call((): never => {
        throw failure;
      }),
    (error: unknown): boolean => error === failure,
  );
  assert.equal(
    call((): number => 42),
    42,
  );
});

await test("Given beam kinds, kind_name returns every wrapper name and rejects invalid indices", () => {
  for (const [index, name] of beams.kinds.entries()) assert.equal(kind_name(index), name);
  for (const bad of [-1, 17, 0.5, NaN, Infinity]) assert.throws(() => kind_name(bad));
});
