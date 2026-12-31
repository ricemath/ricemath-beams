//! Checks the workflows: each used `$LIB_` name is defined, each job that calls `pytest` or `cpanm`
//! installs it in an earlier step, and each job with `javac`, `java` or `mvn` has the setup-java step.
//! The packaged crate has no `.github` folder: then the checks print a message and pass.

#![cfg(test)]

use std::fs;
use std::path::PathBuf;

fn workflows() -> Option<Vec<(String, String)>> {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(".github/workflows");
    if !dir.is_dir() {
        eprintln!("skipped: {} is not in the package", dir.display());
        return None;
    }
    let mut out = Vec::new();
    for entry in fs::read_dir(&dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display())) {
        let path = entry.expect("entry").path();
        let name = path
            .file_name()
            .expect("name")
            .to_string_lossy()
            .to_string();
        if path
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("yml"))
        {
            let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("{name}: {e}"));
            out.push((name, text));
        }
    }
    assert!(!out.is_empty(), "no workflow files found");
    Some(out)
}

/// Splits a workflow into (job name, job text); a job header is a two-space key under `jobs:`.
fn jobs(text: &str) -> Vec<(String, String)> {
    let Some(at) = text.find("\njobs:\n") else {
        return Vec::new();
    };
    let mut out: Vec<(String, String)> = Vec::new();
    for line in text[at + 1..].lines() {
        let header =
            line.starts_with("  ") && !line.starts_with("   ") && line.trim_end().ends_with(':');
        if header {
            out.push((line.trim().trim_end_matches(':').to_string(), String::new()));
        } else if let Some((_, job)) = out.last_mut() {
            job.push_str(line);
            job.push('\n');
        }
    }
    out
}

/// Every `LIB_NAME` token in the text.
fn lib_names(text: &str) -> Vec<String> {
    let mut found = Vec::new();
    let bytes = text.as_bytes();
    let mut i = 0;
    while i + 4 <= bytes.len() {
        let boundary = i == 0 || !(bytes[i - 1].is_ascii_alphanumeric() || bytes[i - 1] == b'_');
        if boundary && text[i..].starts_with("LIB_") {
            let end = text[i..]
                .find(|c: char| !(c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_'))
                .map_or(text.len(), |n| i + n);
            found.push(text[i..end].to_string());
            i = end;
        } else {
            i += 1;
        }
    }
    found
}

/// Names that the text defines: a line `  LIB_X: value` or `LIB_X=value`.
fn defined(text: &str, name: &str) -> bool {
    text.lines().any(|l| {
        let t = l.trim_start();
        t.strip_prefix(name)
            .is_some_and(|rest| rest.starts_with(':') || rest.starts_with('='))
    })
}

/// Names that are used, from one workflow text, but not defined in it. Public to the tests below.
fn undefined_lib_names(text: &str) -> Vec<String> {
    let mut missing: Vec<String> = lib_names(text)
        .into_iter()
        .filter(|n| !defined(text, n))
        .collect();
    missing.sort();
    missing.dedup();
    missing
}

fn has_command(job: &str, word: &str) -> bool {
    job.lines().any(|l| {
        let t = l.trim_start();
        !t.starts_with('#')
            && t.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '-' || c == '.'))
                .any(|w| w == word)
            && !t.contains(&format!("{word}-"))
    })
}

#[test]
fn given_a_workflow_with_an_undefined_lib_name_when_the_check_runs_then_it_names_it() {
    let text = "env:\n  LIB_A: a\njobs:\n  j:\n    steps:\n      - run: echo \"$LIB_A $LIB_B\"\n";
    assert_eq!(undefined_lib_names(text), vec!["LIB_B".to_string()]);
}

#[test]
fn given_the_workflows_when_read_then_each_used_lib_name_is_defined() {
    let Some(all) = workflows() else { return };
    for (name, text) in &all {
        let missing = undefined_lib_names(text);
        assert!(missing.is_empty(), "{name}: undefined {missing:?}");
    }
}

#[test]
fn given_the_workflows_when_read_then_each_job_installs_the_test_programs_it_calls() {
    let Some(all) = workflows() else { return };
    for (file, text) in &all {
        for (job, body) in jobs(text) {
            if body.contains("pytest") {
                assert!(
                    body.contains("pip install")
                        && body.contains("pytest")
                        && body
                            .lines()
                            .any(|l| l.contains("install") && l.contains("pytest")),
                    "{file} job {job} calls pytest but installs nothing"
                );
            }
            if has_command(&body, "cpanm") {
                assert!(
                    body.contains("cpanminus")
                        && body.contains("PERL5LIB=")
                        && body.contains("GITHUB_ENV"),
                    "{file} job {job} calls cpanm without install or PERL5LIB in GITHUB_ENV"
                );
            }
        }
    }
}

#[test]
fn given_the_workflows_when_read_then_each_java_job_has_setup_java_before_first_use() {
    let Some(all) = workflows() else { return };
    let setup = "actions/setup-java@";
    for (file, text) in &all {
        assert!(!text.contains("JAVA_HOME_"), "{file}: names a machine Java");
        for (job, body) in jobs(text) {
            let first = ["javac", "java", "mvn"]
                .iter()
                .filter_map(|w| {
                    body.lines()
                        .scan(0usize, |pos, l| {
                            let at = *pos;
                            *pos += l.len() + 1;
                            Some((at, l))
                        })
                        .find(|(_, l)| has_command(l, w) && !l.contains("name:"))
                        .map(|(at, _)| at)
                })
                .min();
            if let Some(first) = first {
                let s = body.find(setup);
                assert!(
                    s.is_some_and(|s| s < first),
                    "{file} job {job} uses Java before a setup-java step"
                );
            }
        }
    }
}
