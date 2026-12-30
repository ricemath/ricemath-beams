import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { fileURLToPath } from "node:url";

const document = readFileSync(new URL("../../docs/excel.md", import.meta.url), "utf8");
const marker = "<!-- expected output of excel/examples/example.ts -->";
// One limit for every child process in this file; busy machines need about two minutes.
const CHILD_TIMEOUT_MS = 120_000;

function stoppedMessage(result: { status: number | null; signal: string | null }): string {
  if (result.status === null && result.signal !== null) {
    return `child process was stopped by the ${String(CHILD_TIMEOUT_MS)} ms time limit (signal ${result.signal})`;
  }
  return "";
}

function block(text: string, language: string): { text: string; line: number } {
  const start = text.indexOf(marker);
  assert.notEqual(start, -1, "example output marker must exist");
  const fence = "```" + language + "\n";
  const open = text.indexOf(fence, start);
  assert.notEqual(open, -1, `${language} block must follow the marker`);
  const content = open + fence.length;
  const close = text.indexOf("\n```", content);
  assert.notEqual(close, -1, `${language} block must close`);
  return {
    text: text.slice(content, close) + "\n",
    line: text.slice(0, content).split("\n").length,
  };
}

function compareOutput(text: string, actual: string): void {
  const expected = block(text, "text");
  const lines = expected.text.split("\n");
  const results = actual.split("\n");
  for (let index = 0; index < Math.max(lines.length, results.length); index++) {
    assert.equal(
      results[index],
      lines[index],
      `docs/excel.md line ${String(expected.line + index)}`,
    );
  }
}

await test("Given the document, When the example runs, Then every output line matches", (): void => {
  const wasm = process.env.RICEMATH_BEAMS_WASM;
  assert.ok(wasm, "RICEMATH_BEAMS_WASM must name the wasm module");
  const result = spawnSync(
    process.execPath,
    [
      "--experimental-strip-types",
      fileURLToPath(new URL("../examples/example.ts", import.meta.url)),
      wasm,
    ],
    { encoding: "utf8", timeout: CHILD_TIMEOUT_MS },
  );
  assert.equal(result.status, 0, stoppedMessage(result) || result.stderr);
  compareOutput(document, result.stdout);
});

await test("Given one changed output line, When compared, Then the document line is named", (): void => {
  const expected = block(document, "text");
  const changed = document.replace(expected.text.split("\n")[0] ?? "", "changed output");
  assert.throws(
    (): void => {
      compareOutput(changed, expected.text);
    },
    new RegExp(`docs/excel.md line ${String(expected.line)}`),
  );
  assert.throws((): void => {
    compareOutput(document, "");
  }, /docs\/excel.md line/);
  assert.throws((): void => {
    compareOutput(document, expected.text + "extra\n");
  }, /docs\/excel.md line/);
});

await test("Given the example source, When documented, Then its TypeScript block is exact", (): void => {
  const source = readFileSync(new URL("../examples/example.ts", import.meta.url), "utf8");
  assert.equal(block(document, "ts").text, source);
});

await test("Given metadata, When reading the document, Then every Excel id is named", (): void => {
  const metadata = JSON.parse(
    readFileSync(new URL("../generated/functions.json", import.meta.url), "utf8"),
  ) as { functions: { id: string }[] };
  for (const fn of metadata.functions) assert.ok(document.includes(`BEAMS.${fn.id}`), fn.id);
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
    assert.ok(document.includes(`## ${section}\n`), section);
  }
  assert.match(document, /Do these steps by hand on your computer/);
  assert.doesNotMatch(document, /owner steps/i);
  assert.doesNotMatch(document, /\bTODO\b/);
});
