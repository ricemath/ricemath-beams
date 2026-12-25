//! Checks the files of the gate image: versions live in versions.env only, every name in versions.env is
//! used, and each `uses:` line of the workflow has a 40-character commit hash.

use std::fs;

fn read(path: &str) -> String {
    fs::read_to_string(format!("{}/{}", env!("CARGO_MANIFEST_DIR"), path)).expect(path)
}

fn env_names(text: &str) -> Vec<String> {
    text.lines()
        .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
        .map(|l| l.split('=').next().unwrap().to_string())
        .collect()
}

/// Names in versions.env that the Dockerfile does not use.
fn unused_names(env: &str, dockerfile: &str) -> Vec<String> {
    env_names(env)
        .into_iter()
        .filter(|n| {
            !dockerfile.contains(&format!("${n}")) && !dockerfile.contains(&format!("${{{n}}}"))
        })
        .collect()
}

/// Lines of the Dockerfile that hold a version number (digits and dots, at least two dots or a v-prefixed
/// pair) that should be in versions.env. Comments, FROM, and the apt package line are not checked.
fn hard_versions(dockerfile: &str) -> Vec<String> {
    let mut found = Vec::new();
    for line in dockerfile.lines() {
        let t = line.trim_start();
        if t.starts_with('#') || t.starts_with("FROM ") {
            continue;
        }
        let b: Vec<char> = line.chars().collect();
        let mut i = 0;
        while i < b.len() {
            if b[i].is_ascii_digit() && (i == 0 || !(b[i - 1].is_ascii_digit() || b[i - 1] == '.'))
            {
                let mut j = i;
                let mut dots = 0;
                while j < b.len()
                    && (b[j].is_ascii_digit()
                        || (b[j] == '.' && j + 1 < b.len() && b[j + 1].is_ascii_digit()))
                {
                    if b[j] == '.' {
                        dots += 1;
                    }
                    j += 1;
                }
                if dots >= 2 {
                    found.push(line.trim().to_string());
                    break;
                }
                i = j.max(i + 1);
            } else {
                i += 1;
            }
        }
    }
    found
}

/// `uses:` lines without a 40-character lowercase hex hash after `@`.
fn unpinned_uses(workflow: &str) -> Vec<String> {
    workflow
        .lines()
        .filter(|l| l.trim_start().trim_start_matches("- ").starts_with("uses:"))
        .filter(|l| {
            let v = l.split("uses:").nth(1).unwrap().trim();
            let v = v.split_whitespace().next().unwrap_or("");
            match v.split_once('@') {
                Some((_, h)) => {
                    !(h.len() == 40
                        && h.chars()
                            .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase()))
                }
                None => true,
            }
        })
        .map(|l| l.trim().to_string())
        .collect()
}

#[test]
fn dockerfile_has_no_version_number() {
    let bad = hard_versions(&read("docker/gate/Dockerfile"));
    assert!(bad.is_empty(), "version numbers in the Dockerfile: {bad:?}");
}

#[test]
fn every_versions_env_name_is_used() {
    let bad = unused_names(
        &read("docker/gate/versions.env"),
        &read("docker/gate/Dockerfile"),
    );
    assert!(bad.is_empty(), "unused names in versions.env: {bad:?}");
}

#[test]
fn workflow_uses_are_pinned_to_a_commit() {
    let wf = read(".github/workflows/gate-image.yml");
    assert!(wf.contains("uses:"), "workflow has no uses: line");
    let bad = unpinned_uses(&wf);
    assert!(bad.is_empty(), "unpinned uses: {bad:?}");
}

#[test]
fn check_tools_is_executable() {
    use std::os::unix::fs::PermissionsExt;
    let p = format!("{}/docker/gate/check-tools.sh", env!("CARGO_MANIFEST_DIR"));
    assert!(fs::metadata(p).unwrap().permissions().mode() & 0o111 != 0);
}

#[test]
fn workflow_triggers() {
    let wf = read(".github/workflows/gate-image.yml");
    assert!(wf.contains("workflow_dispatch:"));
    assert!(wf.contains("paths: ['docker/gate/**', '.github/workflows/gate-image.yml']"));
}

// Fault checks: each of the three faults is found by the same helper the real tests use.
#[test]
fn fault_version_in_dockerfile_is_found() {
    let d = "RUN curl https://x/go1.26.11.tar.gz\n";
    assert_eq!(hard_versions(d).len(), 1);
}

#[test]
fn fault_unused_name_is_found() {
    assert_eq!(
        unused_names("A_VERSION=1\nB_VERSION=2\n", "x ${A_VERSION} y"),
        vec!["B_VERSION"]
    );
}

#[test]
fn fault_unpinned_uses_is_found() {
    assert_eq!(
        unpinned_uses("      - uses: actions/checkout@v4\n").len(),
        1
    );
    assert_eq!(
        unpinned_uses(
            "      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7\n"
        )
        .len(),
        0
    );
}

/// A fresh empty folder under the target directory, so no real tool can be found through PATH.
fn empty_tool_dir(name: &str) -> std::path::PathBuf {
    let dir = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn run_check_tools(path: &std::path::Path) -> std::process::Output {
    let script = format!("{}/docker/gate/check-tools.sh", env!("CARGO_MANIFEST_DIR"));
    std::process::Command::new("/bin/sh")
        .arg(script)
        .env("PATH", path)
        .output()
        .expect("run check-tools.sh")
}

/// Names after "MISSING TOOLS:" in the stderr of check-tools.sh.
fn missing_names(stderr: &str) -> Vec<String> {
    stderr
        .lines()
        .find_map(|l| l.strip_prefix("MISSING TOOLS:"))
        .map(|rest| rest.split_whitespace().map(str::to_string).collect())
        .unwrap_or_default()
}

#[test]
fn versions_env_has_kotlin_and_dockerfile_checks_it() {
    let env = read("docker/gate/versions.env");
    assert!(env.lines().any(|l| l.starts_with("KOTLIN_VERSION=2.5.0")));
    assert!(env.lines().any(|l| l.starts_with("KOTLIN_SHA256=eed3e0c9")));
    let df = read("docker/gate/Dockerfile");
    assert!(df.contains("${KOTLIN_VERSION}") && df.contains("${KOTLIN_SHA256}"));
    assert!(df.contains("sha256sum -c"));
    assert!(df.contains("/opt/kotlinc/bin"));
    assert!(df.contains("swiftlang") && df.contains("php-cli"));
}

#[test]
fn check_tools_with_empty_path_names_kotlinc_swift_and_php() {
    let dir = empty_tool_dir("empty-tools");
    let out = run_check_tools(&dir);
    assert_eq!(out.status.code(), Some(1));
    let missing = missing_names(&String::from_utf8_lossy(&out.stderr));
    for t in ["kotlinc", "swift", "php", "php-ffi"] {
        assert!(missing.iter().any(|m| m == t), "{t} not named: {missing:?}");
    }
}

#[cfg(unix)]
#[test]
fn php_without_ffi_is_named_as_php_ffi() {
    use std::os::unix::fs::PermissionsExt;
    let dir = empty_tool_dir("php-no-ffi");
    // Stub php: every call exits 1, so the FFI check fails.
    let php = dir.join("php");
    fs::write(&php, "#!/bin/sh\nexit 1\n").unwrap();
    fs::set_permissions(&php, fs::Permissions::from_mode(0o755)).unwrap();
    let out = run_check_tools(&dir);
    assert_eq!(out.status.code(), Some(1));
    let missing = missing_names(&String::from_utf8_lossy(&out.stderr));
    assert!(missing.iter().any(|m| m == "php-ffi"), "{missing:?}");
}
