//! Fast sampling checks without the optional oracle dependencies.

#[test]
fn density_grids_preserve_points_and_add_interior_samples() {
    // Given the generator, when its sampling helpers run, then grids retain the seed points.
    let script = r#"
import ast
from pathlib import Path
tree = ast.parse(Path('tools/oracle/gen_fixtures.py').read_text())
names = {'dense_grid'}
nodes = [n for n in tree.body if isinstance(n, ast.FunctionDef) and n.name in names]
assert len(nodes) == len(names), 'density helper missing'
exec(compile(ast.Module(body=nodes, type_ignores=[]), '<sampling>', 'exec'))
seed = [0.0, 0.1, 0.5, 1.0]
assert dense_grid(seed, 1) == seed
for k in (2, 3, 10):
    result = dense_grid(seed, k)
    assert len(result) == k * len(seed)
    assert len(set(result)) == len(result)
    assert set(seed) <= set(result)
    assert min(result) == min(seed) and max(result) == max(seed)
assert dense_grid([0.5], 10) == [0.5]
"#;
    let output = std::process::Command::new("python3")
        .args(["-I", "-c", script])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("python3 runs sampling checks");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}
