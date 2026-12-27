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

/// Path, line prefix, text before the version, and the character that ends it.
const FILES: [(&str, &str, &str, char); 17] = [
    ("capi/Cargo.toml", "version", "\"", '"'),
    ("wasm/Cargo.toml", "version", "\"", '"'),
    ("python/pyo3/Cargo.toml", "version", "\"", '"'),
    ("python/pyproject.toml", "version", "\"", '"'),
    ("wasm/js/package.json", "\"version\"", ": \"", '"'),
    ("excel/package.json", "\"version\"", ": \"", '"'),
    ("excel/manifest.xml", "<Version>", ">", '<'),
    ("go/beams.go", "const Version", "= \"", '"'),
    (
        "perl/lib/Math/RiceMath/Beams.pm",
        "our $VERSION",
        "'v",
        '\'',
    ),
    ("matlab/pkg/DESCRIPTION", "Version:", ": ", '\n'),
    ("r/DESCRIPTION", "Version:", ": ", '\n'),
    ("ada/alire.toml", "version", "\"", '"'),
    ("ada/src/ricemath_beams.ads", "Version :", ":= \"", '"'),
    ("java/pom.xml", "<version>", ">", '<'),
    ("csharp/src/RiceMath.Beams.csproj", "<Version>", ">", '<'),
    ("fortran/fpm.toml", "version", "\"", '"'),
    ("CITATION.cff", "version:", ": ", '\n'),
];

#[test]
fn every_package_file_has_one_version() {
    let expected = env!("CARGO_PKG_VERSION");
    let mut bad = Vec::new();
    for (path, prefix, after, end) in FILES {
        // The crates.io package holds only the Rust files: skip a file that is not there.
        if !std::path::Path::new(path).exists() {
            continue;
        }
        let mut found = value(path, prefix, after, end);
        if path == "excel/manifest.xml" {
            found = found.strip_suffix(".0").unwrap_or("").to_string();
        }
        if found.trim() != expected {
            bad.push(format!("{path}: {found:?}, expected {expected}"));
        }
    }
    assert!(bad.is_empty(), "version differs: {bad:?}");
}
