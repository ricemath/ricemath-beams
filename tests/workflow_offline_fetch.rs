//! Checks that every workflow job which runs cargo offline, or runs csharp/pack.sh, first runs
//! `cargo fetch` in the same job. A clean runner has no dependencies, so an offline build fails without it.
//! When the .github folder is absent (the unpacked crate file), the check passes with a message.

#![cfg(test)]

use std::fs;
use std::path::PathBuf;

const TRIGGERS: [&str; 2] = ["--offline", "csharp/pack.sh"];

/// Splits the text under `jobs:` into (job name, job body). A job header is a line with two spaces, a name and a colon.
fn jobs(text: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    let mut in_jobs = false;
    for line in text.lines() {
        if line == "jobs:" {
            in_jobs = true;
            continue;
        }
        if !in_jobs {
            continue;
        }
        let is_header = line.len() > 3
            && line.starts_with("  ")
            && !line.starts_with("   ")
            && line.ends_with(':')
            && line[2..line.len() - 1]
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
        if is_header {
            out.push((line[2..line.len() - 1].to_string(), String::new()));
        } else if let Some((_, body)) = out.last_mut() {
            body.push_str(line);
            body.push('\n');
        }
    }
    out
}

/// Ok when the job has no offline cargo call or pack.sh call, or when `cargo fetch` comes before the first one.
fn check_job(name: &str, body: &str) -> Result<(), String> {
    let trigger = body
        .lines()
        .position(|l| TRIGGERS.iter().any(|t| l.contains(t)));
    let Some(trigger) = trigger else {
        return Ok(());
    };
    let fetch = body.lines().position(|l| l.contains("cargo fetch"));
    match fetch {
        Some(f) if f < trigger => Ok(()),
        _ => Err(format!(
            "job {name}: offline cargo call at line {} has no earlier cargo fetch step",
            trigger + 1
        )),
    }
}

fn check_text(text: &str) -> Result<(), String> {
    let errors: Vec<String> = jobs(text)
        .iter()
        .filter_map(|(name, body)| check_job(name, body).err())
        .collect();
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors.join("; "))
    }
}

#[test]
fn given_offline_cargo_job_without_fetch_when_checked_then_it_fails() {
    let text = "name: X\njobs:\n  pack:\n    runs-on: ubuntu-24.04\n    steps:\n      - run: cargo build --offline --locked\n";
    assert!(check_text(text).is_err());
}

#[test]
fn given_offline_cargo_job_with_fetch_before_when_checked_then_it_passes() {
    let text = "name: X\njobs:\n  pack:\n    steps:\n      - run: cargo fetch --locked\n      - run: cargo build --offline --locked\n";
    assert!(check_text(text).is_ok());
}

#[test]
fn given_job_running_pack_script_without_fetch_when_checked_then_it_fails() {
    let text =
        "jobs:\n  package:\n    steps:\n      - run: bash csharp/pack.sh target/csharp/native\n";
    assert!(check_text(text).is_err());
}

#[test]
fn given_workflows_when_checked_then_each_offline_job_fetches_first() {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(".github/workflows");
    if !dir.is_dir() {
        eprintln!(
            "workflow_offline_fetch: .github/workflows is absent (unpacked crate); check skipped"
        );
        return;
    }
    let mut failures = Vec::new();
    for entry in fs::read_dir(&dir).expect("read workflows folder") {
        let path = entry.expect("entry").path();
        if path.extension().and_then(|e| e.to_str()) != Some("yml") {
            continue;
        }
        let text = fs::read_to_string(&path).expect("read workflow");
        if let Err(e) = check_text(&text) {
            failures.push(format!("{}: {e}", path.display()));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
