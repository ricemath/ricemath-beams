//! The review gate scope (`tools/gate_scope.py`) passes its own self-test.
//! Skips with a message when python3 or the script is not in this checkout (the crate package has no tools/).

use std::path::Path;
use std::process::Command;

#[test]
fn gate_scope_self_test_passes() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let script = root.join("tools/gate_scope.py");
    if !script.exists() {
        eprintln!("skipped: tools/gate_scope.py is not in this checkout");
        return;
    }
    let Ok(python) = Command::new("python3").arg("--version").output() else {
        eprintln!("skipped: python3 is not installed");
        return;
    };
    assert!(python.status.success(), "python3 --version failed");
    let out = Command::new("python3")
        .arg("-I")
        .arg(&script)
        .arg("--self-test")
        .current_dir(root)
        .output()
        .expect("run python3 on tools/gate_scope.py");
    assert!(
        out.status.success(),
        "gate_scope self-test failed:\n{}",
        String::from_utf8_lossy(&out.stdout)
    );
}
