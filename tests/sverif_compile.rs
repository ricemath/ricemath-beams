//! Compile-time checks of SVERIF D1.11, D1.12 and D1.15 without a test dependency.

use std::path::PathBuf;
use std::process::Command;

fn compile(source: &str, diagnostic: Option<&str>) {
    let exe = std::env::current_exe().expect("test executable");
    let deps = exe.parent().expect("test directory");
    // The build wrapper may relocate the executable; Cargo still puts libraries in deps.
    let target = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target/debug/deps");
    let mut dirs = vec![deps.to_path_buf(), target];
    let build = exe
        .ancestors()
        .find(|p| p.file_name().is_some_and(|n| n == "debug"))
        .expect("debug build")
        .join("build");
    for package in std::fs::read_dir(build).expect("build outputs").flatten() {
        for unit in std::fs::read_dir(package.path())
            .into_iter()
            .flatten()
            .flatten()
        {
            let out = unit.path().join("out");
            if out.is_dir() {
                dirs.push(out);
            }
        }
    }
    let library = dirs
        .iter()
        .flat_map(|dir| std::fs::read_dir(dir).into_iter().flatten().flatten())
        .map(|entry| entry.path())
        .find(|path| {
            path.file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| {
                    name.starts_with("libricemath_beams-")
                        && path
                            .extension()
                            .is_some_and(|ext| ext.eq_ignore_ascii_case("rlib"))
                })
        })
        .expect("compiled library");
    let mut compiler = Command::new("rustc");
    for dir in &dirs {
        compiler
            .arg("-L")
            .arg(format!("dependency={}", dir.display()));
    }
    let output = compiler
        .args([
            "--edition=2024",
            "--crate-type=lib",
            "--emit=metadata",
            "--extern",
        ])
        .arg(format!("ricemath_beams={}", library.display()))
        .arg("-L")
        .arg(format!(
            "dependency={}",
            library.parent().unwrap().display()
        ))
        .args(["-o", "-", "-"])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .and_then(|mut child| {
            use std::io::Write;
            child
                .stdin
                .take()
                .expect("compiler input")
                .write_all(source.as_bytes())?;
            child.wait_with_output()
        })
        .expect("rustc");
    let stderr = String::from_utf8(output.stderr).unwrap();
    if let Some(message) = diagnostic {
        assert!(!output.status.success(), "must reject {source}");
        assert!(stderr.contains(message), "{stderr}");
    } else {
        assert!(output.status.success(), "{stderr}");
    }
}

// Given an external crate, when Float's seal is named, then privacy rejects access.
#[test]
fn float_seal_is_private() {
    assert!(include_str!("../src/float.rs").contains("+ private::Sealed"));
    compile("pub fn check<T: ricemath_beams::Float>() {}", None);
    compile(
        "impl ricemath_beams::float::private::Sealed for u32 {}",
        Some("private"),
    );
}

// Given an external match, when no wildcard covers future Error variants, then it fails.
#[test]
fn error_requires_a_wildcard() {
    let arms = "use ricemath_beams::Error; pub fn check(e: Error) { match e { Error::InvalidInput { .. } => (), Error::LengthMismatch { .. } => (), Error::NoValue { .. } => (),";
    compile(&format!("{arms} _ => () }} }}"), None);
    compile(&format!("{arms} }} }}"), Some("non-exhaustive"));
}

// Given the search-only types, when closed-form bounds are required, then compilation fails.
#[test]
fn search_only_types_have_no_closed_form_impl() {
    for name in [
        "fixed::FixedPartialUniform",
        "overhang::OverhangBothPoint",
        "overhang::OverhangBothUniform",
        "OverhangUniform",
    ] {
        compile(
            &format!(
                "use ricemath_beams::{{ClosedFormExtremes, {name} as B}}; fn bound<T: ClosedFormExtremes<f64>>() {{}} pub fn check() {{ bound::<B<f64>>(); }}"
            ),
            Some("ClosedFormExtremes"),
        );
    }
    compile(
        "use ricemath_beams::{ClosedFormExtremes, SimpleUniform}; fn bound<T: ClosedFormExtremes<f64>>() {} pub fn check() { bound::<SimpleUniform<f64>>(); }",
        None,
    );
}
