// Checks wasm/js/beams.d.ts and wasm/js/package.json against wasm/js/beams.js and the module.
// Usage: node wasm/tests/check-types.mjs <module.wasm>
import { readFileSync } from "node:fs";

const jsDir = new URL("../js/", import.meta.url);
const failures = [];
const fail = (message) => failures.push(message);
const same = (a, b) => JSON.stringify([...new Set(a)].sort()) === JSON.stringify([...new Set(b)].sort());

const jsUrl = new URL("beams.js", jsDir);
const source = readFileSync(jsUrl, "utf8");
const declarations = readFileSync(new URL("beams.d.ts", jsDir), "utf8");

// (a) value exports of beams.js
for (const line of source.split("\n")) {
  if (/^export\s*\{/.test(line) || /^export\s+default/.test(line)) fail(`beams.js: not allowed: ${line}`);
}
const exportsFound = [
  ...source.matchAll(/^export\s+(?:async\s+)?(?:function|const|let|class)\s+([A-Za-z_$][\w$]*)/gm),
].map((m) => m[1]);
const imported = await import(jsUrl.href);
if (!same(exportsFound, Object.keys(imported))) {
  fail(`beams.js: exports ${exportsFound} differ from the module namespace ${Object.keys(imported)}`);
}

// (b) declarations
const declared = [
  ...declarations.matchAll(
    /^export\s+(?:declare\s+)?(function|const|let|class|interface|type)\s+([A-Za-z_$][\w$]*)/gm,
  ),
].map((m) => ({ kind: m[1], name: m[2] }));
const valueDeclared = declared.filter((d) => ["function", "const", "let", "class"].includes(d.kind));
for (const name of exportsFound) {
  if (!valueDeclared.some((d) => d.name === name)) fail(`beams.d.ts: no declaration of the export ${name}`);
}
for (const d of valueDeclared) {
  if (!exportsFound.includes(d.name)) fail(`beams.d.ts: ${d.kind} ${d.name} is not an export of beams.js`);
}

// (c) interface members
const members = (name) => {
  const match = declarations.match(new RegExp(`^export interface ${name} \\{\\n([\\s\\S]*?)^\\}`, "m"));
  if (!match) {
    fail(`beams.d.ts: no interface ${name}`);
    return [];
  }
  return match[1]
    .split("\n")
    .map((line) => line.match(/^\s+([A-Za-z_$][\w$]*)\s*[(:]/))
    .filter(Boolean)
    .map((m) => m[1]);
};
const modulePath = process.argv[2];
if (!modulePath) {
  console.error("usage: node check-types.mjs <module.wasm>");
  process.exit(1);
}
const m = await imported.load(readFileSync(modulePath));
const functions = members("Functions");
if (!same(functions, Object.keys(m.f64))) fail(`Functions ${functions} differ from f64 ${Object.keys(m.f64)}`);
if (!same(functions, Object.keys(m.f32))) fail(`Functions ${functions} differ from f32 ${Object.keys(m.f32)}`);
const beams = members("Beams");
if (!same(beams, Object.keys(m))) fail(`Beams ${beams} differ from the module members ${Object.keys(m)}`);

// (d) package.json
const pkg = JSON.parse(readFileSync(new URL("package.json", jsDir), "utf8"));
// The package is published to npm by .github/workflows/npm.yml, so it is not private.
if ("private" in pkg) fail("package.json: has private");
if (!Array.isArray(pkg.files) || !pkg.files.includes("beams.wasm")) fail("package.json: files does not list beams.wasm");
if (pkg.name !== "@ricemath/beams") fail(`package.json: name is ${pkg.name}`);
if (pkg.type !== "module") fail(`package.json: type is ${pkg.type}`);
if ("dependencies" in pkg) fail("package.json: has dependencies");

if (failures.length > 0) {
  for (const f of failures) console.error(`types check FAILED: ${f}`);
  process.exit(1);
}
console.log(
  `types check: ${exportsFound.length} exports, ${valueDeclared.length} declarations, ${functions.length + beams.length} members match`,
);
