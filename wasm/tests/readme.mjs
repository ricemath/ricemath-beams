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
  "## Install",
  "## Quick start",
  "## Functions",
  "## Errors",
  "## Number types",
  "## Accuracy",
  "## Release notes",
  "## Help",
  "## Numbers with uncertainty",
  "## Technical notes",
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

// Every js block that is followed at once by a text block: [code, expected output lines].
function examplePairs(text) {
  const pairs = [];
  const re = /```js\n((?:(?!```)[\s\S])*?)\n```\n\n```text\n([\s\S]*?)\n```/g;
  for (const m of text.matchAll(re)) pairs.push([m[1], m[2].split("\n")]);
  return pairs;
}

// Throws an error that names the line number of the first bad link or bad name.
function checkLines(text) {
  text.split("\n").forEach((line, index) => {
    const where = `README.md line ${index + 1}`;
    assert.ok(!line.includes("ricemath-beams-rust"), `${where} names ricemath-beams-rust: ${line}`);
    for (const m of line.matchAll(/\]\(([^)\s]*)\)/g)) {
      assert.ok(m[1].startsWith("https://") || m[1].startsWith("#"), `${where} has a link that does not start with https:// or #: ${m[1]}`);
    }
    for (const m of line.matchAll(/(?<![\w/])http:\/\/[^\s)>`]*/g)) {
      assert.fail(`${where} has a link that does not start with https://: ${m[0]}`);
    }
  });
}

test("the sections are in the order of the row", () => {
  const found = headings(readmeText).filter((line) => line.startsWith("## "));
  assert.deepEqual(found, SECTIONS);
  assert.equal(headings(readmeText)[0], "# @ricemath/beams, for JavaScript and TypeScript");
});

test("every link starts with https:// and no line names ricemath-beams-rust", () => {
  checkLines(readmeText);
  assert.ok(readmeText.includes("https://github.com/ricemath/ricemath-beams/blob/main/docs/wasm.md"));
});

test("a line that names ricemath-beams-rust or has a bad link fails and names the line", () => {
  assert.throws(() => checkLines("a\nsee ricemath-beams-rust here\n"), /line 2 names ricemath-beams-rust/);
  assert.throws(() => checkLines("a\nb\n[x](docs/wasm.md)\n"), /line 3 has a link/);
  assert.throws(() => checkLines("a\nsee http://example.com\n"), /line 2 has a link/);
});

test("every example block runs on the built package and prints the text block after it", () => {
  const wasm = resolve(process.env.RICEMATH_BEAMS_WASM ?? (existsSync(join(js, "beams.wasm")) ? join(js, "beams.wasm") : join(root, "target/wasm/ricemath_beams_wasm.wasm")));
  assert.ok(existsSync(wasm), `module ${wasm} exists (run wasm/build-npm.sh or set RICEMATH_BEAMS_WASM)`);
  const pairs = examplePairs(readmeText);
  // 17 beam types, 17 other function sections and 2 quick start programs.
  assert.ok(pairs.length >= 36, `the page has at least 36 examples, found ${pairs.length}`);
  const tmp = mkdtempSync(join(tmpdir(), "ricemath-beams-readme-"));
  try {
    const pkg = join(tmp, "node_modules/@ricemath/beams");
    mkdirSync(pkg, { recursive: true });
    for (const f of ["beams.js", "beams.d.ts", "package.json"]) cpSync(join(js, f), join(pkg, f));
    copyFileSync(wasm, join(pkg, "beams.wasm"));
    pairs.forEach(([code, expected], index) => {
      const file = `example${index}.mjs`;
      writeFileSync(join(tmp, file), code + "\n");
      const r = spawnSync(process.execPath, [file], { cwd: tmp, encoding: "utf8" });
      assert.equal(r.status, 0, `example ${index} failed:\n${r.stderr}`);
      assert.deepEqual(r.stdout.trimEnd().split("\n"), expected, `example ${index}:\n${code}`);
    });
  } finally {
    rmSync(tmp, { recursive: true, force: true });
  }
});

test("each function name of the types has a section on the page", () => {
  const types = readFileSync(join(js, "beams.d.ts"), "utf8");
  const body = types.slice(types.indexOf("export interface Functions"), types.indexOf("export interface Beams"));
  const names = [...body.matchAll(/^  (\w+)\(/gm)].map((m) => m[1]);
  assert.ok(names.length >= 19);
  for (const name of names) {
    const form = name.match(/^(influence(?:Reaction[AB]|Shear|Moment|Deflection|Slope)|movingMaxMoment(?:At)?|beamCheck)(F32|Ratio|I64)$/);
    if (form) {
      assert.ok(readmeText.includes("## Number types"), "number forms have a shared section");
      assert.ok(readmeText.includes(`\`${form[2]}\``), `number types explains ${form[2]}`);
    }
    const base = form ? form[1] : name;
    const covered = base.startsWith("loaded") ? "loaded_beam" : base;
    assert.ok(readmeText.includes(`### \`${covered}\``), `no section for ${name}`);
  }
});
