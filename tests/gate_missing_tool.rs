#![cfg(unix)]
//! Given a PATH without one tool, the gate check function fails with exit code 1 and names the tool.

use std::path::Path;
use std::process::Command;

fn run(tools: &str) -> Option<(i32, String)> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let gate = std::fs::read_to_string(root.join("tools/gate.sh")).ok()?;
    let start = gate.find("require_tools() {")?;
    let end = start + gate[start..].find("\n}\n")? + 3;
    let script = format!("{}\nrequire_tools {tools}\n", &gate[start..end]);
    let out = Command::new("/bin/bash")
        .env("PATH", "/nonexistent")
        .args(["-c", &script])
        .output()
        .unwrap();
    Some((
        out.status.code().unwrap(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    ))
}

#[test]
fn missing_tools_are_all_named_with_exit_one() {
    let Some((code, err)) = run("no_tool_one no_tool_two") else {
        println!("gate tool test: tools/ is absent in the packaged crate");
        return;
    };
    assert_eq!(code, 1);
    assert!(err.contains("MISSING TOOL: no_tool_one"), "{err}");
    assert!(err.contains("MISSING TOOL: no_tool_two"), "{err}");
}

#[test]
fn present_tool_passes() {
    let Some((code, err)) = run("true") else {
        return;
    };
    // With PATH=/nonexistent the builtin `command -v` finds only builtins; `true` is one.
    assert_eq!(code, 0, "{err}");
}

#[test]
fn no_skipped_line_in_gate_scripts() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let Ok(gate) = std::fs::read_to_string(root.join("tools/gate.sh")) else {
        return;
    };
    assert!(!gate.contains("SKIPPED"));
}
