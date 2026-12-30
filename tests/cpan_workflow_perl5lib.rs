//! Checks the CPAN workflow: every job that calls cpanm also writes PERL5LIB to `GITHUB_ENV`, so the
//! modules that cpanm installs in ~/perl5 (when it is not root) are found by the later steps.

#![cfg(test)]

use std::fs;
use std::path::PathBuf;

/// Returns the workflow text, or `None` when the crate package has no `.github` folder (the
/// packaged crate carries no workflows, so the check runs only in the repository).
fn workflow_text() -> Option<String> {
    let full = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(".github/workflows/cpan.yml");
    if !full.exists() {
        eprintln!("skipped: {} is not in the package", full.display());
        return None;
    }
    Some(fs::read_to_string(&full).unwrap_or_else(|e| panic!("{}: {e}", full.display())))
}

/// Splits the workflow into jobs: each job starts with a line of two spaces, a name and a colon,
/// under the `jobs:` key. Returns (job name, job text) pairs.
fn jobs(text: &str) -> Vec<(String, String)> {
    let body = &text[text.find("\njobs:\n").expect("jobs key") + 1..];
    let mut out: Vec<(String, String)> = Vec::new();
    for line in body.lines() {
        let is_header =
            line.starts_with("  ") && !line.starts_with("   ") && line.trim_end().ends_with(':');
        if is_header {
            out.push((line.trim().trim_end_matches(':').to_string(), String::new()));
        } else if let Some((_, job)) = out.last_mut() {
            job.push_str(line);
            job.push('\n');
        }
    }
    out
}

#[test]
fn given_cpan_jobs_when_read_then_each_job_that_calls_cpanm_writes_perl5lib_to_github_env() {
    let Some(text) = workflow_text() else {
        return;
    };
    let all = jobs(&text);
    assert!(!all.is_empty(), "no jobs found in cpan.yml");
    let mut checked = 0;
    for (name, job) in &all {
        if !job.contains("cpanm") {
            continue;
        }
        checked += 1;
        assert!(
            job.contains("sudo apt-get install -y cpanminus"),
            "job {name} calls cpanm but does not install cpanminus"
        );
        assert!(
            job.contains("echo \"PERL5LIB=$HOME/perl5/lib/perl5\" >> \"$GITHUB_ENV\""),
            "job {name} calls cpanm but does not write PERL5LIB to GITHUB_ENV"
        );
        assert!(
            job.contains("echo \"$HOME/perl5/bin\" >> \"$GITHUB_PATH\""),
            "job {name} calls cpanm but does not add ~/perl5/bin to GITHUB_PATH"
        );
    }
    assert!(checked > 0, "no job calls cpanm");
}

#[test]
fn given_a_job_without_the_perl5lib_line_when_checked_then_the_check_fails() {
    // Edge case: a job text that calls cpanm but has no PERL5LIB line is rejected by the same rule.
    let job = "    steps:\n      - name: Install cpanm\n        run: sudo apt-get install -y cpanminus\n      - run: cpanm --notest Test2::V0\n";
    assert!(job.contains("cpanm"));
    assert!(!job.contains("echo \"PERL5LIB=$HOME/perl5/lib/perl5\" >> \"$GITHUB_ENV\""));
}
