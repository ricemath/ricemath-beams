//! Checks the platform-tests workflow: the emulator is registered before the emulated tests, and the
//! Alpine shell snippet that finds the one .crate file exits 0 with one file and 1 with none or two.

#![cfg(test)]

use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn repo_file(path: &str) -> String {
    let full = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(path);
    fs::read_to_string(&full).unwrap_or_else(|e| panic!("{}: {e}", full.display()))
}

/// The emulated job: the text from its header to the end of the file.
fn emulated_job(text: &str) -> &str {
    let start = text.find("\n  emulated:\n").expect("emulated job");
    &text[start..]
}

#[test]
fn given_emulated_job_when_read_then_binfmt_install_comes_before_the_tests() {
    let text = repo_file(".github/workflows/platform-tests.yml");
    let job = emulated_job(&text);
    let install = job
        .find("docker run --privileged --rm tonistiigi/binfmt --install all")
        .expect("binfmt install step");
    let tests_step = job
        .find("cross test --release --locked")
        .expect("cross test step");
    assert!(
        install < tests_step,
        "the emulator must be registered before the tests"
    );
}

#[test]
fn given_s390x_and_powerpc_when_read_then_a_version_of_at_least_8_is_required() {
    let text = repo_file(".github/workflows/platform-tests.yml");
    let job = emulated_job(&text);
    assert!(job.contains("docker run --rm --privileged tonistiigi/binfmt --version"));
    assert!(job.contains(
        "startsWith(matrix.target, 's390x') || startsWith(matrix.target, 'powerpc64le')"
    ));
    assert!(job.contains("-lt 8"));
    let check = job.find("--version").unwrap();
    let tests_step = job.find("cross test --release --locked").unwrap();
    assert!(
        check < tests_step,
        "the version check must come before the tests"
    );
}

/// The Alpine find step of release-ci.yml: from `pkg_root=` to the line that rejects a count other than one.
fn alpine_find_snippet() -> String {
    let text = repo_file(".github/workflows/release-ci.yml");
    let start = text
        .find("pkg_root=\"${CARGO_TARGET_DIR:-target}/package\"")
        .expect("pkg_root line");
    let rest = &text[start..];
    let end = rest
        .find("expected exactly one .crate file")
        .expect("count check")
        + rest[rest.find("expected exactly one .crate file").unwrap()..]
            .find('\n')
            .unwrap();
    rest[..end].to_string()
}

fn run_find_with(count: usize, tag: &str) -> i32 {
    let dir =
        std::env::temp_dir().join(format!("platform-tests-find-{}-{tag}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    let package = dir.join("target").join("package");
    fs::create_dir_all(&package).unwrap();
    for i in 0..count {
        fs::write(package.join(format!("ricemath-beams-0.1.{i}.crate")), b"x").unwrap();
    }
    let snippet = alpine_find_snippet();
    let status = Command::new("sh")
        .arg("-eu")
        .arg("-c")
        .arg(&snippet)
        .current_dir(&dir)
        .env("LIB_CRATE", "ricemath-beams")
        .env_remove("CARGO_TARGET_DIR")
        .status()
        .expect("run sh");
    let _ = fs::remove_dir_all(&dir);
    status.code().unwrap_or(-1)
}

#[test]
fn given_one_crate_file_when_the_alpine_find_runs_then_it_exits_0() {
    assert_eq!(run_find_with(1, "one"), 0);
}

#[test]
fn given_no_crate_file_when_the_alpine_find_runs_then_it_exits_1() {
    assert_eq!(run_find_with(0, "none"), 1);
}

#[test]
fn given_two_crate_files_when_the_alpine_find_runs_then_it_exits_1() {
    assert_eq!(run_find_with(2, "two"), 1);
}

