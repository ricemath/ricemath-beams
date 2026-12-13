// Runs each short example of docs/c-api.md and compares its output with the text block after it.
// An example is a ```c block (the body of main) followed at once by a ```text block.
// Run from the repository root, after `cargo build --release -p ricemath-beams-capi`.
import { test } from "node:test";
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

const page = readFileSync("docs/c-api.md", "utf8");
const pairs = [...page.matchAll(/^```c\n((?:(?!```)[\s\S])*?)\n```\n\n```text\n([\s\S]*?)\n```$/gm)]
  .filter((m) => !m[1].includes("#include"));
const dir = mkdtempSync(join(tmpdir(), "capi-readme-"));

test("the page has an example for each function section", () => {
  const sections = (page.match(/^### `/gm) ?? []).length;
  assert.equal(pairs.length, sections);
});

pairs.forEach((m, k) => {
  test(`example ${k + 1} prints the output of the page`, () => {
    const file = join(dir, `e${k}.c`);
    const exe = join(dir, `e${k}`);
    writeFileSync(file, `#include <stdio.h>\n#include "ricemath_beams.h"\nint main(void)\n{\n${m[1]}\nreturn 0;\n}\n`);
    execFileSync("cc", ["-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic", "-I", "capi/include", file,
      "target/release/libricemath_beams_capi.a", "-ldl", "-lpthread", "-lm", "-o", exe]);
    const got = execFileSync(exe, { encoding: "utf8" }).trim();
    assert.equal(got, m[2].trim());
  });
});
