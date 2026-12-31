#![cfg(unix)]
//! Isolated checks of language selection and lint failures, without installed linters.

use std::fs;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

struct Tree(PathBuf);

impl Drop for Tree {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

fn git(root: &Path, args: &[&str]) {
    let output = Command::new("/usr/bin/git")
        .current_dir(root)
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .args(args)
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
}

fn tree(name: &str) -> Option<Tree> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools").is_dir() {
        println!("lint script tests: tools/ is absent in the packaged crate");
        return None;
    }
    let source = root.join("tools/lint.sh");
    assert!(source.is_file(), "tools/lint.sh is missing");
    let root = std::env::temp_dir().join(format!("beams_lint_{name}_{}", std::process::id()));
    fs::create_dir_all(root.join("tools")).unwrap();
    let tree = Tree(root);
    for folder in ["wasm", "cobol", "bin", "home"] {
        fs::create_dir(tree.0.join(folder)).unwrap();
    }
    fs::copy(source, tree.0.join("tools/lint.sh")).unwrap();
    fs::write(tree.0.join("wasm/seed.js"), "// seed\n").unwrap();
    fs::write(tree.0.join("cobol/seed.cob"), "seed\n").unwrap();
    for name in [
        "dirname", "mktemp", "rm", "cut", "sort", "grep", "cat", "touch", "git", "tr", "sed",
    ] {
        let executable = ["/usr/bin", "/bin"]
            .iter()
            .map(|folder| Path::new(folder).join(name))
            .find(|path| path.is_file())
            .unwrap_or_else(|| panic!("missing test utility {name}"));
        symlink(executable, tree.0.join("bin").join(name)).unwrap();
    }
    for name in ["node", "cobc"] {
        let path = tree.0.join("bin").join(name);
        fs::write(&path, "#!/bin/sh\nexit \"${LINT_TEST_STATUS:-0}\"\n").unwrap();
        fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
    }
    git(&tree.0, &["init", "-q"]);
    git(&tree.0, &["add", "."]);
    git(
        &tree.0,
        &[
            "-c",
            "user.name=Lint Test",
            "-c",
            "user.email=lint@example.invalid",
            "-c",
            "commit.gpgsign=false",
            "commit",
            "-qm",
            "seed",
        ],
    );
    git(&tree.0, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    Some(tree)
}

fn run(tree: &Tree, args: &[&str], status: &str) -> Output {
    Command::new("/bin/sh")
        .arg(tree.0.join("tools/lint.sh"))
        .args(args)
        .current_dir(&tree.0)
        .env_clear()
        .env("PATH", tree.0.join("bin"))
        .env("HOME", tree.0.join("home"))
        .env("LINT_TEST_STATUS", status)
        .output()
        .unwrap()
}

#[test]
fn clean_branch_selects_no_language() {
    let Some(tree) = tree("clean") else { return };
    let output = run(&tree, &[], "0");
    assert!(output.status.success(), "{output:?}");
    assert!(output.stdout.is_empty(), "{output:?}");
}

#[test]
fn untracked_file_selects_only_its_language() {
    let Some(tree) = tree("untracked") else {
        return;
    };
    fs::write(tree.0.join("wasm/new.js"), "// new\n").unwrap();
    let output = run(&tree, &[], "0");
    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "lint: wasm is done\n"
    );
}

#[test]
fn committed_and_modified_files_select_only_their_language() {
    let Some(tree) = tree("committed") else {
        return;
    };
    fs::write(tree.0.join("wasm/seed.js"), "// committed\n").unwrap();
    git(&tree.0, &["add", "wasm/seed.js"]);
    git(
        &tree.0,
        &[
            "-c",
            "user.name=Lint Test",
            "-c",
            "user.email=lint@example.invalid",
            "-c",
            "commit.gpgsign=false",
            "commit",
            "-qm",
            "change",
        ],
    );
    let output = run(&tree, &[], "0");
    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "lint: wasm is done\n"
    );
    git(&tree.0, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    fs::write(tree.0.join("wasm/seed.js"), "// modified\n").unwrap();
    let output = run(&tree, &[], "0");
    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "lint: wasm is done\n"
    );
}

#[test]
fn finding_exits_one_and_names_language() {
    let Some(tree) = tree("finding") else { return };
    fs::write(tree.0.join("wasm/new.js"), "bad\n").unwrap();
    let output = run(&tree, &[], "1");
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert!(String::from_utf8_lossy(&output.stdout).contains("lint: wasm has findings"));
}

#[test]
fn missing_tool_fails() {
    let Some(tree) = tree("missing") else { return };
    fs::remove_file(tree.0.join("bin/node")).unwrap();
    let output = run(&tree, &["wasm"], "0");
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(text.contains("lint: wasm has findings") && text.contains("required tool node"));
}

#[test]
fn all_and_list_include_both_languages() {
    let Some(tree) = tree("all") else { return };
    let output = run(&tree, &["--list"], "1");
    assert!(output.status.success(), "{output:?}");
    assert_eq!(String::from_utf8_lossy(&output.stdout), "wasm\ncobol\n");
    let output = run(&tree, &["--all"], "0");
    assert!(output.status.success(), "{output:?}");
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(text.contains("lint: wasm is done") && text.contains("lint: cobol is done"));
}

#[test]
fn all_reports_failures_for_each_language() {
    let Some(tree) = tree("all_findings") else {
        return;
    };
    let output = run(&tree, &["--all"], "1");
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(text.contains("lint: wasm has findings") && text.contains("lint: cobol has findings"));
}

#[test]
fn gate_preserves_excel_eslint_config_check() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools").is_dir() {
        println!("lint script tests: tools/ is absent in the packaged crate");
        return;
    }
    assert!(root.join("excel/eslint.config.mjs").is_file());
    let gate = fs::read_to_string(root.join("tools/gate.sh")).unwrap();
    assert!(
        gate.lines().any(|line| line
            == "eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests"),
        "the gate must retain the Excel ESLint configuration check"
    );
}
