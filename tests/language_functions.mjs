import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { test } from "node:test";

const run = (source) => {
  const result = spawnSync(
    "python3",
    [
      "-I",
      "-c",
      `
import importlib.util
from pathlib import Path
spec = importlib.util.spec_from_file_location("coverage", "tools/check_language_functions.py")
coverage = importlib.util.module_from_spec(spec)
spec.loader.exec_module(coverage)
${source}
`,
    ],
    { encoding: "utf8", timeout: 5000 },
  );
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
    path = Path(folder) / "language_gaps"
    coverage.write_gaps(path, {("go", "at"), ("ada", "at")}, [])
    assert coverage.read_gaps(path) == {("go", "at"), ("ada", "at")}
    head = "# Functions of the C header that this language does not have yet. Write them; add no line.\\n"
    assert (path / "go.txt").read_text() == head + "at\\n"
    assert (path / "ada.txt").read_text() == head + "at\\n"
    other = path / "ada.txt"
    other.write_text(other.read_text() + "# Preserve this comment.\\n")
    before, modified = other.read_bytes(), other.stat().st_mtime_ns
    assert coverage.check({("ada", "at")}, [], coverage.read_gaps(path)) == ["go: at is there: run --write"]
    coverage.write_gaps(path, {("ada", "at"), ("go", "new_call")}, [])
    assert coverage.read_gaps(path) == {("ada", "at")}
    assert not (path / "go.txt").exists()
    assert other.read_bytes() == before
    assert other.stat().st_mtime_ns == modified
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

test("Given an existing folder, write never adds gaps or language files", () => {
  run(`
from tempfile import TemporaryDirectory
with TemporaryDirectory() as folder:
    path = Path(folder) / "language_gaps"
    coverage.write_gaps(path, {("go", "at"), ("go", "reactions")}, [])
    assert (path / "go.txt").read_text().splitlines()[1:] == ["at", "reactions"]
    coverage.write_gaps(path, {("go", "at"), ("go", "new_call"), ("ada", "at")}, [])
    assert coverage.read_gaps(path) == {("go", "at")}
    coverage.write_gaps(path, set(), [])
    assert list(path.iterdir()) == []
    coverage.write_gaps(path, {("go", "at")}, [])
    assert list(path.iterdir()) == []
`);
});

test("Given an exception, write removes only the matching language gap", () => {
  run(`
from tempfile import TemporaryDirectory
with TemporaryDirectory() as folder:
    path = Path(folder) / "language_gaps"
    lost = {("go", "at_u"), ("ada", "at_u")}
    coverage.write_gaps(path, lost, [])
    coverage.write_gaps(path, lost, [("go", "*_u", "the name is AtMeasured")])
    assert coverage.read_gaps(path) == {("ada", "at_u")}
`);
});

test("Given an unknown gap filename or legacy list, reading and writing fail", () => {
  run(`
from tempfile import TemporaryDirectory
with TemporaryDirectory() as folder:
    path = Path(folder) / "language_gaps"
    path.mkdir()
    for filename in ("unknown.txt", "go.csv"):
        wrong = path / filename
        wrong.write_text("at\\n")
        for action in (lambda: coverage.read_gaps(path), lambda: coverage.write_gaps(path, set(), [])):
            try:
                action()
            except ValueError as error:
                assert filename in str(error)
            else:
                raise AssertionError("invalid filename accepted")
        wrong.unlink()
    legacy = path.with_suffix(".txt")
    legacy.write_text("at: go\\n")
    for present in (True, False):
        if not present:
            path.rmdir()
        for action in (lambda: coverage.read_gaps(path), lambda: coverage.write_gaps(path, set(), [])):
            try:
                action()
            except ValueError as error:
                assert "language_gaps.txt" in str(error)
                assert "git rm tools/language_gaps.txt" in str(error)
                assert "python3 -I tools/check_language_functions.py --write" in str(error)
            else:
                raise AssertionError("legacy list accepted")
    assert legacy.read_text() == "at: go\\n"
`);
});

test("Given two languages finishing the same function, git merges without a conflict", (t) => {
  if (spawnSync("git", ["--version"]).error?.code === "ENOENT") {
    t.skip("git is absent");
    return;
  }
  run(`
from tempfile import TemporaryDirectory
with TemporaryDirectory() as folder:
    root = Path(folder)
    path = root / "tools/language_gaps"
    def git(*args):
        return coverage.subprocess.run(
            ["git", "-c", "user.name=Test", "-c", "user.email=test@example.invalid",
             "-c", "commit.gpgsign=false", "-c", "core.hooksPath=/dev/null", *args],
            cwd=root, check=True, capture_output=True, text=True)
    git("init", "-q", "-b", "baseline")
    lost = {("go", "at"), ("go", "reactions"), ("ada", "at"), ("ada", "reactions")}
    coverage.write_gaps(path, lost, [])
    git("add", ".")
    git("commit", "-qm", "Initial gaps")
    git("checkout", "-qb", "go")
    coverage.write_gaps(path, lost - {("go", "at")}, [])
    git("commit", "-qam", "Complete Go function")
    git("checkout", "-qb", "ada", "baseline")
    coverage.write_gaps(path, lost - {("ada", "at")}, [])
    git("commit", "-qam", "Complete Ada function")
    git("merge", "--no-edit", "go")
    assert coverage.read_gaps(path) == {("go", "reactions"), ("ada", "reactions")}
    assert git("status", "--porcelain").stdout == ""
`);
});

test("Given the last plain-function gaps, each language implements or explains them", () => {
  run(`
wanted = {
    "ada": {"beam_check", "kind_name"},
    "cobol": {"kind_name", "version"},
    "excel": {"beam_check", "kind_name"},
    "excel-xll": {"beam_check", "kind_name", "version"},
    "fortran": {"beam_check"},
}
root = Path.cwd()
lost = coverage.absent(coverage.functions(root), {
    language: coverage.names(root, language) for language in wanted
})
rows = coverage.exceptions(root)
for language, functions in wanted.items():
    for name in functions:
        assert (language, name) not in coverage.read_gaps(root / coverage.GAPS), (language, name)
        assert not coverage.check({(language, name)} & lost, [
            row for row in rows if row[0] == language and row[1] == name
        ], set()), (language, name)
`);
});
