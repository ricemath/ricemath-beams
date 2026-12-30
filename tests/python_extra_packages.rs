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

/// Lines of each `before-script-linux` block. Those lines run inside the build container.
fn before_script_blocks(text: &str) -> Vec<String> {
    let lines: Vec<&str> = text.lines().collect();
    let mut blocks = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        let line = lines[i];
        if line.trim_start().starts_with("before-script-linux:") {
            let indent = line.len() - line.trim_start().len();
            let mut body = String::new();
            i += 1;
            while i < lines.len() {
                let next = lines[i];
                let next_indent = next.len() - next.trim_start().len();
                if !next.trim().is_empty() && next_indent <= indent {
                    break;
                }
                body.push_str(next);
                body.push('\n');
                i += 1;
            }
            blocks.push(body);
            continue;
        }
        i += 1;
    }
    blocks
}

#[test]
fn platform_wheels_has_sdist_and_free_threaded_jobs() {
    let file = ".github/workflows/platform-wheels.yml";
    let t = read(file);
    let s = job(&t, "sdist");
    assert!(s.contains("tools/python/build_sdist.sh"), "{file}");
    assert!(
        !s.contains("maturin sdist"),
        "{file}: runs maturin sdist directly"
    );
    assert!(s.contains("pytest"), "{file} replay");
    let f = job(&t, "freethreaded");
    assert!(!f.contains("3.13t"), "{file}: 3.13t is not built");
    for needle in ["3.14t", "--features free-threaded", "test_threads_four"] {
        assert!(f.contains(needle), "{file}: {needle}");
    }
    for os in ["ubuntu-", "macos-", "windows-"] {
        assert!(f.contains(os), "{file}: {os}");
    }
    let w = read(".github/workflows/wheels.yml");
    assert!(
        !w.contains("\n  sdist:\n") && !w.contains("\n  freethreaded:\n"),
        "sdist and freethreaded stay in platform-wheels.yml"
    );
}

#[test]
fn before_script_linux_uses_workflow_expressions() {
    let t = read(".github/workflows/platform-wheels.yml");
    let blocks = before_script_blocks(&t);
    assert_eq!(blocks.len(), 3, "native, musl and emulated");
    for (i, block) in blocks.iter().enumerate() {
        for name in [
            "$C_LIBRARY_PACKAGE",
            "${C_LIBRARY_PACKAGE}",
            "$PYTHON_PACKAGE",
            "${PYTHON_PACKAGE}",
            "$LIBRARY_STEM",
            "${LIBRARY_STEM}",
            "$RUST_TARGET",
            "${RUST_TARGET}",
        ] {
            assert!(!block.contains(name), "block {i} uses {name}");
        }
        for expr in [
            "${{ inputs.c-library-package }}",
            "${{ inputs.python-package }}",
            "${{ inputs.library-stem }}",
            "${{ matrix.target }}",
        ] {
            assert!(block.contains(expr), "block {i} lacks {expr}");
        }
    }
    assert!(
        blocks[1].contains("RUSTFLAGS=\"-C target-feature=-crt-static\" cargo build"),
        "musl C library build"
    );
}

/// Given the sdist job, when a command runs after `cd sdist-run`, then each call of
/// `sdist-venv/bin/python` uses the `../` path, because the venv is one folder above.
#[test]
fn sdist_commands_after_cd_use_parent_venv_path() {
    for file in [".github/workflows/platform-wheels.yml"] {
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
fn publish_job_needs_the_platform_call_and_uploads_every_package() {
    let w = read(".github/workflows/wheels.yml");
    assert!(w.contains("uses: ./.github/workflows/platform-wheels.yml"));
    let call = job(&w, "wheels");
    for needle in [
        "python-package: pyrmathbeams",
        "c-library-package: ricemath-beams-capi",
        "replay-package: ricemath-beams-wasm",
        "replay-results-variable: RICEMATH_BEAMS_RESULTS",
        "library-stem: ricemath_beams_capi",
    ] {
        assert!(call.contains(needle), "{needle}");
    }
    let p = job(&w, "publish");
    for needle in [
        "name: publish pyrmathbeams to PyPI",
        "needs: [wheels, pyodide]",
        "name: pypi",
        "url: https://pypi.org/p/pyrmathbeams",
        "id-token: write",
        "contents: read",
        "pattern: wheels-*",
        "pattern: extra-*",
        "startsWith(github.ref, 'refs/tags/py-v')",
    ] {
        assert!(p.contains(needle), "{needle}");
    }
    let shared = read(".github/workflows/platform-wheels.yml");
    assert!(!job(&shared, "sdist").contains("name: wheels-"));
    assert!(!job(&shared, "freethreaded").contains("name: wheels-"));
}

#[test]
fn pyodide_is_recorded_and_readme_has_the_table() {
    let n = read("docs/python-notes.md");
    assert!(!n.contains("Pyodide is left out"));
    assert!(n.contains("cibuildwheel 4.4.0"));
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

/// Given wheels.yml, when the pyodide job is read, then it uses the pinned tools, uploads
/// `wheels-pyodide`, checks 5 MB, and the publish job needs it.
#[test]
fn pyodide_job_is_pinned_and_published() {
    let w = read(".github/workflows/wheels.yml");
    let j = job(&w, "pyodide");
    for needle in [
        "62ecaa994dad20320be4efba7e56e2dd5ff45123",
        "cp314-pyodide_wasm32",
        "name: wheels-pyodide",
        "5242880",
        "1.93.0",
    ] {
        assert!(j.contains(needle), "{needle}");
    }
    assert!(job(&w, "publish").contains("needs: [wheels, pyodide]"));
    let c = read("python/pyproject.toml");
    assert!(c.contains("[tool.cibuildwheel.pyodide]"));
    assert!(c.contains("test_replay.py"));
    assert!(read("python/README.md").contains("micropip.install(\"pyrmathbeams\")"));
}
