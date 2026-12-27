//! Linux check: the shared library has a SONAME, and a program linked with its full path needs only the short name.

#![cfg(target_os = "linux")]

use core::error::Error;
use std::{path::PathBuf, process::Command};

type TestResult = Result<(), Box<dyn Error>>;

const SONAME: &str = "libricemath_beams_capi.so";

// `cargo test` does not build the cdylib, so build it into the profile folder of this test binary.
fn shared_library() -> Result<PathBuf, Box<dyn Error>> {
    let exe = std::env::current_exe()?;
    let profile_dir = exe
        .ancestors()
        .find(|dir| {
            matches!(
                dir.file_name().and_then(|n| n.to_str()),
                Some("debug" | "release")
            )
        })
        .ok_or("cargo profile folder not found")?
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
    let status = build.status()?;
    if !status.success() {
        return Err("cargo build failed".into());
    }
    Ok(profile_dir.join(SONAME))
}

fn dynamic_section(path: &PathBuf) -> Result<String, Box<dyn Error>> {
    let out = Command::new("readelf").arg("-d").arg(path).output()?;
    if !out.status.success() {
        return Err(format!("readelf -d failed on {}", path.display()).into());
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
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
fn given_linux_build_when_read_then_soname_is_short_name() -> TestResult {
    let lib = shared_library()?;
    assert!(lib.exists(), "missing {}", lib.display());
    let dynamic = dynamic_section(&lib)?;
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
    Ok(())
}

#[test]
fn given_program_linked_with_full_path_when_read_then_needed_is_short_name() -> TestResult {
    let lib = shared_library()?;
    assert!(lib.exists(), "missing {}", lib.display());
    let out_dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"));
    let exe = out_dir.join("soname-smoke");
    let include = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("include");
    let source = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/smoke.c");
    let lib_dir = lib.parent().ok_or("library has no folder")?;
    let status = Command::new("cc")
        .args(["-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic", "-I"])
        .arg(&include)
        .arg(&source)
        .arg(&lib)
        .arg(format!("-Wl,-rpath,{}", lib_dir.display()))
        .args(["-lm", "-ldl", "-lpthread", "-o"])
        .arg(&exe)
        .status()?;
    assert!(status.success(), "cc failed");
    let needed = needed_entries(&dynamic_section(&exe)?);
    assert!(
        needed.iter().any(|name| name == SONAME),
        "NEEDED is {needed:?}"
    );
    assert!(
        needed.iter().all(|name| !name.contains('/')),
        "NEEDED has a path: {needed:?}"
    );
    Ok(())
}
