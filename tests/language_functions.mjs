import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { test } from "node:test";

const run = (source) => {
  const result = spawnSync("python3", ["-I", "-c", `
import importlib.util
from pathlib import Path
spec = importlib.util.spec_from_file_location("coverage", "tools/check_language_functions.py")
coverage = importlib.util.module_from_spec(spec)
spec.loader.exec_module(coverage)
${source}
`], { encoding: "utf8", timeout: 5000 });
  assert.equal(result.status, 0, result.stderr || result.error?.message);
};

test("Given a removed function, self-test names the function and language", () => {
  run(`
lost = coverage.absent(["at"], {"go": set()})
assert coverage.check(lost, [], set()) == ["go: at is absent"]
assert coverage.self_test(["at"], {"go": {"at"}}) == []
assert coverage.self_test(["at"], {"go": set()}) == ["self-test: go: no function was found"]
`);
});

test("Given an implemented gap, check fails until write removes its entry", () => {
  run(`
from tempfile import TemporaryDirectory
with TemporaryDirectory() as folder:
    path = Path(folder) / "gaps.txt"
    coverage.write_gaps(path, {("go", "at"), ("ada", "at")}, [])
    assert coverage.read_gaps(path) == {("go", "at"), ("ada", "at")}
    assert coverage.check({("ada", "at")}, [], coverage.read_gaps(path)) == ["go: at is there: run --write"]
    coverage.write_gaps(path, {("ada", "at"), ("go", "new_call")}, [])
    assert coverage.read_gaps(path) == {("ada", "at")}
    assert coverage.check({("ada", "at")}, [], coverage.read_gaps(path)) == []
    assert coverage.check({("ada", "at"), ("go", "new_call")}, [], coverage.read_gaps(path)) == ["go: new_call is absent"]
`);
});

test("Given mismatched library exports, both directions name the fault", () => {
  run(`
from tempfile import TemporaryDirectory
from types import SimpleNamespace
from unittest.mock import patch
with TemporaryDirectory() as folder:
    root = Path(folder)
    (root / "capi/include").mkdir(parents=True)
    (root / "capi/include/beams.h").write_text("int rm_beams_at(void);\\n")
    with patch.object(coverage.subprocess, "run", return_value=SimpleNamespace(stdout="rm_beams_extra T 0 0\\n")):
        assert coverage.exports(root, "library.so") == ["rm_beams_at is in the header and not in the library", "rm_beams_extra is in the library and not in the header"]
    with patch.object(coverage.subprocess, "run", return_value=SimpleNamespace(stdout="rm_beams_at T 0 0\\n")):
        assert coverage.exports(root, "library.so") == []
`);
});

test("Given exceptions and spelling variants, reject stale and vague rows", () => {
  run(`
assert "atfloat32uncertain" in coverage.spellings("at_f32_u")
assert coverage.check({("go", "at_u")}, [("go", "*_u", "the name is AtMeasured")], set()) == []
assert coverage.check(set(), [("go", "*_u", "the name is AtMeasured")], set()) == ["go: *_u: the exception is not necessary"]
assert "this is no reason" in coverage.check({("go", "at")}, [("go", "at", "later")], set())[0]
`);
});
