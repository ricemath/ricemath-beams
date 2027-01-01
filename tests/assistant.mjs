// Given assistant metadata, check the documented examples, search and installed package resource.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { test } from "node:test";

const root = new URL("../", import.meta.url);
const python = process.env.ASSISTANT_PYTHON || "python3";
const run = (args, env = process.env) => {
  const done = spawnSync(python, ["-B", ...args], {
    cwd: root,
    env,
    encoding: "utf8",
    timeout: 10000,
  });
  assert.equal(done.status, 0, `${done.error || ""}\n${done.stdout}\n${done.stderr}`);
  return done.stdout;
};

test("Given the package, when its resource opens, then it equals the documented catalogue", () => {
  run([
    "-c",
    "from importlib.resources import files; from pathlib import Path; import pyrmathbeams; " +
      (process.env.ASSISTANT_PYTHON
        ? "assert Path(pyrmathbeams.__file__).resolve().parent != Path('python/pyrmathbeams').resolve(); "
        : "") +
      "assert files('pyrmathbeams').joinpath('assistant.json').read_bytes() == " +
      "Path('docs/assistant/functions.json').read_bytes()",
  ]);
});

test("Given each question and example, when checked, then search and results agree", () => {
  assert.match(run(["tools/check_assistant.py", "pyrmathbeams"]), /assistant: good/);
});

test("Given a missing entry or wrong answer, when checked, then the fault is named", () => {
  assert.match(run(["tools/check_assistant.py", "pyrmathbeams", "--self-test"]), /assistant: good/);
});

test("Given the catalogue, when read, then each form and source matches the package and bibliography", () => {
  const data = JSON.parse(readFileSync(new URL("../docs/assistant/functions.json", import.meta.url)));
  assert.equal(data.library, "pyrmathbeams");
  run([
    "-c",
    "import json, tomllib; from pathlib import Path; import pyrmathbeams as p; " +
      "d=json.loads(Path('docs/assistant/functions.json').read_text()); " +
      "b=tomllib.loads(Path('docs/bibliography/functions.toml').read_text()); " +
      "w=tomllib.loads(Path('docs/bibliography/works.toml').read_text()); " +
      "h=Path('capi/include/ricemath_beams.h').read_text(); " +
      "assert all(e['forms']==[e['function']+'_f32'] + " +
      "[e['function']+s for s in ('_ratio','_i64') " +
      "if 'rm_beams_'+e['function']+s+'(' in h] for e in d['functions']); " +
      "assert all(hasattr(p,f) for e in d['functions'] for f in e['forms']); " +
      "assert all(e['function'] in b for e in d['functions']); " +
      "assert all(e['source'] in {*w, 'derivation', 'definition'} for e in d['functions'])",
  ]);
});
