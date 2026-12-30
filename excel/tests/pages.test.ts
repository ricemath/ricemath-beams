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
    assert.ok(document.includes(`\n### \`${fn.id}\`\n`), `section of ${fn.id}`);
    const body = document.split(`### \`${fn.id}\`\n`)[1]?.split(/\n#{2,3} /)[0] ?? "";
    assert.equal([...body.matchAll(pattern)].length, 1, `${fn.id} needs one replayed example`);
    assert.ok(body.includes(`=BEAMS.${fn.id}(`), `${fn.id} example must call that function`);
    for (const part of [
      "In plain words:",
      "Call:",
      "Inputs:",
      "Result:",
      "Errors:",
      "Example:",
      "Method:",
    ]) {
      assert.ok(body.includes(`**${part}**`), `${fn.id} lacks ${part}`);
    }
  }
});

await test("Given the language pages, When read from top to bottom, Then setup comes first and the shared footer is last", (): void => {
  const source = readFileSync(new URL("../../docs/pages/functions.md", import.meta.url), "utf8");
  const languages = source
    .split("\n")
    .find((line: string): boolean => line.startsWith("**Languages:**"));
  assert.ok(languages);
  assert.ok(
    languages.includes(
      "[Kotlin](https://github.com/ricemath/ricemath-beams/blob/main/kotlin/README.md)",
    ),
  );
  assert.ok(
    languages.includes("[PHP](https://github.com/ricemath/ricemath-beams/blob/main/php/README.md)"),
  );
  assert.ok(
    languages.includes(
      "[Swift](https://github.com/ricemath/ricemath-beams/blob/main/swift/README.md)",
    ),
  );
  assert.ok(!languages.includes("Swift (under construction)"));
  assert.ok(
    languages.includes(
      "[Visual Basic](https://github.com/ricemath/ricemath-beams/blob/main/vb/README.md)",
    ),
  );
  assert.ok(!languages.includes("Visual Basic (under construction)"));
  const footer = source.slice(source.lastIndexOf("\n---\n")).trim();
  for (const file of ["matlab.md", "excel.md"]) {
    const page = readFileSync(new URL(`../../docs/${file}`, import.meta.url), "utf8");
    assert.equal(page.split("\n")[2], languages, file);
    let previous = 0;
    for (const section of [
      "Install",
      "Quick start",
      "Functions",
      "Errors",
      "Number types",
      "Accuracy",
      "Release notes",
      "Help",
      "Technical notes",
    ]) {
      const position = page.indexOf(`\n## ${section}\n`);
      assert.ok(position > previous, `${file}: order of ${section}`);
      previous = position;
    }
    assert.ok(page.trimEnd().endsWith(footer), `${file}: exact footer at end`);
    for (const match of page.matchAll(/\[[^\]]*\]\(([^)]+)\)/g)) {
      assert.match(match[1] ?? "", /^(https:\/\/|#)/, `${file}: absolute link`);
    }
  }
});
