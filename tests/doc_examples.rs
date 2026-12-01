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
        for heading in "Compute|Inputs|Handle errors|Accuracy|Pitfalls|Related".split('|') {
            assert!(
                page.contains(&format!("## {heading}")),
                "{name}: missing {heading}"
            );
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
        use ricemath_beams::{Beam, SimpleUniform};
        let beam = SimpleUniform::new(6.0_f64, 10.0)?; // span m, w kN/m
        let (e, i) = (210.0e6, 8.0e-5); // E kN/m², I m⁴
        let reactions = beam.reactions()?;
        let response = beam.at(3.0, e, i)?; // x m from left support
        println!("Reactions (kN, kN·m): {reactions:?}");
        println!("Response (kN, kN·m, rad, m): {response:?}");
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
        use ricemath_beams::{Beam, CantileverUniform};
        let beam = CantileverUniform::new(6.0_f64, 10.0)?; // length m, w kN/m
        let (e, i) = (210.0e6, 8.0e-5); // E kN/m², I m⁴
        let reactions = beam.reactions()?;
        let response = beam.at(beam.length(), e, i)?;
        println!("Reactions (kN, kN·m): {reactions:?}");
        println!("Tip response (kN, kN·m, rad, m): {response:?}");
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
        use ricemath_beams::{Beam, OverhangPoint};
        let beam = OverhangPoint::new(6.0_f64, 2.0, 3.0)?; // span m, overhang m, p kN
        let (e, i) = (210.0e6, 8.0e-5); // E kN/m², I m⁴
        let reactions = beam.reactions()?;
        let response = beam.at(beam.length(), e, i)?;
        println!("Reactions (kN, kN·m): {reactions:?}");
        println!("Tip response (kN, kN·m, rad, m): {response:?}");
        assert!(reactions.force_a < 0.0); // downward reaction
        assert!(response.deflection < 0.0);
        assert_eq!(beam.at(6.0, e, i)?.deflection, 0.0);
        assert!(OverhangPoint::new(6.0_f64, 0.0, 3.0).is_err());
        Ok(())
    }
    main()
}

// Given valid loads, when the superposition guide runs, then reactions and moment add up.
#[test]
fn beam_load_superposition_block_1() -> Result<(), ricemath_beams::Error> {
    fn main() -> Result<(), ricemath_beams::Error> {
        use ricemath_beams::{Beam, Load, LoadedBeam};
        // Lengths in m, forces in kN, w in kN/m.
        let loads = [
            Load::Point {
                a: 2.0_f64,
                p: 12.0,
            },
            Load::Distributed {
                a1: 0.0,
                a2: 6.0,
                w1: 2.0,
                w2: 2.0,
            },
        ];
        let beam = LoadedBeam::simple(6.0, &loads)?;
        let reactions = beam.reactions()?;
        assert!((reactions.force_a - 14.0).abs() < 1e-12);
        assert!((reactions.force_b - 10.0).abs() < 1e-12);
        let response = beam.at(2.0, 210.0e6, 8.0e-5)?;
        assert!((response.moment - 24.0).abs() < 1e-12); // kN·m, sagging
        assert!(LoadedBeam::simple(6.0, &[Load::Point { a: 7.0, p: 1.0 }]).is_err());
        Ok(())
    }
    main()
}

// Given a simple span, when the influence guide runs, then ordinates match hand values.
#[test]
fn beam_influence_lines_block_1() -> Result<(), ricemath_beams::Error> {
    fn main() -> Result<(), ricemath_beams::Error> {
        use ricemath_beams::{
            influence_moment, influence_reaction_a, influence_reaction_b, influence_shear,
        };
        // Span 10 m, section at 4 m, unit force at 6 m.
        let ra = influence_reaction_a(10.0_f64, 6.0)?;
        let rb = influence_reaction_b(10.0_f64, 6.0)?;
        let v = influence_shear(10.0_f64, 4.0, 6.0)?;
        let m = influence_moment(10.0_f64, 4.0, 6.0)?; // metres per unit force
        assert!((ra - 0.4).abs() < 1e-12 && (rb - 0.6).abs() < 1e-12);
        assert!((v - 0.4).abs() < 1e-12);
        assert!((m - 1.6).abs() < 1e-12);
        assert!(influence_moment(10.0_f64, 4.0, 11.0).is_err());
        Ok(())
    }
    main()
}

// Given an axle train, when the moving-load guide runs, then the maxima match hand values.
#[test]
fn moving_load_maximum_bending_moment_block_1() -> Result<(), ricemath_beams::Error> {
    fn main() -> Result<(), ricemath_beams::Error> {
        use ricemath_beams::{moving_max_moment, moving_max_moment_at};
        // Span 10 m, two 10 kN axles 2 m apart.
        let anywhere = moving_max_moment(10.0_f64, &[10.0, 10.0], &[2.0])?;
        let at_mid = moving_max_moment_at(10.0_f64, 5.0, &[10.0, 10.0], &[2.0])?;
        assert!((anywhere.value - 40.5).abs() < 1e-9); // kN·m
        assert!((at_mid.value - 40.0).abs() < 1e-9);
        assert!(moving_max_moment(10.0_f64, &[10.0, 10.0], &[]).is_err());
        Ok(())
    }
    main()
}

// Given two equal spans, when the three-moment guide runs, then support moment and shear match.
#[test]
fn continuous_beam_three_moment_equation_block_1() -> Result<(), ricemath_beams::Error> {
    fn main() -> Result<(), ricemath_beams::Error> {
        use ricemath_beams::{SpanLoad, continuous_at, continuous_span_ends};
        // Two 4 m spans, w = 3 kN/m, no point force.
        let spans = [SpanLoad {
            length: 4.0_f64,
            w: 3.0,
            p: 0.0,
            a: 0.0,
        }; 2];
        let ends = continuous_span_ends(&spans)?;
        assert!((ends[0].moment_right + 6.0).abs() < 1e-12); // kN·m, hogging
        assert!((ends[0].shear_left - 4.5).abs() < 1e-12); // kN
        let at = continuous_at(&spans, 0, 4.0, 210.0e6, 8.0e-5)?;
        assert!((at.moment + 6.0).abs() < 1e-12);
        assert!(continuous_at(&spans, 2, 1.0, 210.0e6, 8.0e-5).is_err());
        Ok(())
    }
    main()
}

// Given two beams, when the extremes guide runs, then closed form and search agree with hand values.
#[test]
fn maximum_beam_moment_and_deflection_block_1() -> Result<(), ricemath_beams::Error> {
    fn main() -> Result<(), ricemath_beams::Error> {
        use ricemath_beams::{
            CantileverUniform, ClosedFormExtremes, Load, LoadedBeam, search_extremes,
        };
        let (e, i) = (210.0e6, 8.0e-5); // kN/m², m⁴
        let cantilever = CantileverUniform::new(4.0_f64, 2.0)?; // m, kN/m
        let closed = cantilever.extremes(e, i)?;
        assert!((closed.moment.value + 16.0).abs() < 1e-9); // kN·m at the fixed end
        let loads = [Load::Point { a: 1.0_f64, p: 8.0 }];
        let beam = LoadedBeam::simple(4.0, &loads)?;
        let found = search_extremes(&beam, e, i, &[])?;
        assert!((found.moment.value - 6.0).abs() < 1e-6);
        assert!(search_extremes(&beam, 0.0, i, &[]).is_err());
        Ok(())
    }
    main()
}

// Given README and guide pages, when links and Rust blocks are read, then every link resolves and every block is replayed.
#[test]
fn all_guide_links_resolve_and_blocks_are_replayed() -> Result<(), Box<dyn core::error::Error>> {
    let source = include_str!("doc_examples.rs");
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut pages = vec![String::from("README.md")];
    for entry in std::fs::read_dir(root.join("docs/guide"))? {
        pages.push(format!(
            "docs/guide/{}",
            entry?.file_name().to_string_lossy()
        ));
    }
    let index = std::fs::read_to_string(root.join("docs/guide/index.md"))?;
    for page in &pages {
        let text = std::fs::read_to_string(root.join(page))?;
        let dir = root.join(page).parent().ok_or("parent")?.to_path_buf();
        for piece in text.split("](").skip(1) {
            let target = piece.split(')').next().ok_or("link end")?;
            if target.starts_with("http") || target.starts_with('#') {
                continue;
            }
            let file = target.split('#').next().ok_or("link path")?;
            assert!(dir.join(file).exists(), "{page}: broken link {target}");
        }
        if page.starts_with("docs/guide/") && !page.ends_with("index.md") {
            let name = page.trim_start_matches("docs/guide/");
            assert!(index.contains(&format!("]({name})")), "{page} not in index");
            for block in text.split("```rust\n").skip(1) {
                let body = block.split_once("```").ok_or("closed block")?.0;
                let mut indented = String::new();
                for line in body.lines() {
                    indented.push_str("    ");
                    indented.push_str(line);
                    indented.push('\n');
                }
                assert!(source.contains(&indented), "{page}: block not replayed");
            }
        }
    }
    Ok(())
}
