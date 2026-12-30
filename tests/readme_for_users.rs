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

// Given the README, when its start is read, then the Languages line and a plain description come before Install.
#[test]
fn languages_and_description_before_install() {
    let languages = README.find("**Languages:**").expect("Languages line");
    let install = heading("## Install").expect("## Install");
    let description = README
        .find("A beam is a long, stiff bar")
        .expect("plain description");
    assert!(languages < description && description < install);
    assert!(README.contains(
        "[Kotlin](https://github.com/ricemath/ricemath-beams/blob/main/kotlin/README.md)"
    ));
    assert!(
        README
            .contains("[PHP](https://github.com/ricemath/ricemath-beams/blob/main/php/README.md)")
    );
    assert!(!README.contains("PHP (under construction)"));
    assert!(
        README.contains(
            "[Swift](https://github.com/ricemath/ricemath-beams/blob/main/swift/README.md)"
        )
    );
    assert!(!README.contains("Swift (under construction)"));
    assert!(README.contains(
        "[Visual Basic](https://github.com/ricemath/ricemath-beams/blob/main/vb/README.md)"
    ));
    assert!(!README.contains("Visual Basic (under construction)"));
    assert!(README.contains("This crate calculates the shear force"));
}

// Given the README, when its headings are read, then they come in the planned order.
#[test]
fn headings_in_order() {
    let mut previous = 0;
    for name in [
        "## Install",
        "## Quick start",
        "## Functions",
        "## Errors",
        "## Number types",
        "## Accuracy",
        "## Sources",
        "## Release notes",
        "## Help",
    ] {
        let at = heading(name).unwrap_or_else(|| panic!("missing {name}"));
        assert!(previous < at, "{name} out of order");
        previous = at;
    }
    assert!(heading("## Other languages").is_none());
}

// Given the README, when the Install section is read, then it has the cargo add command.
#[test]
fn install_has_cargo_add() {
    let install = heading("## Install").expect("## Install");
    let quick = heading("## Quick start").expect("## Quick start");
    let section = README.get(install..quick).expect("install section");
    assert!(section.contains("cargo add ricemath-beams"));
    assert!(section.contains("ricemath-beams = \"0.1\""));
    assert!(section.contains("use ricemath_beams::"));
}

// Given the README, when the Functions part is read, then each function has all seven parts.
#[test]
fn each_function_section_is_complete() {
    let start = heading("## Functions").expect("## Functions");
    let end = heading("## Errors").expect("## Errors");
    let body = README.get(start..end).expect("functions part");
    let mut count = 0;
    for section in body.split("\n### `").skip(1) {
        count += 1;
        let name = section.split('`').next().unwrap_or("");
        for part in [
            "- **In plain words:**",
            "- **Call:**",
            "- **Inputs:**",
            "- **Result:**",
            "- **Errors:**",
            "- **Example:**",
            "- **Method:**",
        ] {
            assert!(section.contains(part), "{name}: missing {part}");
        }
    }
    assert!(count >= 30, "only {count} function sections");
}

// Given the README, when the end is read, then it has dated release notes and the footer.
#[test]
fn release_notes_and_footer() {
    assert!(README.contains("### 0.1.1 (2026-12-08)"));
    assert!(README.contains("### 0.1.0 (2026-12-07)"));
    assert!(README.contains("https://justanyone.com"));
    assert!(README.contains("Copyright (c) 2026"));
    assert!(README.contains("MIT licence"));
    assert!(README.trim_end().ends_with("<!-- user-page -->"));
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
