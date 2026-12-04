import { cpSync, existsSync, mkdirSync, readFileSync, readdirSync, writeFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { spawnSync } from "node:child_process";

const root = fileURLToPath(new URL("../../", import.meta.url));
const read = (path) => readFileSync(resolve(root, path), "utf8");
const metadata = "excel/generated/functions.json";
const resources = ["excel/src/functions.html", "excel/src/register.js", metadata];
function fail(message) {
  throw new Error(message);
}
function shape(type, aliases) {
  type = aliases.get(type.trim()) || type;
  const match = /^(number|string|boolean)((?:\[\]){0,2})$/.exec(type.trim());
  if (!match || match[2] === "[]") fail(`Unsupported Excel type: ${type}`);
  return { type: match[1], dimensionality: match[2] ? "matrix" : "scalar" };
}
function functionsJson(check) {
  const functions = [];
  for (const file of readdirSync(resolve(root, "excel/src")).sort()) {
    if (!file.endsWith(".ts")) continue;
    const source = read(`excel/src/${file}`);
    const aliases = new Map(
      [...source.matchAll(/\btype\s+(\w+)\s*=\s*([^;]+);/g)].map((m) => [m[1], m[2]]),
    );
    const blocks =
      /\/\*\*((?:(?!\*\/)[\s\S])*)\*\/\s*export function (\w+)\s*\(([^)]*)\)\s*:\s*([^\{]+)\{/g;
    for (const [, block, name, args, result] of source.matchAll(blocks)) {
      const lines = block.split("\n").map((line) => line.replace(/^\s*\* ?/, "").trim());
      const tag = lines.find((line) => line.startsWith("@customfunction"));
      if (!tag) continue;
      const id = tag.split(/\s+/)[1] || name.toUpperCase();
      for (const line of lines)
        if (/^@param\b/.test(line) && !/^@param\s+\w+\s+\S/.test(line))
          fail(`${id}: missing @param text`);
      const firstTag = lines.findIndex((line) => line.startsWith("@"));
      const description = lines.slice(0, firstTag).join(" ").trim();
      if (!description) fail(`${id}: missing description`);
      const parameters = args.trim()
        ? args
            .split(",")
            .filter((arg) => arg.trim())
            .map((arg) => {
              const [parameter, type] = arg.trim().split(/\s*:\s*/);
              const text = lines.find((line) => line.startsWith(`@param ${parameter} `));
              const description = text?.slice(`@param ${parameter} `.length).trim();
              if (!description) fail(`${id}: missing @param ${parameter} text`);
              return { name: parameter, description, ...shape(type, aliases) };
            })
        : [];
      if (functions.some((fn) => fn.id === id)) fail(`${id}: duplicate id`);
      functions.push({
        id,
        name: tag.split(/\s+/)[2] || id,
        description,
        parameters,
        result: shape(result, aliases),
      });
    }
  }
  if (!functions.length) fail("No custom functions found");
  const output = JSON.stringify({ functions }, null, 2) + "\n";
  if (check) {
    const old = read(metadata).split("\n"),
      next = output.split("\n");
    const line = next.findIndex((text, i) => text !== old[i]);
    if (line >= 0 || old.length !== next.length) {
      const index = line >= 0 ? line : next.length;
      const preceding = next
        .slice(0, index + 1)
        .join("\n")
        .match(/"id": "([^"]+)"/g);
      fail(`${preceding?.at(-1) || functions[0].id}: functions.json differs at line ${index + 1}`);
    }
  } else {
    mkdirSync(resolve(root, "excel/generated"), { recursive: true });
    writeFileSync(resolve(root, metadata), output);
  }
}

// A strict XML subset for this manifest: elements, quoted attributes, comments and entities.
function parseXml(source) {
  const stack = [],
    nodes = [];
  let offset = 0,
    roots = 0;
  const tokens =
    /<!--[\s\S]*?-->|<\?xml\s[^?]*\?>|<\/?[A-Za-z_][\w:.-]*(?:\s+[A-Za-z_][\w:.-]*\s*=\s*(?:"[^"<]*"|'[^'<]*'))*\s*\/?>|[^<]+/g;
  for (const match of source.matchAll(tokens)) {
    const token = match[0];
    if (match.index !== offset) fail("Malformed XML");
    offset += token.length;
    if (/^<!--|^<\?xml/.test(token)) continue;
    if (/&(?!(?:amp|lt|gt|quot|apos|#\d+|#x[\da-fA-F]+);)/.test(token))
      fail("Malformed XML entity");
    if (!token.startsWith("<")) {
      if (!stack.length && token.trim()) fail("XML text outside root");
      if (stack.length) stack.at(-1).text += token.trim();
    } else if (token.startsWith("</")) {
      if (stack.pop()?.name !== token.slice(2, -1).trim()) fail("Mismatched XML element");
    } else {
      const name = /^<([\w:.-]+)/.exec(token)[1];
      const attrs = [...token.matchAll(/([\w:.-]+)\s*=\s*["']([^"']*)["']/g)];
      if (new Set(attrs.map((attr) => attr[1])).size !== attrs.length)
        fail("Duplicate XML attribute");
      if (!stack.length) roots++;
      const node = {
        name,
        attrs: Object.fromEntries(attrs.map((attr) => [attr[1], attr[2]])),
        text: "",
      };
      nodes.push(node);
      if (!token.endsWith("/>")) stack.push(node);
    }
  }
  if (offset !== source.length || stack.length || roots !== 1) fail("Incomplete XML");
  return nodes;
}
function checkManifest() {
  const nodes = parseXml(read("excel/manifest.xml"));
  const text = (name) => nodes.find((node) => node.name === name)?.text;
  if (!/^[\da-f]{8}(?:-[\da-f]{4}){3}-[\da-f]{12}$/i.test(text("Id") || ""))
    fail("Manifest Id must be a GUID");
  if (text("Version") !== JSON.parse(read("excel/package.json")).version + ".0")
    fail("Manifest Version differs from package.json");
  const namespace = nodes.find((node) => node.name === "Namespace")?.attrs.resid;
  if (
    !namespace ||
    nodes.find((node) => node.attrs.id === namespace)?.attrs.DefaultValue !== "BEAMS"
  )
    fail("Manifest namespace must be BEAMS");
  for (const node of nodes) {
    for (const [key, value] of Object.entries(node.attrs)) {
      if (key !== "DefaultValue" || !["bt:Url", "SourceLocation"].includes(node.name)) continue;
      const url = new URL(value);
      const path = url.pathname.slice(1);
      if (url.origin !== "https://localhost:3000" || !resources.includes(path))
        fail(`Missing build resource: ${value}`);
      const source = path === "excel/src/register.js" ? "excel/src/register.ts" : path;
      if (!existsSync(resolve(root, source))) fail(`Missing source resource: ${source}`);
    }
    if (node.attrs.resid && !nodes.some((entry) => entry.attrs.id === node.attrs.resid))
      fail(`Missing resource id: ${node.attrs.resid}`);
  }
  return resources;
}
function build(out) {
  checkManifest();
  functionsJson(true);
  const result = spawnSync(
    "tsc",
    ["-p", resolve(root, "excel/tsconfig.json"), "--rootDir", root, "--outDir", out],
    { stdio: "inherit" },
  );
  if (result.error) throw result.error;
  if (result.status !== 0) fail("tsc failed");
  for (const path of [
    "wasm/js/beams.js",
    "wasm/js/package.json",
    "excel/package.json",
    "excel/src/functions.html",
    metadata,
    "excel/manifest.xml",
  ]) {
    const dest = resolve(out, path);
    mkdirSync(dirname(dest), { recursive: true });
    cpSync(resolve(root, path), dest);
  }
  const wasm = resolve(root, "target/wasm/ricemath_beams_wasm.wasm");
  if (existsSync(wasm)) cpSync(wasm, resolve(out, "excel/src/ricemath_beams_wasm.wasm"));
  else console.log("SKIPPED: ricemath_beams_wasm.wasm is not built");
  for (const path of resources)
    if (!existsSync(resolve(out, path))) fail(`Missing build resource: ${path}`);
}
try {
  const [command, argument, ...extra] = process.argv.slice(2);
  if (extra.length) fail("Unexpected arguments");
  if (command === "functions-json" && (!argument || argument === "--check"))
    functionsJson(argument === "--check");
  else if (command === "check-manifest" && !argument) checkManifest();
  else if (command === "build" && argument) build(resolve(argument));
  else fail("Usage: addin.mjs functions-json [--check] | check-manifest | build <out>");
} catch (error) {
  console.error(error.message);
  process.exitCode = 1;
}
