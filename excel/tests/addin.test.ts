import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { cpSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";

function sandbox(): string {
  const root = mkdtempSync(join(tmpdir(), "beams-addin-"));
  cpSync(new URL("../", import.meta.url), join(root, "excel"), { recursive: true });
  return join(root, "excel");
}
function run(root: string, ...args: string[]): ReturnType<typeof spawnSync> {
  return spawnSync(process.execPath, [join(root, "tools/addin.mjs"), ...args], {
    encoding: "utf8",
  });
}

await test("Given generated metadata, When param text changes, Then check names the function", (): void => {
  const root = sandbox();
  assert.equal(run(root, "functions-json").status, 0);
  const file = join(root, "src/functions.ts");
  writeFileSync(file, readFileSync(file, "utf8").replace("Span length,", "Changed span length,"));
  const result = run(root, "functions-json", "--check");
  assert.notEqual(result.status, 0);
  assert.match(String(result.stderr), /INFLUENCE_REACTION_A.*line/i);
});

await test("Given missing descriptions, When generating, Then reject the named function", (): void => {
  for (const text of [
    "Span length, finite and greater than zero, in consistent length units.",
    "Influence of a unit downward force on the upward reaction at support A.",
  ]) {
    const root = sandbox();
    const file = join(root, "src/functions.ts");
    writeFileSync(file, readFileSync(file, "utf8").replace(text, ""));
    const result = run(root, "functions-json");
    assert.notEqual(result.status, 0);
    assert.match(String(result.stderr), /INFLUENCE_REACTION_A/);
  }
});

await test("Given a manifest, When namespace, resource or XML is invalid, Then reject it", (): void => {
  const root = sandbox();
  assert.equal(run(root, "check-manifest").status, 0);
  const file = join(root, "manifest.xml");
  const original = readFileSync(file, "utf8");
  for (const [from, to] of [
    ["BEAMS", "WRONG"],
    ["excel/src/functions.html", "missing.html"],
    ["</OfficeApp>", "</Wrong>"],
  ]) {
    assert.ok(from && to);
    writeFileSync(file, original.replace(from, to));
    assert.notEqual(run(root, "check-manifest").status, 0);
  }
});

await test("Given metadata, When registering, Then the map contains exactly its ids", (): void => {
  const root = sandbox();
  assert.equal(run(root, "functions-json", "--check").status, 0);
  const metadata = JSON.parse(readFileSync(join(root, "generated/functions.json"), "utf8")) as {
    functions: { id: string }[];
  };
  const register = readFileSync(join(root, "src/register.ts"), "utf8");
  const ids = [...register.matchAll(/^  ([A-Z_]+):/gm)].map((match): string => match[1] ?? "");
  assert.deepEqual(ids.sort(), metadata.functions.map((fn): string => fn.id).sort());
});
