//! Checks that README.md, the crates.io page of the crate, is written for users of the crate.

const README: &str = include_str!("../README.md");

/// Return the byte offset of a heading line, or `None` when the line is absent.
fn heading(name: &str) -> Option<usize> {
    let mut offset = 0;
    for line in README.split_inclusive('\n') {
        if line.trim_end() == name {
            return Some(offset);
        }
        offset += line.len();
    }
    None
}

// Given the README, when its first line is read, then it is the crate name only.
#[test]
fn first_line_is_crate_name() {
    assert_eq!(README.lines().next(), Some("# ricemath-beams"));
}

// Given the README, when the next paragraph is read, then it describes what the crate calculates.
#[test]
fn introduction_describes_the_crate() {
    let intro = README
        .split("\n\n")
        .nth(1)
        .expect("a paragraph after the title");
    assert!(!intro.starts_with('#'));
    assert!(intro.contains("calculates"));
    assert!(intro.contains("deflection"));
}

// Given the README, when its headings are read, then Install, Example and Citations come in order.
#[test]
fn headings_in_order() {
    let install = heading("## Install").expect("## Install");
    let example = heading("## Example").expect("## Example");
    let citations = heading("## Citations and licence").expect("## Citations and licence");
    assert!(install < example && example < citations);
    if let Some(other) = heading("## Other languages") {
        assert!(example < other);
    }
}

// Given the README, when the Install section is read, then it has the cargo add command.
#[test]
fn install_has_cargo_add() {
    let install = heading("## Install").expect("## Install");
    let example = heading("## Example").expect("## Example");
    let section = README.get(install..example).expect("install section");
    assert!(section.contains("cargo add ricemath-beams"));
    assert!(section.contains("ricemath-beams = \"0.1\""));
}

// Given the README, when it is searched, then it has no text about the work on the repository.
#[test]
fn no_factory_text() {
    for banned in [
        "factory-progress",
        "Factory progress",
        "dev-0",
        "Commits main..",
        "owner",
        "Nothing is published",
        "publish = false",
        "path/to/",
        "ready for the",
    ] {
        assert!(!README.contains(banned), "README contains {banned:?}");
    }
}

// Given the README, when Other languages is read, then each language has a header, a status and a link.
#[test]
fn each_language_has_header_status_and_link() {
    let other = heading("## Other languages").expect("## Other languages");
    let mut previous = other;
    for (name, document) in [
        ("### Python", "docs/python.md"),
        ("### C", "docs/c-api.md"),
        ("### WebAssembly and JavaScript", "docs/wasm.md"),
        ("### Go", "docs/go.md"),
        ("### Perl", "docs/perl.md"),
        ("### Excel (Office add-in)", "docs/excel.md"),
        ("### Excel (XLL add-in)", "docs/excel-xll.md"),
        ("### MATLAB and Octave", "docs/matlab.md"),
    ] {
        let start = heading(name).unwrap_or_else(|| panic!("missing {name}"));
        assert!(previous <= start, "{name} out of order");
        previous = start;
        let section = README
            .get(start + name.len()..)
            .and_then(|rest| rest.split("\n#").next())
            .expect("section text");
        assert!(
            section.contains("Status: complete, not yet published.")
                || section.contains("Status: partial."),
            "{name}: no status"
        );
        assert!(
            section.contains(&format!("[{document}]({document})")),
            "{name}: no link"
        );
    }
}
