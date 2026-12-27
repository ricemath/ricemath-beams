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
        // The ENV RUSTUP_TOOLCHAIN line is the one version the Dockerfile may hold; the
        // rustup_toolchain_matches_versions_env test checks it against versions.env.
        if t.starts_with('#') || t.starts_with("FROM ") || t.starts_with("ENV RUSTUP_TOOLCHAIN=") {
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

#[cfg(unix)]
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

#[cfg(unix)]
/// A fresh empty folder under the target directory, so no real tool can be found through PATH.
fn empty_tool_dir(name: &str) -> std::path::PathBuf {
    let dir = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[cfg(unix)]
fn run_check_tools(path: &std::path::Path) -> std::process::Output {
    let script = format!("{}/docker/gate/check-tools.sh", env!("CARGO_MANIFEST_DIR"));
    std::process::Command::new("/bin/sh")
        .arg(script)
        .env("PATH", path)
        .output()
        .expect("run check-tools.sh")
}

#[cfg(unix)]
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

#[cfg(unix)]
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

fn env_value(env: &str, name: &str) -> String {
    env.lines()
        .find_map(|l| l.strip_prefix(&format!("{name}=")))
        .unwrap_or_else(|| panic!("{name} missing in versions.env"))
        .to_string()
}

#[test]
fn rustup_toolchain_matches_versions_env() {
    let rust = env_value(&read("docker/gate/versions.env"), "RUST_VERSION");
    assert_eq!(rust, "1.100.1");
    let df = read("docker/gate/Dockerfile");
    assert!(
        df.lines()
            .any(|l| l == format!("ENV RUSTUP_TOOLCHAIN={rust}"))
    );
}

#[test]
fn js_tool_versions_are_the_build_machine_versions() {
    let env = read("docker/gate/versions.env");
    assert_eq!(env_value(&env, "ESLINT_VERSION"), "9.39.5");
    assert_eq!(env_value(&env, "TYPESCRIPT_ESLINT_VERSION"), "8.74.0");
    assert_eq!(env_value(&env, "PRETTIER_VERSION"), "3.10.2");
    assert_eq!(env_value(&env, "TYPES_NODE_VERSION"), "22.20.7");
    assert_eq!(env_value(&env, "TYPESCRIPT_VERSION"), "5.9.3");
    // No lock file with checksums exists in docker/gate/.
    let dir = format!("{}/docker/gate", env!("CARGO_MANIFEST_DIR"));
    for e in fs::read_dir(dir).unwrap() {
        let n = e.unwrap().file_name().to_string_lossy().to_string();
        assert!(!n.contains("lock"), "lock file {n} in docker/gate");
    }
}

#[test]
fn dockerfile_installs_testthat_and_system_site_pth() {
    let df = read("docker/gate/Dockerfile");
    assert!(df.contains("r-cran-testthat"));
    assert!(df.contains("gate-tools.pth"));
    assert!(df.contains("sysconfig.get_path('purelib', 'posix_local')"));
    assert!(df.contains("/opt/venv/bin/python -c"));
}

#[cfg(unix)]
#[test]
fn check_tools_names_testthat_pytest_rust_and_target() {
    let script = read("docker/gate/check-tools.sh");
    assert!(script.contains("library(testthat)"));
    assert!(script.contains("--system-site-packages"));
    assert!(script.contains("-m pytest --version"));
    assert!(script.contains("thumbv7em-none-eabihf"));
    assert!(script.contains("rustc --version"));
    let dir = empty_tool_dir("no-r-no-python");
    let out = run_check_tools(&dir);
    assert_eq!(out.status.code(), Some(1));
    let missing = missing_names(&String::from_utf8_lossy(&out.stderr));
    for t in [
        "testthat",
        "pytest",
        "rust-version",
        "thumbv7em-none-eabihf",
    ] {
        assert!(missing.iter().any(|m| m == t), "{t} not named: {missing:?}");
    }
}

#[test]
fn fault_rust_version_mismatch_is_found() {
    // A Dockerfile whose RUSTUP_TOOLCHAIN differs from versions.env is not accepted.
    let env = "RUST_VERSION=1.100.1\n";
    let df = "ENV RUSTUP_TOOLCHAIN=stable\n";
    let want = env_value(env, "RUST_VERSION");
    assert!(
        !df.lines()
            .any(|l| l == format!("ENV RUSTUP_TOOLCHAIN={want}"))
    );
}
