//! Given every package file of the repository, when the tests run, then each file states one version.

use std::fs;

/// Return the text between `after` and the next `end` character in the first line that starts with `prefix`.
fn value(path: &str, prefix: &str, after: &str, end: char) -> String {
    let text = fs::read_to_string(path).unwrap_or_default();
    for line in text.lines() {
        if line.trim_start().starts_with(prefix) {
            if let Some(start) = line.find(after) {
                let rest = &line[start + after.len()..];
                return rest.split(end).next().unwrap_or("").to_string();
            }
        }
    }
    format!("<no version in {path}>")
}

#[test]
fn every_package_file_has_one_version() {
    let expected = env!("CARGO_PKG_VERSION");
    let found: Vec<(&str, String)> = vec![
        (
            "capi/Cargo.toml",
            value("capi/Cargo.toml", "version", "\"", '"'),
        ),
        (
            "wasm/Cargo.toml",
            value("wasm/Cargo.toml", "version", "\"", '"'),
        ),
        (
            "python/pyo3/Cargo.toml",
            value("python/pyo3/Cargo.toml", "version", "\"", '"'),
        ),
        (
            "python/pyproject.toml",
            value("python/pyproject.toml", "version", "\"", '"'),
        ),
        (
            "wasm/js/package.json",
            value("wasm/js/package.json", "\"version\"", ": \"", '"'),
        ),
        (
            "excel/package.json",
            value("excel/package.json", "\"version\"", ": \"", '"'),
        ),
        (
            "excel/manifest.xml",
            value("excel/manifest.xml", "<Version>", ">", '<')
                .strip_suffix(".0")
                .unwrap_or("")
                .to_string(),
        ),
        (
            "go/beams.go",
            value("go/beams.go", "const Version", "= \"", '"'),
        ),
        (
            "perl/lib/Math/RiceMath/Beams.pm",
            value(
                "perl/lib/Math/RiceMath/Beams.pm",
                "our $VERSION",
                "'v",
                '\'',
            ),
        ),
        (
            "matlab/pkg/DESCRIPTION",
            value("matlab/pkg/DESCRIPTION", "Version:", ": ", '\n'),
        ),
        (
            "r/DESCRIPTION",
            value("r/DESCRIPTION", "Version:", ": ", '\n'),
        ),
        (
            "ada/alire.toml",
            value("ada/alire.toml", "version", "\"", '"'),
        ),
        (
            "ada/src/ricemath_beams.ads",
            value("ada/src/ricemath_beams.ads", "Version :", ":= \"", '"'),
        ),
        ("java/pom.xml", value("java/pom.xml", "<version>", ">", '<')),
        (
            "csharp/src/RiceMath.Beams.csproj",
            value("csharp/src/RiceMath.Beams.csproj", "<Version>", ">", '<'),
        ),
        (
            "fortran/fpm.toml",
            value("fortran/fpm.toml", "version", "\"", '"'),
        ),
        (
            "CITATION.cff",
            value("CITATION.cff", "version:", ": ", '\n'),
        ),
    ];
    let bad: Vec<String> = found
        .iter()
        .filter(|(_, v)| v.trim() != expected)
        .map(|(p, v)| format!("{p}: {v:?}, expected {expected}"))
        .collect();
    assert!(bad.is_empty(), "version differs: {bad:?}");
}
