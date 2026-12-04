import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { cpSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";

type Metadata = { functions: { id: string; parameters: { dimensionality: string }[] }[] };
function sandbox() {
  const root = join(mkdtempSync(join(tmpdir(), "beams-addin-")), "excel");
  cpSync(new URL("../", import.meta.url), root, { recursive: true });
  const read = (path: string): string => readFileSync(join(root, path), "utf8");
  const write = (path: string, text: string): void => writeFileSync(join(root, path), text);
  const run = (...args: string[]): ReturnType<typeof spawnSync> =>
    spawnSync(process.execPath, [join(root, "tools/addin.mjs"), ...args], { encoding: "utf8" });
  return { root, read, write, run };
}

await test("Given metadata, When param text changes, Then check names the function without writing", () => {
  const { read, write, run } = sandbox();
  assert.equal(run("functions-json").status, 0);
  const original = read("generated/functions.json");
  write(
    "src/functions.ts",
    read("src/functions.ts").replace("Span length,", "Changed span length,"),
  );
  const result = run("functions-json", "--check");
  assert.notEqual(result.status, 0);
  assert.match(String(result.stderr), /INFLUENCE_REACTION_A.*line/i);
  assert.equal(read("generated/functions.json"), original);
});

await test("Given missing descriptions, When generating, Then reject the named function", () => {
  for (const text of [
    "Span length, finite and greater than zero, in consistent length units.",
    "Influence of a unit downward force on the upward reaction at support A.",
  ]) {
    const { read, write, run } = sandbox();
    write("src/functions.ts", read("src/functions.ts").replace(text, ""));
    const result = run("functions-json");
    assert.notEqual(result.status, 0);
    assert.match(String(result.stderr), /INFLUENCE_REACTION_A/);
  }
});

await test("Given a manifest, When namespace, resource or XML is invalid, Then reject it", () => {
  const { read, write, run } = sandbox();
  assert.equal(run("check-manifest").status, 0);
  const original = read("manifest.xml");
  for (const [from, to] of [
    ["BEAMS", "WRONG"],
    ["excel/src/functions.html", "missing.html"],
    ["</OfficeApp>", "</Wrong>"],
    ["0.1.0.0", "0.2.0.0"],
    ["https://localhost:3000", "http://localhost:3000"],
  ] as const) {
    write("manifest.xml", original.replace(from, to));
    assert.notEqual(run("check-manifest").status, 0);
  }
});

await test("Given metadata, When registering, Then all twelve ids and matrix shapes match", () => {
  const { read, run } = sandbox();
  assert.equal(run("functions-json", "--check").status, 0);
  const metadata = JSON.parse(read("generated/functions.json")) as Metadata;
  const ids = [...read("src/register.ts").matchAll(/^  ([A-Z_]+):/gm)].map((m) => m[1]);
  assert.equal(metadata.functions.length, 12);
  assert.deepEqual(ids.sort(), metadata.functions.map((fn) => fn.id).sort());
  const moving = metadata.functions.find((fn) => fn.id === "MOVING_MAX_MOMENT");
  assert.deepEqual(
    moving?.parameters.map((p) => p.dimensionality),
    ["scalar", "matrix", "matrix"],
  );
});

await test("Given matrix types, When generating, Then metadata preserves their shapes", () => {
  const { read, write, run } = sandbox();
  write(
    "src/matrix.ts",
    `/** Matrix identity.
 * @customfunction MATRIX
 * @param values Matrix values.
 */
export function matrix(values: number[][]): number[][] { return values; }
`,
  );
  assert.equal(run("functions-json").status, 0);
  assert.match(read("generated/functions.json"), /"dimensionality": "matrix"/);
  assert.equal(run("functions-json", "--check").status, 0);
});

await test(
  "Given Office readiness, When loading wasm, Then associate working functions",
  { skip: !process.env.RICEMATH_BEAMS_WASM },
  async () => {
    const wasm = readFileSync(process.env.RICEMATH_BEAMS_WASM ?? "");
    let ready = Promise.resolve();
    const associated = new Map<string, (...args: (number | number[][])[]) => unknown>();
    class FunctionError extends Error {
      readonly code: string;
      constructor(code: string, message: string) {
        super(message);
        this.code = code;
      }
    }
    Object.assign(globalThis, {
      Office: {
        onReady(callback: () => Promise<void>): void {
          ready = callback();
        },
      },
      CustomFunctions: {
        associate: associated.set.bind(associated),
        Error: FunctionError,
        ErrorCode: {
          invalidNumber: "invalidNumber",
          notAvailable: "notAvailable",
          invalidValue: "invalidValue",
        },
      },
    });
    const previous = globalThis.fetch;
    globalThis.fetch = (): Promise<Response> => Promise.resolve(new Response(wasm));
    const invoke = (id: string, ...args: (number | number[][])[]): unknown => {
      const fn = associated.get(id);
      assert.ok(fn);
      return fn(...args);
    };
    try {
      const { registrations } = await import("../src/register.ts");
      await ready;
      assert.deepEqual([...associated.keys()], Object.keys(registrations));
      assert.equal(invoke("INFLUENCE_REACTION_A", 2, 0), 1);
      assert.deepEqual(invoke("MOVING_MAX_MOMENT", 2, [[1]], []), [[0.5, 1, 1]]);
      for (const [id, args, code] of [
        ["MOVING_MAX_MOMENT", [2, [[1, 1]], []], "invalidValue"],
        ["INFLUENCE_REACTION_A", [0, 0], "invalidNumber"],
      ] as [string, (number | number[][])[], string][])
        assert.throws(
          () => invoke(id, ...args),
          (e: unknown) => e instanceof FunctionError && e.code === code,
        );
    } finally {
      globalThis.fetch = previous;
    }
  },
);

await test("Given build sources, When building, Then manifest resources keep their layout", () => {
  const { root, run } = sandbox();
  cpSync(new URL("../../wasm/js/", import.meta.url), join(root, "../wasm/js"), { recursive: true });
  const out = join(root, "../dist");
  const result = run("build", out);
  assert.equal(result.status, 0, String(result.stderr));
  assert.match(String(result.stdout), /SKIPPED: ricemath_beams_wasm.wasm is not built/);
  for (const path of [
    "excel/src/functions.js",
    "excel/src/engine.js",
    "excel/src/register.js",
    "wasm/js/beams.js",
    "wasm/js/package.json",
    "excel/package.json",
    "excel/src/functions.html",
    "excel/generated/functions.json",
    "excel/manifest.xml",
  ])
    assert.ok(readFileSync(join(out, path)).length, path);
});
