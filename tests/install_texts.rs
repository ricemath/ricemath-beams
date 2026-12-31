//! The user pages never say that a package is absent from a registry (`tools/check_install_texts.py`).
//! Skips with a message when python3 or the script is not in this checkout (the crate package has no tools/).

use std::path::Path;
use std::process::Command;

#[test]
fn install_texts_self_test_and_pages_pass() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let script = root.join("tools/check_install_texts.py");
    if !script.exists() {
        eprintln!("skipped: tools/check_install_texts.py is not in this checkout");
        return;
    }
    let Ok(_) = Command::new("python3").arg("--version").output() else {
        eprintln!("skipped: python3 is not installed");
        return;
    };
    for args in [vec!["--self-test"], vec![]] {
        let out = Command::new("python3")
            .arg("-I")
            .arg(&script)
            .args(&args)
            .current_dir(root)
            .output()
            .expect("run python3 on tools/check_install_texts.py");
        assert!(
            out.status.success(),
            "check_install_texts {args:?} failed:\n{}",
            String::from_utf8_lossy(&out.stdout)
        );
    }
}
