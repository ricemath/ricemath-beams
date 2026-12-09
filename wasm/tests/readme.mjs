// The npm page wasm/js/README.md: the Node example runs on the built package, the sections are in order, the links are absolute.
// Usage: RICEMATH_BEAMS_WASM=<module.wasm> node --test wasm/tests/readme.mjs
// Without RICEMATH_BEAMS_WASM: wasm/js/beams.wasm (wasm/build-npm.sh), else target/wasm/ricemath_beams_wasm.wasm (the gate).
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { copyFileSync, cpSync, existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";

const root = fileURLToPath(new URL("../../", import.meta.url));
const js = join(root, "wasm/js");
const readmeText = readFileSync(join(js, "README.md"), "utf8");

const SECTIONS = [
  "# @ricemath/beams",
  "## Install",
  "## Example (Node)",
  "## Example (browser)",
  "## Functions",
  "## Errors",
  "## Numbers and accuracy",
  "## Documentation",
  "## Licence",
];

// The headings outside code blocks, in order.
function headings(text) {
  const out = [];
  let fenced = false;
  for (const line of text.split("\n")) {
    if (line.startsWith("```")) fenced = !fenced;
    else if (!fenced && /^#{1,6} /.test(line)) out.push(line);
  }
  return out;
}

// The first js block that follows the heading "## Example (Node)".
function nodeExample(text) {
  const m = text.match(/^## Example \(Node\)\n+```js\n([\s\S]*?)\n```/m);
  assert.ok(m, "README has a js code block under ## Example (Node)");
  return m[1];
}

// Throws an error that names the line number of the first bad link or bad name.
function checkLines(text) {
  text.split("\n").forEach((line, index) => {
    const where = `README.md line ${index + 1}`;
    assert.ok(!line.includes("ricemath-beams-rust"), `${where} names ricemath-beams-rust: ${line}`);
    for (const m of line.matchAll(/\]\(([^)\s]*)\)/g)) {
      assert.ok(m[1].startsWith("https://"), `${where} has a link that does not start with https://: ${m[1]}`);
    }
    for (const m of line.matchAll(/(?<![\w/])http:\/\/[^\s)>`]*/g)) {
      assert.fail(`${where} has a link that does not start with https://: ${m[0]}`);
    }
  });
}

test("the sections are in the order of the row", () => {
  assert.deepEqual(headings(readmeText), SECTIONS);
});

test("every link starts with https:// and no line names ricemath-beams-rust", () => {
  checkLines(readmeText);
  assert.ok(readmeText.includes("https://github.com/ricemath/ricemath-beams/blob/HEAD/docs/wasm.md"));
});

test("a line that names ricemath-beams-rust or has a bad link fails and names the line", () => {
  assert.throws(() => checkLines("a\nsee ricemath-beams-rust here\n"), /line 2 names ricemath-beams-rust/);
  assert.throws(() => checkLines("a\nb\n[x](docs/wasm.md)\n"), /line 3 has a link/);
  assert.throws(() => checkLines("a\nsee http://example.com\n"), /line 2 has a link/);
});

test("the first Node example runs on the built package and prints the output of its comments", () => {
  const wasm = resolve(process.env.RICEMATH_BEAMS_WASM ?? (existsSync(join(js, "beams.wasm")) ? join(js, "beams.wasm") : join(root, "target/wasm/ricemath_beams_wasm.wasm")));
  assert.ok(existsSync(wasm), `module ${wasm} exists (run wasm/build-npm.sh or set RICEMATH_BEAMS_WASM)`);
  const code = nodeExample(readmeText);
  const expected = [];
  for (const line of code.split("\n")) {
    const m = line.match(/console\.log\(.*\);\s*\/\/ (.*)$/);
    if (m) expected.push(m[1]);
  }
  assert.ok(expected.length >= 2, "the example has expected output in comments");
  const tmp = mkdtempSync(join(tmpdir(), "ricemath-beams-readme-"));
  try {
    const pkg = join(tmp, "node_modules/@ricemath/beams");
    mkdirSync(pkg, { recursive: true });
    for (const f of ["beams.js", "beams.d.ts", "package.json"]) cpSync(join(js, f), join(pkg, f));
    copyFileSync(wasm, join(pkg, "beams.wasm"));
    writeFileSync(join(tmp, "example.mjs"), code + "\n");
    const r = spawnSync(process.execPath, ["example.mjs"], { cwd: tmp, encoding: "utf8" });
    assert.equal(r.status, 0, `example failed:\n${r.stderr}`);
    assert.deepEqual(r.stdout.trimEnd().split("\n"), expected);
  } finally {
    rmSync(tmp, { recursive: true, force: true });
  }
});
