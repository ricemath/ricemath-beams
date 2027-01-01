//! The names of the plain public functions: each one is in the pins, in the edge test and in the validation report.
//! A name that is not there needs a line `// not here: NAME: REASON` in the test, or a row in `docs/validation-gaps.tsv`.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

/// The start of each function name of the C header.
const PREFIX: &str = "rm_beams_";
/// Endings of a second form of a function. The plain function has the test.
const FORMS: [&str; 7] = [
    "_u",
    "_propagate",
    "_f32",
    "_batch",
    "_exact",
    "_ratio",
    "_i64",
];

fn read(name: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(name);
    fs::read_to_string(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

fn words(text: &str) -> impl Iterator<Item = &str> {
    text.split(|c: char| !c.is_alphanumeric() && c != '_')
}

/// Read the register parts, including the frame, without requiring joined files.
fn register() -> String {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/bibliography/functions.d");
    fs::read_dir(folder)
        .expect("register folder exists")
        .map(|entry| {
            let path = entry.expect("register entry is readable").path();
            fs::read_to_string(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
        })
        .collect()
}

/// The plain functions of the C header and the register of the sources.
fn plain_functions() -> BTreeSet<String> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("capi/include");
    let header: String = fs::read_dir(folder)
        .expect("C header folder exists")
        .map(|entry| {
            let path = entry.expect("C header entry is readable").path();
            fs::read_to_string(&path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
        })
        .collect();
    let register = register();
    let exports = header
        .split(PREFIX)
        .skip(1)
        .filter_map(|rest| rest.split_once('(').map(|(name, _)| name));
    let entries = register
        .lines()
        .filter_map(|line| Some(line.strip_prefix('[')?.strip_suffix(']')?.trim_matches('"')));
    let all: BTreeSet<&str> = exports
        .chain(entries)
        .map(|name| name.rsplit("::").next().unwrap_or(name))
        .filter(|name| words(name).count() == 1)
        .collect();
    let second = |name: &str| {
        FORMS.iter().any(|form| {
            name.strip_suffix(form)
                .is_some_and(|base| all.contains(base))
        })
    };
    all.iter()
        .filter(|name| !second(name))
        .map(ToString::to_string)
        .collect()
}

fn missing(text: &str) -> Vec<String> {
    let there: BTreeSet<&str> = words(text).collect();
    plain_functions()
        .into_iter()
        .filter(|name| !there.contains(name.as_str()))
        .collect()
}

#[test]
fn each_function_has_a_pin_an_edge_test_and_a_place_in_the_report() {
    if !repository_sources_present() {
        return;
    }
    let lost = report_missing(
        &plain_functions(),
        &read("docs/validation-report.json"),
        &read("docs/validation-gaps.tsv"),
    )
    .expect("each report gap has a written reason");
    assert!(lost.is_empty(), "the validation report lacks {lost:?}");
    for (what, text) in [
        (
            "tests/plain_api_unchanged.rs",
            read("tests/plain_api_unchanged.rs"),
        ),
        ("tests/edge_inputs.rs", read("tests/edge_inputs.rs")),
    ] {
        let lost = missing(&text);
        assert!(lost.is_empty(), "{what} lacks {lost:?}");
    }
}

#[test]
fn a_function_that_is_absent_is_named() {
    if !repository_sources_present() {
        return;
    }
    let all = plain_functions();
    let Some(first) = all.first() else {
        return;
    };
    let rest: Vec<String> = all.iter().skip(1).cloned().collect();
    assert_eq!(missing(&rest.join(" ")), core::slice::from_ref(first));
}

#[test]
fn report_coverage_requires_a_key_or_a_written_reason() {
    let functions = BTreeSet::from([String::from("missing")]);
    assert!(
        report_missing(
            &functions,
            "{\n  \"other\":{}\n}",
            "other\tmentions missing\n"
        )
        .is_ok_and(|lost| lost == ["missing"])
    );
    for gaps in ["missing\t   \n", "missing\n", "\tno function name\n"] {
        assert!(report_missing(&functions, "{}", gaps).is_err());
    }
    assert!(
        report_missing(&functions, "{\n  \"missing\":{}\n}", "").is_ok_and(|lost| lost.is_empty())
    );
    assert!(
        report_missing(&functions, "{}", "missing\tnot a numerical calculation\n")
            .is_ok_and(|lost| lost.is_empty())
    );
}

// The crate package omits these folders. An existing folder with missing files must fail.
fn repository_sources_present() -> bool {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("docs").is_dir() && !root.join("capi").is_dir() {
        eprintln!("docs and capi absent from unpacked crate; skipping repository API coverage");
        return false;
    }
    assert!(
        root.join("docs/bibliography/functions.d/_frame.toml")
            .is_file()
    );
    assert!(root.join("capi/include").is_dir());
    true
}

// The generated report writes one top-level function key per line, indented by two spaces.
fn report_missing(
    functions: &BTreeSet<String>,
    report: &str,
    gaps: &str,
) -> Result<Vec<String>, String> {
    let mut covered: BTreeSet<&str> = report
        .lines()
        .filter_map(|line| {
            line.strip_prefix("  \"")?
                .split_once("\":")
                .map(|(key, _)| key)
        })
        .collect();
    for line in gaps
        .lines()
        .filter(|line| !line.starts_with('#') && !line.trim().is_empty())
    {
        let (name, reason) = line
            .split_once('\t')
            .ok_or_else(|| format!("gap needs a reason: {line}"))?;
        if name.trim().is_empty() || reason.trim().is_empty() {
            return Err(format!("gap needs a name and reason: {line}"));
        }
        covered.insert(name);
    }
    Ok(functions
        .iter()
        .filter(|name| !covered.contains(name.as_str()))
        .cloned()
        .collect())
}

#[test]
fn readme_says_results_are_calculations_not_advice() {
    let text = read("README.md");
    assert!(text.contains("A result is a calculation and not professional advice; a qualified person must check it before use."));
}

#[test]
fn unquoted_register_entries_are_public_functions() {
    if !repository_sources_present() {
        return;
    }
    let functions = plain_functions();
    assert!(functions.contains("batch_kernel"));
    assert!(functions.contains("influence_moment"));
}
