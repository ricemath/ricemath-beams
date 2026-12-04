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
  const generated = join(root, "generated/functions.json");
  const original = readFileSync(generated, "utf8");
  const file = join(root, "src/functions.ts");
  writeFileSync(file, readFileSync(file, "utf8").replace("Span length,", "Changed span length,"));
  const result = run(root, "functions-json", "--check");
  assert.notEqual(result.status, 0);
  assert.match(String(result.stderr), /INFLUENCE_REACTION_A.*line/i);
  assert.equal(readFileSync(generated, "utf8"), original);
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
    ["0.1.0.0", "0.2.0.0"],
    ["https://localhost:3000", "http://localhost:3000"],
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
  assert.equal(metadata.functions.length, 12);
  assert.deepEqual(ids.sort(), metadata.functions.map((fn): string => fn.id).sort());
});

await test("Given matrix types, When generating, Then metadata preserves their shapes", (): void => {
  const root = sandbox();
  writeFileSync(
    join(root, "src/matrix.ts"),
    `/**
 * Matrix identity.
 * @customfunction MATRIX
 * @param values Matrix values.
 */
export function matrix(values: number[][]): number[][] { return values; }
`,
  );
  assert.equal(run(root, "functions-json").status, 0);
  const output = readFileSync(join(root, "generated/functions.json"), "utf8");
  assert.match(output, /"dimensionality": "matrix"/);
  assert.equal(run(root, "functions-json", "--check").status, 0);
});

await test(
  "Given Office readiness, When loading wasm, Then associate working functions",
  {
    skip: !process.env.RICEMATH_BEAMS_WASM,
  },
  async (): Promise<void> => {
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
        associate(id: string, fn: (...args: (number | number[][])[]) => unknown): void {
          associated.set(id, fn);
        },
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
    try {
      const { registrations } = await import("../src/register.ts");
      await ready;
      assert.deepEqual([...associated.keys()], Object.keys(registrations));
      const reaction = associated.get("INFLUENCE_REACTION_A");
      assert.ok(reaction);
      assert.equal(reaction(2, 0), 1);
      const moving = associated.get("MOVING_MAX_MOMENT");
      assert.ok(moving);
      assert.deepEqual(moving(2, [[1]], []), [[0.5, 1, 1]]);
      assert.throws(
        (): unknown => moving(2, [[1, 1]], []),
        (error: unknown): boolean =>
          error instanceof FunctionError && error.code === "invalidValue",
      );
      assert.throws(
        (): unknown => reaction(0, 0),
        (error: unknown): boolean =>
          error instanceof FunctionError && error.code === "invalidNumber",
      );
    } finally {
      globalThis.fetch = previous;
    }
  },
);

await test("Given twelve functions, When generating, Then aliases and descriptions match", (): void => {
  const root = sandbox();
  const result = run(root, "functions-json");
  assert.equal(result.status, 0, String(result.stderr));
  const metadata = JSON.parse(readFileSync(join(root, "generated/functions.json"), "utf8")) as {
    functions: { id: string; description: string; parameters: { dimensionality: string }[] }[];
  };
  assert.equal(metadata.functions.length, 12);
  const deflection = metadata.functions.find((fn): boolean => fn.id === "INFLUENCE_DEFLECTION");
  assert.equal(
    deflection?.description,
    "Deflection influence of a unit downward force at a section.",
  );
  const moving = metadata.functions.find((fn): boolean => fn.id === "MOVING_MAX_MOMENT");
  assert.deepEqual(
    moving?.parameters.map((param): string => param.dimensionality),
    ["scalar", "matrix", "matrix"],
  );
});

await test("Given build sources, When building, Then manifest resources keep their layout", (): void => {
  const root = sandbox();
  cpSync(new URL("../../wasm/js/", import.meta.url), join(root, "../wasm/js"), { recursive: true });
  const out = join(root, "../dist");
  const result = run(root, "build", out);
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
