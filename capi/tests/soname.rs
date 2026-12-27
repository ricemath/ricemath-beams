//! Linux check: the shared library has a SONAME, and a program linked with its full path needs only the short name.

#![cfg(target_os = "linux")]

use std::{path::PathBuf, process::Command};

const SONAME: &str = "libricemath_beams_capi.so";

// `cargo test` does not build the cdylib, so build it into the profile folder of this test binary.
fn shared_library() -> PathBuf {
    let exe = std::env::current_exe().expect("test executable path");
    let profile_dir = exe
        .ancestors()
        .find(|dir| {
            matches!(
                dir.file_name().and_then(|n| n.to_str()),
                Some("debug" | "release")
            )
        })
        .expect("cargo profile folder")
        .to_path_buf();
    let release = profile_dir.file_name().and_then(|n| n.to_str()) == Some("release");
    let mut build = Command::new(env!("CARGO"));
    build.args([
        "build",
        "--offline",
        "--locked",
        "-p",
        "ricemath-beams-capi",
        "--lib",
    ]);
    if release {
        build.arg("--release");
    }
    assert!(
        build.status().expect("run cargo build").success(),
        "cargo build failed"
    );
    profile_dir.join(SONAME)
}

fn dynamic_section(path: &PathBuf) -> String {
    let out = Command::new("readelf")
        .arg("-d")
        .arg(path)
        .output()
        .expect("run readelf -d");
    assert!(
        out.status.success(),
        "readelf -d failed on {}",
        path.display()
    );
    String::from_utf8_lossy(&out.stdout).into_owned()
}

fn needed_entries(dynamic: &str) -> Vec<String> {
    dynamic
        .lines()
        .filter(|line| line.contains("(NEEDED)"))
        .filter_map(|line| {
            line.split('[')
                .nth(1)?
                .split(']')
                .next()
                .map(str::to_string)
        })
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
        .and_then(|line| {
            line.split('[')
                .nth(1)?
                .split(']')
                .next()
                .map(str::to_string)
        });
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
        .arg(format!("-Wl,-rpath,{}", lib.parent().unwrap().display()))
        .args(["-lm", "-ldl", "-lpthread", "-o"])
        .arg(&exe)
        .status()
        .expect("run cc");
    assert!(status.success(), "cc failed");
    let needed = needed_entries(&dynamic_section(&exe));
    assert!(
        needed.iter().any(|name| name == SONAME),
        "NEEDED is {needed:?}"
    );
    assert!(
        needed.iter().all(|name| !name.contains('/')),
        "NEEDED has a path: {needed:?}"
    );
}
