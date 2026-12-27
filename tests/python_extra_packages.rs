//! Given the wheel workflows, when the test reads them, then they have the sdist job and the
//! free-threaded job, the Pyodide reason is recorded, the publish job keeps its name, environment and
//! permissions, and python/README.md has the table of platforms.

use std::fs;

fn read(path: &str) -> String {
    fs::read_to_string(format!("{}/{path}", env!("CARGO_MANIFEST_DIR"))).expect(path)
}

/// Text of one job: from its header line to the next job header or the end.
fn job(text: &str, name: &str) -> String {
    let head = format!("\n  {name}:\n");
    let start = text.find(&head).unwrap_or_else(|| panic!("job {name}")) + head.len();
    let rest = &text[start..];
    let end = rest
        .find("\n  ")
        .and_then(|_| {
            rest.lines()
                .scan(0usize, |pos, l| {
                    let here = *pos;
                    *pos += l.len() + 1;
                    Some((here, l))
                })
                .find(|(_, l)| {
                    l.starts_with("  ") && !l.starts_with("   ") && l.trim_end().ends_with(':')
                })
                .map(|(p, _)| p)
        })
        .unwrap_or(rest.len());
    rest[..end].to_string()
}

#[test]
fn both_workflows_have_sdist_and_free_threaded_jobs() {
    for file in [
        ".github/workflows/wheels.yml",
        ".github/workflows/platform-wheels.yml",
    ] {
        let t = read(file);
        let s = job(&t, "sdist");
        assert!(s.contains("tools/python/build_sdist.sh"), "{file}");
        assert!(
            !s.contains("maturin sdist"),
            "{file}: runs maturin sdist directly"
        );
        assert!(s.contains("pytest"), "{file} replay");
        let f = job(&t, "freethreaded");
        for needle in [
            "3.13t",
            "3.14t",
            "--features free-threaded",
            "test_threads_four",
        ] {
            assert!(f.contains(needle), "{file}: {needle}");
        }
        for os in ["ubuntu-", "macos-", "windows-"] {
            assert!(f.contains(os), "{file}: {os}");
        }
    }
    let w = read(".github/workflows/wheels.yml");
    let f = job(&w, "freethreaded");
    assert!(
        f.contains("workflow_dispatch") && f.contains(".0.0"),
        "full matrix only on demand"
    );
}

/// Given the sdist job, when a command runs after `cd sdist-run`, then each call of
/// `sdist-venv/bin/python` uses the `../` path, because the venv is one folder above.
#[test]
fn sdist_commands_after_cd_use_parent_venv_path() {
    for file in [
        ".github/workflows/wheels.yml",
        ".github/workflows/platform-wheels.yml",
    ] {
        let t = read(file);
        let s = job(&t, "sdist");
        let after = s
            .split_once("cd sdist-run")
            .unwrap_or_else(|| panic!("{file}: no cd sdist-run"))
            .1;
        let mut seen = 0;
        for (i, _) in after.match_indices("sdist-venv/bin/python") {
            seen += 1;
            assert!(
                after[..i].ends_with("../"),
                "{file}: sdist-venv/bin/python after cd sdist-run without ../"
            );
        }
        assert!(
            seen >= 2,
            "{file}: expected at least two venv calls, got {seen}"
        );
    }
}

#[test]
fn publish_job_is_unchanged() {
    let w = read(".github/workflows/wheels.yml");
    let p = job(&w, "publish");
    for needle in [
        "name: publish pyrmathbeams to PyPI",
        "needs: [wheels]",
        "name: pypi",
        "url: https://pypi.org/p/pyrmathbeams",
        "id-token: write",
        "contents: read",
        "pattern: wheels-*",
    ] {
        assert!(p.contains(needle), "{needle}");
    }
    // The new jobs upload under another name, so the publish job never picks them up.
    assert!(!job(&w, "sdist").contains("name: wheels-"));
    assert!(!job(&w, "freethreaded").contains("name: wheels-"));
}

#[test]
fn pyodide_is_recorded_and_readme_has_the_table() {
    let n = read("docs/python-notes.md");
    assert!(n.contains("Pyodide is left out. Reason:"));
    let r = read("python/README.md");
    assert!(r.contains("| Platform | Package | State |"));
    for row in ["Free-threaded Python", "Pyodide", "source package"] {
        assert!(r.contains(row), "{row}");
    }
}

#[test]
fn free_threaded_declaration_is_behind_a_feature() {
    let lib = read("python/pyo3/src/lib.rs");
    assert!(lib.contains("gil_used = false"));
    assert!(lib.contains("feature = \"free-threaded\""));
    let c = read("python/pyo3/Cargo.toml");
    assert!(c.contains("default = [\"abi3\"]"));
}
