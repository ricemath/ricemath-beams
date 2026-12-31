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

test("Given headers with comments and helpers, inventory retains computing names", () => {
  run(`
from tempfile import TemporaryDirectory
with TemporaryDirectory() as folder:
    root = Path(folder)
    (root / "capi/include").mkdir(parents=True)
    (root / "capi/include/ricemath_beams.h").write_text("""
/* int rm_beams_comment(void); */
// int rm_beams_line_comment(void);
#define example rm_beams_macro()
int rm_beams_at(void);
int rm_beams_at_f32(void);
int rm_beams_reactions(void);
int rm_beams_status_name(void);
""")
    (root / "capi/include/ricemath_beams_uncertain.h").write_text("int rm_beams_at_u(void);\\n")
    assert coverage.c_names(root) == {"rm_beams_at", "rm_beams_at_f32", "rm_beams_reactions", "rm_beams_status_name", "rm_beams_at_u"}
    assert coverage.functions(root) == ["at", "at_f32", "at_u", "reactions"]
`);
});

test("Given names only in tests and build outputs, language scan reports them absent", () => {
  run(`
from tempfile import TemporaryDirectory
with TemporaryDirectory() as folder:
    root = Path(folder)
    files = {
        "go/api.go": "func InfluenceMoment() {}",
        "go/api_test.go": "func Reactions() {}",
        "go/tests/api.go": "func At() {}",
        "go/examples/api.go": "func At() {}",
        "go/target/api.go": "func At() {}",
        "go/node_modules/api.go": "func At() {}",
        "go/docs.txt": "At Reactions",
    }
    for name, text in files.items():
        path = root / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text)
    found = coverage.names(root, "go")
    assert "influencemoment" in found
    assert coverage.absent(["at", "reactions", "influence_moment"], {"go": found}) == {("go", "at"), ("go", "reactions")}
`);
});

test("Given broken omission reporting, the mutation self-test rejects the checker", () => {
  run(`
from unittest.mock import patch
with patch.object(coverage, "check", return_value=[]):
    assert coverage.self_test(["at"], {"go": {"at"}}) == ["self-test: go: the absent function at was not found"]
`);
});
