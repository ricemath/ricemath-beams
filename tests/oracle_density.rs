//! Fast sampling checks without the optional oracle dependencies.

const SAMPLING_CHECKS: &str = r"
import argparse
import ast
import contextlib
import io
import itertools
import math
import os
import sys
import types
from pathlib import Path
tree = ast.parse(Path('tools/oracle/gen_fixtures.py').read_text())
names = {'dense_grid', 'dense_configs', 'engine_rows'}
nodes = [n for n in tree.body if isinstance(n, ast.FunctionDef) and n.name in names]
assert len(nodes) == len(names), 'density helper missing'
# Preserve the generator's annotation semantics without importing its optional dependencies.
future = [n for n in tree.body if isinstance(n, ast.ImportFrom) and n.module == '__future__']
exec(compile(ast.Module(body=future + nodes, type_ignores=[]), '<sampling>', 'exec'))
# Given deferred generator annotations, extracting helpers must preserve their string form.
assert dense_configs.__annotations__['discrete'] == 'Iterable[int]'
seed = [0.0, 0.1, 0.5, 1.0]
assert dense_grid(seed, 1) == seed
for k in (2, 3, 10):
    result = dense_grid(seed, k)
    assert len(result) == k * len(seed)
    assert len(set(result)) == len(result)
    assert set(seed) <= set(result)
    assert min(result) == min(seed) and max(result) == max(seed)
assert dense_grid([0.5], 10) == [0.5]
seed = [[0, 0.0], [0, 1.0], [1, 0.0], [1, 1.0]]
result = dense_configs(seed, 10, (0,))
assert len(result) == 10 * len(seed)
assert all(row[0] in (0, 1) for row in result)
assert all(row in result for row in seed)
assert dense_configs([[math.nan], [math.inf]], 10) == [[math.nan], [math.inf]]
fm = types.SimpleNamespace(ENGINE_CONFIGS=[
    (2.0, [[0, 1.0, 3.0, 0.0, 0.0]], (1.0, 1.0)),
    (4.0, [[2, 0.0, 4.0, 3.0, 3.0]], (1.0, 1.0))])
captured = []
fm.engine_check = lambda length, loads: captured.append((length, loads, (1.0, 1.0))) or True
to_type = lambda value, kind: value
rows = types.SimpleNamespace(error=lambda *args: None)
engine_rows('f64', rows, {}, 10)
assert len(captured) == 80
assert all(seed in captured for seed in fm.ENGINE_CONFIGS)
for length, loads, ei in captured:
    assert 2 <= length <= 4
    for load in loads:
        assert 0 <= load[1] <= length
        if load[0] == 2:
            assert load[1] < load[2] <= length
__file__ = str(Path('tools/oracle/gen_fixtures.py').resolve())
entry = tree.body[-1].body[:-1]
cli = compile(ast.Module(body=entry, type_ignores=[]), '<arguments>', 'exec')
for flags in (['--density', '0'], ['--density', '-1'], ['--density', '1.5'],
              ['--density', '10'], ['--density', '10', '--out', 'tests/fixtures'],
              ['--density', '10', '--out', 'tests/fixtures/nested'],
              ['--density', '10', '--out', 'target/dense', '--summary', 'tests/fixtures/beams.tsv']):
    sys.argv = ['generator', '--date', '2026-11-30'] + flags
    with contextlib.redirect_stderr(io.StringIO()):
        try:
            exec(cli)
        except SystemExit as error:
            assert error.code == 2
        else:
            raise AssertionError(flags)
sys.argv = ['generator', '--date', '2026-11-30']
exec(cli)
assert args.density == 1 and args.out == 'tests/fixtures'
sys.argv += ['--density', '10', '--out', 'target/dense']
exec(cli)
assert args.out == 'target/dense'
";

#[test]
fn density_grids_preserve_points_and_add_interior_samples() {
    // Given the generator, when its sampling helpers run, then grids retain the seed points.
    let output = std::process::Command::new("python3")
        .args(["-I", "-c", SAMPLING_CHECKS])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output();
    let output = match output {
        Ok(output) => output,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            eprintln!(
                "SKIPPED: repository sampling checks require python3, which is not installed"
            );
            return;
        }
        Err(error) => panic!("cannot run python3 sampling checks: {error}"),
    };
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}
