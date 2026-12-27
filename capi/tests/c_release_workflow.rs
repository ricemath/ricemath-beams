//! Offline contract checks for C release archives and their documentation.

use std::{fs, path::Path};

const RELEASE_GUARD: &str = "github.event_name == 'push' && (startsWith(github.ref, 'refs/tags/v') || startsWith(github.ref, 'refs/tags/c-v'))";
const TARGETS: [&str; 6] = [
    "x86_64-unknown-linux-gnu",
    "aarch64-unknown-linux-gnu",
    "x86_64-apple-darwin",
    "aarch64-apple-darwin",
    "x86_64-pc-windows-msvc",
    "aarch64-pc-windows-msvc",
];

fn workflow() -> String {
    fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../.github/workflows/c-release.yml"),
    )
    .unwrap_or_default()
}

// This checks the deliberately fixed YAML layout without a YAML dependency.
fn valid_workflow(text: &str) -> bool {
    let Some((build, release)) = text.split_once("\n  release:\n") else {
        return false;
    };
    let Some((release_header, release_steps)) = release.split_once("    steps:\n") else {
        return false;
    };
    let actions: Vec<_> = text
        .lines()
        .filter_map(|line| {
            let trimmed = line.trim();
            trimmed
                .strip_prefix("- ")
                .unwrap_or(trimmed)
                .strip_prefix("uses:")
        })
        .collect();
    let pins_ok = !actions.is_empty()
        && actions.iter().all(|action| {
            action.trim().split_once('@').is_some_and(|(_, tail)| {
                tail.split_whitespace().next().is_some_and(|pin| {
                    pin.len() == 40 && pin.bytes().all(|byte| byte.is_ascii_hexdigit())
                })
            })
        });
    pins_ok
        && build.contains("on:\n  push:\n    tags: ['v*', 'c-v*']\n  workflow_dispatch:\n")
        && build.contains("permissions:\n  contents: read\n")
        && build.contains("fail-fast: false")
        && TARGETS.iter().all(|target| build.contains(target))
        && release_header
            .lines()
            .filter(|line| line.trim_start().starts_with("if:"))
            .count()
            == 1
        && release_header.contains(&format!("    if: {RELEASE_GUARD}\n"))
        && release_header.contains("    needs: build\n")
        && release_header.contains("    permissions:\n      contents: write\n")
        && !build.contains("gh release")
        && release_steps.contains("sha256sum *.tar.gz *.zip > SHA256SUMS.txt")
        && release_steps.contains("sha256sum -c SHA256SUMS.txt")
        && ["view", "create", "upload"]
            .iter()
            .all(|verb| release_steps.contains(&format!("gh release {verb}")))
}

#[test]
fn given_workflow_when_checked_then_only_tag_pushes_release_pinned_ten_archives() {
    assert!(valid_workflow(&workflow()));
}

#[test]
fn given_unsafe_workflow_mutations_when_checked_then_they_fail() {
    let original = workflow();
    assert!(valid_workflow(&original));
    for changed in [
        original.replace(RELEASE_GUARD, "github.event_name == 'workflow_dispatch'"),
        original.replace(RELEASE_GUARD, "startsWith(github.ref, 'refs/tags/v')"),
        original.replace(
            RELEASE_GUARD,
            &format!("{RELEASE_GUARD} || github.event_name == 'workflow_dispatch'"),
        ),
        original.replace(
            "actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1",
            "actions/checkout@v7",
        ),
        original.replace(
            "actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1",
            "actions/checkout",
        ),
        original.replace("aarch64-unknown-linux-gnu", "omitted-target"),
        original.replace("sha256sum -c SHA256SUMS.txt", "true"),
    ] {
        assert!(!valid_workflow(&changed));
    }
}

#[test]
fn given_c_docs_when_read_then_prebuilt_names_targets_and_verification_are_present() {
    let docs = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../docs/c-api.md"))
        .unwrap_or_default();
    for required in [
        "## Prebuilt archives",
        "https://github.com/ricemath/ricemath-beams/releases",
        "ricemath-beams-capi-<version>-<target>",
        "sha256sum -c SHA256SUMS.txt",
        ".tar.gz",
        ".zip",
    ]
    .into_iter()
    .chain(TARGETS)
    {
        assert!(docs.contains(required), "missing {required}");
    }
}

fn matrix_entries(text: &str) -> Vec<(String, String)> {
    let build = text.split("\n  release:\n").next().unwrap_or_default();
    let mut entries = Vec::new();
    let mut target = String::new();
    for line in build.lines().map(str::trim) {
        if let Some(value) = line.strip_prefix("- target: ") {
            target = value.to_string();
        } else if let Some(value) = line.strip_prefix("level: ") {
            entries.push((target.clone(), value.to_string()));
        }
    }
    entries
}

#[test]
fn given_workflow_when_matrix_read_then_it_has_ten_entries_with_levels() {
    let text = workflow();
    let entries = matrix_entries(&text);
    assert_eq!(entries.len(), 10);
    for target in TARGETS {
        assert!(entries.contains(&(target.to_string(), "baseline".to_string())));
    }
    for target in ["x86_64-unknown-linux-gnu", "x86_64-pc-windows-msvc"] {
        for level in ["x86-64-v3", "x86-64-v4"] {
            assert!(entries.contains(&(target.to_string(), level.to_string())));
        }
    }
    assert!(text.contains("os: windows-11-arm"));
    assert!(text.contains("-arch=$arch -host_arch=$arch"));
    assert!(text.contains("Microsoft.VisualStudio.Component.VC.Tools.ARM64"));
    assert!(!text.contains("-arch=x64"));
}

#[test]
fn given_workflow_when_read_then_levels_use_no_fma_replay_and_count_ten() {
    let text = workflow();
    assert!(text.contains(r#"RUSTFLAGS="-C target-cpu=${LEVEL} -C target-feature=-fma""#));
    assert!(!text.contains("target-cpu=native"));
    assert!(text.contains("built and not run"));
    assert!(text.contains("tests/c-archives/cpu.rs"));
    assert!(text.contains("python/tests/test_replay.py"));
    assert!(text.contains("RICEMATH_BEAMS_LIB"));
    assert!(text.contains(r#"test "${#archives[@]}" -eq 10"#));
    assert!(!text.contains("-eq 5"));
    assert!(text.contains("${package}-${LEVEL}"));
}

#[test]
fn given_c_docs_when_read_then_archive_table_lists_normal_first_and_levels() {
    let docs = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../docs/c-api.md"))
        .unwrap_or_default();
    let normal = docs.find("| Baseline (recommended)").unwrap_or(usize::MAX);
    let v3 = docs
        .find("| `ricemath-beams-capi-<version>-<target>-x86-64-v3`")
        .unwrap_or(0);
    assert!(normal < v3);
    for required in [
        "x86-64-v4",
        "ld-linux-x86-64.so.2 --help",
        "aarch64-pc-windows-msvc",
    ] {
        assert!(docs.contains(required), "missing {required}");
    }
}

fn release_ci() -> String {
    fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../.github/workflows/release-ci.yml"),
    )
    .unwrap_or_default()
}

fn job<'a>(text: &'a str, name: &str) -> &'a str {
    let head = format!("\n  {name}:\n");
    // A missing job gives an empty text, so each check on it fails.
    let Some(start) = text.find(&head) else {
        return "";
    };
    let rest = &text[start + head.len()..];
    let end = rest
        .find("\n  emulated:\n")
        .filter(|_| name != "emulated")
        .unwrap_or(rest.len());
    let end = rest
        .find("\n  musl:\n")
        .filter(|_| name == "native")
        .unwrap_or(end);
    &rest[..end]
}

#[test]
fn release_ci_tests_the_unpacked_package_in_each_job() {
    let text = release_ci();
    for name in ["native", "musl", "emulated"] {
        let body = job(&text, name);
        assert!(
            body.contains("cargo package --no-verify --allow-dirty --locked"),
            "{name}"
        );
        assert!(body.contains("tar -xzf"), "{name}");
        assert!(body.contains("${LIB_CRATE}-*"), "{name}");
    }
}

#[test]
fn release_ci_native_and_alpine_check_for_exactly_one_crate_file() {
    let text = release_ci();
    for name in ["native", "musl"] {
        assert!(
            job(&text, name).contains("expected exactly one .crate file"),
            "{name}"
        );
    }
}

#[test]
fn release_ci_windows_path_goes_through_cygpath() {
    assert!(job(&release_ci(), "native").contains("cygpath -u"));
}

fn capi_test_files() -> Vec<String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests");
    let Ok(entries) = fs::read_dir(root) else {
        return Vec::new();
    };
    let mut files: Vec<_> = entries
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|extension| extension == "rs"))
        .filter_map(|path| {
            path.file_name()
                .map(|name| name.to_string_lossy().into_owned())
        })
        .collect();
    files.sort();
    files
}

fn validate_platform_capi_test_coverage(text: &str, files: &[String]) -> Result<(), String> {
    if files.is_empty() {
        return Err("capi/tests has no Rust test files".to_string());
    }
    for name in ["native", "musl", "emulated"] {
        let body = job(text, name);
        let all_tests_command = body.lines().any(|line| {
            let command = line
                .trim()
                .strip_prefix("run:")
                .unwrap_or(line.trim())
                .trim();
            let Some(command) = command
                .strip_prefix("cargo test --release --locked -p \"$LIB_CAPI_PACKAGE\"")
                .or_else(|| {
                    command.strip_prefix("cross test --release --locked -p \"$LIB_CAPI_PACKAGE\"")
                })
            else {
                return false;
            };
            command.trim().is_empty() || command.trim().starts_with("--target ")
        });
        if !all_tests_command {
            return Err(format!(
                "{} are not all covered in {name}",
                files.join(", ")
            ));
        }
    }
    Ok(())
}

#[test]
fn release_ci_runs_each_capi_test_in_all_platform_jobs() {
    assert!(validate_platform_capi_test_coverage(&release_ci(), &capi_test_files()).is_ok());
}

#[test]
fn old_release_ci_fails_capi_test_coverage_check() {
    let old = release_ci().replace(
        "      - name: Test the C library\n        run: cargo test --release --locked -p \"$LIB_CAPI_PACKAGE\"\n",
        "",
    );
    assert!(validate_platform_capi_test_coverage(&old, &capi_test_files()).is_err());

    let filtered = release_ci().replace(
        "cargo test --release --locked -p \"$LIB_CAPI_PACKAGE\"",
        "cargo test --release --locked -p \"$LIB_CAPI_PACKAGE\" --test replay",
    );
    assert!(validate_platform_capi_test_coverage(&filtered, &capi_test_files()).is_err());
}

#[test]
fn release_ci_builds_capi_library_in_the_cargo_target_dir_before_each_test() {
    let text = release_ci();
    let native = job(&text, "native");
    assert!(native.contains("cargo build --release --locked -p \"$LIB_CAPI_PACKAGE\""));
    assert!(native.contains("cargo test --release --locked -p \"$LIB_CAPI_PACKAGE\""));

    let musl = job(&text, "musl");
    assert!(musl.contains("cargo build --release --locked -p \"$LIB_CAPI_PACKAGE\""));
    assert!(musl.contains("cargo test --release --locked -p \"$LIB_CAPI_PACKAGE\""));
    assert!(musl.contains("export CARGO_TARGET_DIR=/tmp/target"));

    let emulated = job(&text, "emulated");
    assert!(emulated.contains("cross build --release --locked -p \"$LIB_CAPI_PACKAGE\" --target"));
    assert!(emulated.contains("cross test --release --locked -p \"$LIB_CAPI_PACKAGE\" --target"));
    assert!(emulated.contains("CARGO_TARGET_DIR=\"$GITHUB_WORKSPACE/target/package-test\""));
}
