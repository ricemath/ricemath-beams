//! Given the Python package, its assistant resource is accessible through importlib.resources.
use std::process::Command;

#[test]
fn given_package_when_resource_opened_then_catalogue_matches_documentation() {
    let output = Command::new("python3")
        .args([
            "-B",
            "-c",
            "from importlib.resources import files; from pathlib import Path; assert files('pyrmathbeams').joinpath('assistant.json').read_bytes() == Path('docs/assistant/functions.json').read_bytes()",
        ])
        .env("PYTHONPATH", "python")
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("run Python resource check");
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
}
