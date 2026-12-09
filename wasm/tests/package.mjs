// The npm package @ricemath/beams from an `npm pack` tarball: file list, load() and load(bytes).
// Usage: node --test wasm/tests/package.mjs
// RICEMATH_BEAMS_RESULTS=<fixture_results.tsv> reuses recorded results; else the native example writes them.
// RICEMATH_BEAMS_NO_BUILD=1 skips wasm/build-npm.sh (its output must exist).
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdirSync, mkdtempSync, readdirSync, readFileSync, renameSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, relative } from "node:path";
import { after, before, test } from "node:test";
import { fileURLToPath, pathToFileURL } from "node:url";

const root = fileURLToPath(new URL("../../", import.meta.url));
const js = join(root, "wasm/js");
const pkg = JSON.parse(readFileSync(join(js, "package.json"), "utf8"));
const cargoToml = readFileSync(join(root, "Cargo.toml"), "utf8");
const cargoVersion = cargoToml.match(/^version\s*=\s*"([^"]+)"/m)[1];
const cargoRepository = cargoToml.match(/^repository\s*=\s*"([^"]+)"/m)[1];

const run = (command, args, options = {}) => {
  const r = spawnSync(command, args, { encoding: "utf8", maxBuffer: 1 << 28, ...options });
  assert.equal(r.status, 0, `${command} ${args.join(" ")} failed:\n${r.stderr}`);
  return r.stdout;
};

let tmp;
let packed;
let installed;
let results;

before(() => {
  if (process.env.RICEMATH_BEAMS_NO_BUILD !== "1") run("bash", [join(root, "wasm/build-npm.sh")], { cwd: root });
  results = process.env.RICEMATH_BEAMS_RESULTS
    ? readFileSync(process.env.RICEMATH_BEAMS_RESULTS, "utf8")
    : run("cargo", ["run", "--locked", "--release", "--quiet", "-p", "ricemath-beams-wasm", "--example", "fixture_results"], {
        cwd: root,
      });
  tmp = mkdtempSync(join(tmpdir(), "ricemath-beams-npm-"));
  const env = { ...process.env, npm_config_cache: join(tmp, "npm-cache"), npm_config_update_notifier: "false" };
  [packed] = JSON.parse(run("npm", ["pack", "--json", "--ignore-scripts", "--pack-destination", tmp], { cwd: js, env }));
  // Install by extracting the tarball, as npm does, into node_modules of a temporary folder.
  const scope = join(tmp, "consumer/node_modules/@ricemath");
  mkdirSync(scope, { recursive: true });
  run("tar", ["-xzf", join(tmp, packed.filename), "-C", scope]);
  renameSync(join(scope, "package"), join(scope, "beams"));
  installed = join(scope, "beams");
  writeFileSync(join(tmp, "consumer/probe.mjs"), 'export * from "@ricemath/beams";\n');
});

after(() => {
  if (tmp) rmSync(tmp, { recursive: true, force: true });
});

test("package.json is publishable and matches the crate version", () => {
  assert.equal(pkg.private, undefined);
  assert.equal(pkg.name, "@ricemath/beams");
  assert.equal(pkg.version, cargoVersion);
  for (const f of ["beams.js", "beams.d.ts", "beams.wasm", "README.md", "LICENSE-MIT", "LICENSE-APACHE", "NOTICE"]) {
    assert.ok(pkg.files.includes(f), `files lists ${f}`);
  }
  assert.equal(pkg.publishConfig.access, "public");
  assert.equal(pkg.repository.directory, "wasm/js");
});

test("package.json repository, homepage and bugs name the root Cargo.toml repository", () => {
  const repository = cargoRepository;
  assert.equal(
    pkg.repository.url,
    `git+${repository}.git`,
    `package.json field "repository.url" must be "git+" + Cargo.toml repository + ".git"`,
  );
  assert.equal(pkg.repository.directory, "wasm/js", 'package.json field "repository.directory" must be "wasm/js"');
  assert.ok(
    typeof pkg.homepage === "string" && pkg.homepage.startsWith(repository),
    `package.json field "homepage" must start with the Cargo.toml repository ${repository}`,
  );
  assert.ok(
    typeof pkg.bugs?.url === "string" && pkg.bugs.url.startsWith(repository),
    `package.json field "bugs.url" must start with the Cargo.toml repository ${repository}`,
  );
});

test("package.json version equals the root Cargo.toml version", () => {
  assert.equal(pkg.version, cargoVersion, 'package.json field "version" must equal the Cargo.toml version');
});

test("no file of the packed tarball names ricemath-beams-rust", () => {
  const scan = (dir) => {
    const out = [];
    for (const e of readdirSync(dir, { withFileTypes: true })) {
      const p = join(dir, e.name);
      if (e.isDirectory()) out.push(...scan(p));
      else out.push(p);
    }
    return out;
  };
  const extracted = join(tmp, "unpacked");
  mkdirSync(extracted, { recursive: true });
  run("tar", ["-xzf", join(tmp, packed.filename), "-C", extracted]);
  for (const file of scan(extracted)) {
    const text = readFileSync(file, "latin1");
    assert.ok(!text.includes("ricemath-beams-rust"), `packed file ${relative(extracted, file)} names "ricemath-beams-rust"`);
  }
});

test("wasm/build-npm.sh output is in wasm/js", () => {
  assert.equal(readFileSync(join(js, "beams.wasm")).subarray(0, 4).toString("latin1"), "\0asm");
  for (const f of ["LICENSE-MIT", "LICENSE-APACHE", "NOTICE"]) {
    assert.equal(readFileSync(join(js, f), "utf8"), readFileSync(join(root, f), "utf8"), f);
  }
});

test("the tarball holds the .wasm and nothing outside the files list", () => {
  const paths = packed.files.map((f) => f.path).sort();
  assert.ok(paths.includes("beams.wasm"), "beams.wasm is packed");
  const allowed = new Set([...pkg.files, "package.json"]);
  assert.deepEqual(paths.filter((p) => !allowed.has(p)), []);
  console.log(`npm pack ${packed.filename}: ${paths.join(" ")}`);
});

test("load() with no argument and load(bytes) agree with the recorded results", async () => {
  const { load } = await import(pathToFileURL(join(tmp, "consumer/probe.mjs")).href);
  const line = results.split("\n").find((l) => {
    const c = l.split("\t");
    return c[0] === "R" && c[1] === "f64" && c[6] === "0" && c[7] !== "-";
  });
  assert.ok(line, "a recorded f64 result");
  const [, type, name, what, , args, , recorded] = line.split("\t");
  const bits = new DataView(new ArrayBuffer(8));
  const fromHex = (h) => {
    bits.setBigUint64(0, BigInt(`0x${h}`));
    return bits.getFloat64(0);
  };
  const toHex = (v) => {
    bits.setFloat64(0, v);
    return bits.getBigUint64(0).toString(16).padStart(16, "0");
  };
  const argv = args === "-" ? [] : args.split(",").map(fromHex);
  for (const m of [await load(), await load(readFileSync(join(installed, "beams.wasm")))]) {
    assert.equal(m.version, cargoVersion);
    assert.equal(Array.from(m[type].call(name, what, argv)).map(toHex).join(","), recorded, `${name} ${what}`);
  }
});
