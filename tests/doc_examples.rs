//! Executable README examples and documentation acceptance checks.

#[test]
fn readme_quick_start_block_1() -> Result<(), ricemath_beams::Error> {
    use ricemath_beams::{Beam, ClosedFormExtremes, SimpleUniform};
    // Lengths in m, forces in kN: w in kN/m, E in kN/m², I in m⁴.
    let beam = SimpleUniform::new(6.0_f64, 10.0)?;
    let reactions = beam.reactions()?;
    assert_eq!((reactions.force_a, reactions.force_b), (30.0, 30.0));
    let response = beam.at(3.0, 210.0e6, 8.0e-5)?;
    assert_eq!(response.moment, 45.0); // kN·m, sagging
    assert!(response.deflection < 0.0); // m, downward
    let extremes = beam.extremes(210.0e6, 8.0e-5)?;
    assert_eq!(extremes.moment.x, 3.0); // m from the left support
    Ok(())
}

// Given the README, when its sections and root exports are inspected, then each is indexed in order.
#[test]
fn readme_sections_and_root_functions() {
    let readme = include_str!("../README.md");
    let mut rest = readme;
    for heading in [
        "# ricemath-beams",
        "## What you can compute",
        "## Install",
        "## Function index",
        "## Errors and input rules",
        "## Accuracy and validation",
        "## Other languages",
        "## Citations",
    ] {
        let (_, after) = rest.split_once(heading).expect("required section in order");
        rest = after;
    }
    let root = include_str!("../src/lib.rs");
    for export in root.split("pub use ").skip(1) {
        let statement = export.split(';').next().expect("export statement");
        let (_, names) = statement.split_once("::").expect("export module");
        for name in names.split(|c: char| !c.is_alphanumeric() && c != '_') {
            if name.starts_with(char::is_lowercase) {
                assert!(readme.contains(&format!("| `{name}` |")), "missing {name}");
            }
        }
    }
}

// Given a Rust block in the README, when tests run, then its exact body is replayed above.
#[test]
fn readme_rust_blocks_are_replayed() {
    let readme = include_str!("../README.md");
    let source = include_str!("doc_examples.rs");
    let mut count = 0;
    for block in readme.split("```rust\n").skip(1) {
        count += 1;
        let body = block.split("```").next().expect("closed Rust block");
        let indented = body
            .lines()
            .map(|line| format!("    {line}\n"))
            .collect::<String>();
        assert!(
            source.contains(&indented),
            "README block must match executable test"
        );
    }
    assert_eq!(count, 1);
}
