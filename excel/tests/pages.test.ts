import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { load } from "../../wasm/js/beams.js";
import { setEngine } from "../src/engine.ts";
import { evaluate } from "./lib/formula.ts";

const document = readFileSync(new URL("../../docs/excel.md", import.meta.url), "utf8");
const wasm = process.env.RICEMATH_BEAMS_WASM;
assert.ok(wasm, "RICEMATH_BEAMS_WASM must name the wasm module");
setEngine(await load(readFileSync(wasm)));

// Each function example is a `text` block of the form `=BEAMS.NAME(...)` followed by
// the marker line and a `text` block with the printed result.
const pattern =
  /```text\n(=BEAMS\.[^\n]+)\n```\n<!-- result of the formula above -->\n```text\n([^\n]*)\n```/g;

await test("Given the function sections, When each formula is replayed, Then the shown result matches", (): void => {
  const found = [...document.matchAll(pattern)];
  assert.ok(found.length >= 12, "every function needs an example");
  for (const m of found) {
    assert.equal(evaluate(m[1] ?? ""), m[2], `docs/excel.md formula ${m[1] ?? ""}`);
  }
});

await test("Given the metadata, When the sections are read, Then each function has its own section", (): void => {
  const metadata = JSON.parse(
    readFileSync(new URL("../generated/functions.json", import.meta.url), "utf8"),
  ) as { functions: { id: string }[] };
  for (const fn of metadata.functions) {
    assert.ok(document.includes(`\n### \`BEAMS.${fn.id}\`\n`), `section of ${fn.id}`);
    const body = document.split(`### \`BEAMS.${fn.id}\`\n`)[1]?.split("\n### ")[0] ?? "";
    for (const part of ["In plain words:", "Call:", "Inputs:", "Result:", "Errors:", "Example:", "Method:"]) {
      assert.ok(body.includes(`**${part}**`), `${fn.id} lacks ${part}`);
    }
  }
});
