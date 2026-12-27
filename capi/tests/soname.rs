//! Linux check: the shared library has a SONAME, and a program linked with its full path needs only the short name.

#![cfg(target_os = "linux")]

use std::{path::PathBuf, process::Command};

const SONAME: &str = "libricemath_beams_capi.so";

// The test binary lives in target/<profile>/deps; the shared library is in target/<profile>.
fn shared_library() -> PathBuf {
    let exe = std::env::current_exe().expect("test executable path");
    let profile_dir = exe
        .parent()
        .and_then(|deps| deps.parent())
        .expect("target profile folder");
    profile_dir.join(SONAME)
}

fn dynamic_section(path: &PathBuf) -> String {
    let out = Command::new("readelf")
        .arg("-d")
        .arg(path)
        .output()
        .expect("run readelf -d");
    assert!(out.status.success(), "readelf -d failed on {}", path.display());
    String::from_utf8_lossy(&out.stdout).into_owned()
}

fn needed_entries(dynamic: &str) -> Vec<String> {
    dynamic
        .lines()
        .filter(|line| line.contains("(NEEDED)"))
        .filter_map(|line| line.split('[').nth(1)?.split(']').next().map(str::to_string))
        .collect()
}

#[test]
fn given_linux_build_when_read_then_soname_is_short_name() {
    let lib = shared_library();
    assert!(lib.exists(), "missing {}", lib.display());
    let dynamic = dynamic_section(&lib);
    let soname = dynamic
        .lines()
        .find(|line| line.contains("(SONAME)"))
        .and_then(|line| line.split('[').nth(1)?.split(']').next().map(str::to_string));
    assert_eq!(soname.as_deref(), Some(SONAME));
}

#[test]
fn given_program_linked_with_full_path_when_read_then_needed_is_short_name() {
    let lib = shared_library();
    assert!(lib.exists(), "missing {}", lib.display());
    let out_dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"));
    let exe = out_dir.join("soname-smoke");
    let include = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("include");
    let source = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/smoke.c");
    let status = Command::new("cc")
        .args(["-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic", "-I"])
        .arg(&include)
        .arg(&source)
        .arg(&lib)
        .args(["-Wl,-rpath,".to_string() + &lib.parent().unwrap().display().to_string(), "-lm", "-ldl", "-lpthread", "-o"])
        .arg(&exe)
        .status()
        .expect("run cc");
    assert!(status.success(), "cc failed");
    let needed = needed_entries(&dynamic_section(&exe));
    assert!(needed.iter().any(|name| name == SONAME), "NEEDED is {needed:?}");
    assert!(
        needed.iter().all(|name| !name.contains('/')),
        "NEEDED has a path: {needed:?}"
    );
}
