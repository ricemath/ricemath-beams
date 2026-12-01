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
fn readme_sections_and_root_functions() -> Result<(), &'static str> {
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
        let (_, after) = rest
            .split_once(heading)
            .ok_or("required section in order")?;
        rest = after;
    }
    let root = include_str!("../src/lib.rs");
    for export in root.split("pub use ").skip(1) {
        let statement = export.split(';').next().ok_or("export statement")?;
        let (_, names) = statement.split_once("::").ok_or("export module")?;
        for name in names.split(|c: char| !c.is_alphanumeric() && c != '_') {
            if name.starts_with(char::is_lowercase) {
                assert!(readme.contains(&format!("| `{name}` |")), "missing {name}");
            }
        }
    }
    Ok(())
}

// Given a Rust block in the README, when tests run, then its exact body is replayed above.
#[test]
fn readme_rust_blocks_are_replayed() -> Result<(), &'static str> {
    let readme = include_str!("../README.md");
    let source = include_str!("doc_examples.rs");
    let mut count = 0;
    for block in readme.split("```rust\n").skip(1) {
        count += 1;
        let body = block.split("```").next().ok_or("closed Rust block")?;
        let mut indented = String::new();
        for line in body.lines() {
            indented.push_str("    ");
            indented.push_str(line);
            indented.push('\n');
        }
        assert!(
            source.contains(&indented),
            "README block must match executable test"
        );
    }
    assert_eq!(count, 1);
    Ok(())
}

// Given package metadata, when inspected, then descriptions and search terms meet the packet limits.
#[test]
fn package_and_repository_metadata_limits() -> Result<(), &'static str> {
    fn field<'a>(text: &'a str, key: &str) -> Result<&'a str, &'static str> {
        text.split_once(&format!("{key} = "))
            .map(|(_, rest)| rest)
            .ok_or("missing metadata field")
    }
    fn scalar(text: &str) -> Result<&str, &'static str> {
        text.strip_prefix('"')
            .and_then(|rest| rest.split_once('"'))
            .map(|(value, _)| value)
            .ok_or("quoted string required")
    }
    fn array(text: &str) -> Result<Vec<&str>, &'static str> {
        let (_, rest) = text.split_once('[').ok_or("array required")?;
        let (body, _) = rest.split_once(']').ok_or("closed array required")?;
        Ok(body
            .split(',')
            .filter_map(|s| s.trim().strip_prefix('"')?.strip_suffix('"'))
            .collect())
    }
    let package = include_str!("../Cargo.toml");
    let repository = include_str!("../docs/metadata.toml");
    for (text, limit) in [(package, 200), (repository, 350)] {
        let description = scalar(field(text, "description")?)?;
        assert!(!description.is_empty() && description.chars().count() <= limit);
    }
    for (text, key, limit) in [(package, "keywords", 5), (repository, "topics", 20)] {
        let terms = array(field(text, key)?)?;
        assert!(!terms.is_empty() && terms.len() <= limit);
        for term in terms {
            assert!(
                term.bytes()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-')
            );
        }
    }
    let categories = array(field(package, "categories")?)?;
    assert!(
        categories
            .iter()
            .all(|c| ["mathematics", "science", "no-std"].contains(c))
    );
    let phrases = array(field(repository, "search_phrases")?)?;
    assert!((10..=20).contains(&phrases.len()));
    Ok(())
}

// Given the first four README topics, when read, then each guide has sections and executable blocks.
#[test]
fn first_four_guides_have_sections_and_replayed_blocks() -> Result<(), Box<dyn core::error::Error>>
{
    let source = include_str!("doc_examples.rs");
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    for name in [
        "simply-supported-beam-deflection",
        "cantilever-beam-deflection",
        "fixed-and-propped-beam-deflection",
        "overhanging-beam-deflection",
    ] {
        let path = format!("docs/guide/{name}.md");
        assert!(include_str!("../README.md").contains(&path));
        let page = std::fs::read_to_string(root.join(path))?;
        assert!(page.lines().count() <= 70);
        for heading in [
            "## Compute",
            "## Inputs",
            "## Handle errors",
            "## Accuracy",
            "## Pitfalls",
            "## Related",
        ] {
            assert!(page.contains(heading), "{name}: missing {heading}");
        }
        let mut count = 0;
        for block in page.split("```rust\n").skip(1) {
            count += 1;
            let body = block.split_once("```").ok_or("closed Rust block")?.0;
            let mut indented = String::new();
            for line in body.lines() {
                indented.push_str("    ");
                indented.push_str(line);
                indented.push('\n');
            }
            assert!(
                source.contains(&indented),
                "{name}: block must match executable test"
            );
        }
        assert_eq!(count, 1, "{name}: complete example required");
    }
    Ok(())
}

// Given valid beam inputs, when the guide runs, then results and edge checks succeed.
#[test]
fn simply_supported_beam_deflection_block_1() -> Result<(), ricemath_beams::Error> {
    fn main() -> Result<(), ricemath_beams::Error> {
        use ricemath_beams::{Beam, ClosedFormExtremes, SimpleUniform};
        let beam = SimpleUniform::new(6.0_f64, 10.0)?; // span m, w kN/m
        let (e, i) = (210.0e6, 8.0e-5); // E kN/m², I m⁴
        let reactions = beam.reactions()?;
        let response = beam.at(3.0, e, i)?; // x m from left support
        println!("Reactions (kN, kN·m): {reactions:?}");
        println!("Response (kN, kN·m, rad, m): {response:?}");
        println!(
            "Extremes (kN·m, m; positions m): {:?}",
            beam.extremes(e, i)?
        );
        assert!(response.deflection < 0.0); // downward
        assert_eq!(beam.at(0.0, e, i)?.deflection, 0.0);
        assert!(beam.at(-1.0, e, i).is_err());
        Ok(())
    }
    main()
}

// Given valid beam inputs, when the guide runs, then results and edge checks succeed.
#[test]
fn cantilever_beam_deflection_block_1() -> Result<(), ricemath_beams::Error> {
    fn main() -> Result<(), ricemath_beams::Error> {
        use ricemath_beams::{Beam, CantileverUniform, ClosedFormExtremes};
        let beam = CantileverUniform::new(6.0_f64, 10.0)?; // length m, w kN/m
        let (e, i) = (210.0e6, 8.0e-5); // E kN/m², I m⁴
        let reactions = beam.reactions()?;
        let response = beam.at(beam.length(), e, i)?;
        println!("Reactions (kN, kN·m): {reactions:?}");
        println!("Tip response (kN, kN·m, rad, m): {response:?}");
        println!(
            "Extremes (kN·m, m; positions m): {:?}",
            beam.extremes(e, i)?
        );
        assert!(response.deflection < 0.0);
        assert_eq!(beam.at(0.0, e, i)?.slope, 0.0);
        assert!(beam.at(0.0, 0.0, i).is_err());
        Ok(())
    }
    main()
}

// Given valid beam inputs, when the guide runs, then results and edge checks succeed.
#[test]
fn fixed_and_propped_beam_deflection_block_1() -> Result<(), ricemath_beams::Error> {
    fn main() -> Result<(), ricemath_beams::Error> {
        use ricemath_beams::{Beam, FixedUniform, ProppedUniform};
        let fixed = FixedUniform::new(6.0_f64, 10.0)?; // span m, w kN/m
        let propped = ProppedUniform::new(6.0_f64, 10.0)?;
        let (e, i) = (210.0e6, 8.0e-5); // E kN/m², I m⁴
        println!("Fixed reactions (kN, kN·m): {:?}", fixed.reactions()?);
        println!("Propped reactions (kN, kN·m): {:?}", propped.reactions()?);
        println!(
            "Fixed at 3 m (kN, kN·m, rad, m): {:?}",
            fixed.at(3.0, e, i)?
        );
        println!(
            "Propped at 3 m (kN, kN·m, rad, m): {:?}",
            propped.at(3.0, e, i)?
        );
        assert!(fixed.at(3.0, e, i)?.deflection < 0.0);
        assert!(propped.at(3.0, e, i)?.deflection < 0.0);
        assert_eq!(fixed.at(0.0, e, i)?.slope, 0.0);
        assert_eq!(propped.at(propped.length(), e, i)?.deflection, 0.0);
        assert!(FixedUniform::new(0.0_f64, 10.0).is_err());
        Ok(())
    }
    main()
}

// Given valid beam inputs, when the guide runs, then results and edge checks succeed.
#[test]
fn overhanging_beam_deflection_block_1() -> Result<(), ricemath_beams::Error> {
    fn main() -> Result<(), ricemath_beams::Error> {
        use ricemath_beams::{Beam, ClosedFormExtremes, OverhangPoint};
        let beam = OverhangPoint::new(6.0_f64, 2.0, 3.0)?; // span m, overhang m, p kN
        let (e, i) = (210.0e6, 8.0e-5); // E kN/m², I m⁴
        let reactions = beam.reactions()?;
        let response = beam.at(beam.length(), e, i)?;
        println!("Reactions (kN, kN·m): {reactions:?}");
        println!("Tip response (kN, kN·m, rad, m): {response:?}");
        println!(
            "Extremes (kN·m, m; positions m): {:?}",
            beam.extremes(e, i)?
        );
        assert!(reactions.force_a < 0.0); // downward reaction
        assert!(response.deflection < 0.0);
        assert_eq!(beam.at(6.0, e, i)?.deflection, 0.0);
        assert!(OverhangPoint::new(6.0_f64, 0.0, 3.0).is_err());
        Ok(())
    }
    main()
}
