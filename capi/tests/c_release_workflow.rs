//! Offline contract checks for C release archives and their documentation.

use std::{fs, path::Path};

const RELEASE_GUARD: &str = "github.event_name == 'push' && (startsWith(github.ref, 'refs/tags/v') || startsWith(github.ref, 'refs/tags/c-v'))";
const TARGETS: [&str; 5] = [
    "x86_64-unknown-linux-gnu",
    "aarch64-unknown-linux-gnu",
    "x86_64-apple-darwin",
    "aarch64-apple-darwin",
    "x86_64-pc-windows-msvc",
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
fn given_workflow_when_checked_then_only_tag_pushes_release_pinned_five_target_archives() {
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
