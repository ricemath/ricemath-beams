//! Contract tests of the shared wheel workflow: the two package kinds, the pins and the absence of
//! publish steps and secrets. The tests read the workflow as text.

use std::fs;

fn workflow() -> String {
    fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/.github/workflows/platform-wheels.yml"
    ))
    .expect("workflow file")
}

/// Text of one job: from its header line to the next job header or the end.
fn job(text: &str, name: &str) -> String {
    let head = format!("\n  {name}:\n");
    let start = text
        .find(&head)
        .unwrap_or_else(|| panic!("job {name} missing"))
        + 1;
    let rest = &text[start + head.len() - 1..];
    let end = rest
        .lines()
        .skip(1)
        .scan(0usize, |pos, l| {
            let here = *pos;
            *pos += l.len() + 1;
            Some((here, l))
        })
        .find(|(_, l)| {
            l.starts_with("  ")
                && !l.starts_with("   ")
                && l.trim_end().ends_with(':')
                && !l.trim_start().starts_with('#')
        })
        .map_or(rest.len(), |(p, _)| {
            p + rest.lines().next().unwrap().len() + 1
        });
    rest[..end.min(rest.len())].to_string()
}

#[test]
fn default_kind_is_maturin_and_old_jobs_are_kept() {
    let t = workflow();
    assert!(t.contains("package-kind:"));
    assert!(t.contains("default: maturin"));
    for j in ["native", "musl", "emulated"] {
        let b = job(&t, j);
        assert!(
            b.contains("inputs.package-kind != 'ctypes'"),
            "{j} not gated"
        );
        assert!(b.contains("PyO3/maturin-action@"), "{j} lost maturin");
    }
    for old in [
        "python-package",
        "c-library-package",
        "replay-package",
        "replay-results-variable",
        "library-stem",
    ] {
        assert!(
            t.contains(&format!("      {old}:\n")),
            "input {old} missing"
        );
    }
    // The new inputs are optional, so a caller without them still works.
    for new in ["package-kind", "test-command", "c-library-dir"] {
        let i = t.find(&format!("      {new}:\n")).expect("new input");
        assert!(
            t[i..]
                .lines()
                .take(4)
                .any(|l| l.contains("required: false")),
            "{new}"
        );
    }
}

#[test]
fn ctypes_kind_builds_c_library_first_without_maturin() {
    let t = workflow();
    let b = job(&t, "ctypes");
    assert!(b.contains("inputs.package-kind == 'ctypes'"));
    assert!(!b.contains("maturin"));
    let lib = b.find("cargo build").expect("cargo build");
    let wheel = b.find("python -m build").expect("python -m build");
    let install = b
        .find("pip install --no-deps --no-index wheelhouse")
        .expect("clean install");
    let test = b.find("eval \"$TEST_COMMAND\"").expect("test command");
    assert!(lib < wheel && wheel < install && install < test);
    assert!(b.contains("python -m venv wheel-venv"));
    assert!(b.contains("wheel tags --platform-tag"));
    for p in [
        "manylinux-x86_64",
        "manylinux-aarch64",
        "macos-x86_64",
        "macos-arm64",
        "windows-x86_64",
        "windows-arm64",
    ] {
        assert!(b.contains(&format!("platform: {p},")), "platform {p}");
    }
    // Same platform matrix as the maturin native job.
    let n = job(&t, "native");
    for os in [
        "ubuntu-24.04,",
        "ubuntu-24.04-arm,",
        "macos-15-intel,",
        "macos-15,",
        "windows-2022,",
        "windows-11-arm,",
    ] {
        assert!(
            n.contains(&format!("os: {os}")) && b.contains(&format!("os: {os}")),
            "{os}"
        );
    }
}

#[test]
fn actions_are_pinned_and_nothing_publishes() {
    let t = workflow();
    for l in t
        .lines()
        .filter(|l| l.trim_start().trim_start_matches("- ").starts_with("uses:"))
    {
        let r = l.split('@').nth(1).expect("ref");
        let sha: String = r.chars().take_while(|c| c.is_ascii_hexdigit()).collect();
        assert_eq!(sha.len(), 40, "not pinned: {l}");
    }
    assert!(!t.contains("secrets."));
    assert!(!t.contains("pypi-publish"));
    assert!(!t.contains("id-token"));
    assert!(!t.contains("twine"));
    assert!(t.contains("permissions:\n  contents: read"));
}
