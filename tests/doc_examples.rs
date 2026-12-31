//! Executable README examples and documentation acceptance checks.

/// Indent a doc block the way it appears inside a test function body.
fn indent(body: &str) -> String {
    let mut out = String::new();
    for line in body.lines() {
        if !line.is_empty() {
            out.push_str("    ");
        }
        out.push_str(line);
        out.push('\n');
    }
    out
}

// BEGIN README REPLAYS (one function for each README example)
thread_local! {
    static PRINTED: core::cell::RefCell<String> = const { core::cell::RefCell::new(String::new()) };
}

/// Store one printed line of a README example.
fn capture(line: &str) {
    PRINTED.with(|p| {
        let mut p = p.borrow_mut();
        p.push_str(line);
        p.push('\n');
    });
}

/// Take all printed lines of a README example.
fn take_printed() -> String {
    PRINTED.with(|p| core::mem::take(&mut *p.borrow_mut()))
}

/// README example `quick1`.
fn readme_example_0() -> Result<String, ricemath_beams::Error> {
    macro_rules! println {
        ($($t:tt)*) => {
            capture(&format!($($t)*))
        };
    }
    use ricemath_beams::{Beam, ClosedFormExtremes, SimpleUniform};

    fn main() -> Result<(), ricemath_beams::Error> {
        // Lengths in m, forces in kN: w in kN/m, E in kN/m², I in m⁴.
        let beam = SimpleUniform::new(6.0_f64, 10.0)?;
        let reactions = beam.reactions()?;
        println!(
            "reaction A = {} kN, reaction B = {} kN",
            reactions.force_a, reactions.force_b
        );
        let response = beam.at(3.0, 210.0e6, 8.0e-5)?;
        println!("moment at midspan = {} kN·m", response.moment);
        println!("deflection at midspan = {:.6} m", response.deflection);
        let extremes = beam.extremes(210.0e6, 8.0e-5)?;
        println!("largest moment at x = {} m", extremes.moment.x);
        Ok(())
    }
    main()?;
    Ok(take_printed())
}

/// README example `quick2`.
fn readme_example_1() -> Result<String, ricemath_beams::Error> {
    macro_rules! println {
        ($($t:tt)*) => {
            capture(&format!($($t)*))
        };
    }
    use ricemath_beams::SimpleUniform;

    fn main() {
        // The span is negative, so the constructor gives an error.
        match SimpleUniform::new(-6.0_f64, 10.0) {
            Ok(_) => println!("beam made"),
            Err(error) => println!("error: {error}"),
        }
    }
    main();
    // Keep the common signature: a valid call proves that the error path is the only one shown.
    SimpleUniform::new(6.0_f64, 10.0)?;
    Ok(take_printed())
}

/// README example `SimplePoint`.
fn readme_example_2() -> Result<String, ricemath_beams::Error> {
    macro_rules! println {
        ($($t:tt)*) => {
            capture(&format!($($t)*))
        };
    }
    use ricemath_beams::{Beam, SimplePoint};
    // Lengths in m, forces in kN.
    let beam = SimplePoint::new(6.0_f64, 2.0, 12.0)?;
    println!("{:.3?}", beam.reactions()?);
    Ok(take_printed())
}

/// README example `SimpleUniform`.
fn readme_example_3() -> Result<String, ricemath_beams::Error> {
    macro_rules! println {
        ($($t:tt)*) => {
            capture(&format!($($t)*))
        };
    }
    use ricemath_beams::{Beam, SimpleUniform};
    // Lengths in m, forces in kN.
    let beam = SimpleUniform::new(6.0_f64, 10.0)?;
    println!("{:.3?}", beam.reactions()?);
    Ok(take_printed())
}

/// README example `SimplePartialUniform`.
fn readme_example_4() -> Result<String, ricemath_beams::Error> {
    macro_rules! println {
        ($($t:tt)*) => {
            capture(&format!($($t)*))
        };
    }
    use ricemath_beams::{Beam, SimplePartialUniform};
    // Lengths in m, forces in kN.
    let beam = SimplePartialUniform::new(6.0_f64, 1.0, 4.0, 5.0)?;
    println!("{:.3?}", beam.reactions()?);
    Ok(take_printed())
}

/// README example `SimpleTriangular`.
fn readme_example_5() -> Result<String, ricemath_beams::Error> {
    macro_rules! println {
        ($($t:tt)*) => {
            capture(&format!($($t)*))
        };
    }
    use ricemath_beams::{Beam, SimpleTriangular};
    // Lengths in m, forces in kN.
    let beam = SimpleTriangular::new(6.0_f64, 10.0)?;
    println!("{:.3?}", beam.reactions()?);
    Ok(take_printed())
}

/// README example `SimpleCouple`.
fn readme_example_6() -> Result<String, ricemath_beams::Error> {
    macro_rules! println {
        ($($t:tt)*) => {
            capture(&format!($($t)*))
        };
    }
    use ricemath_beams::{Beam, SimpleCouple};
    // Lengths in m, forces in kN.
    let beam = SimpleCouple::new(6.0_f64, 2.0, 12.0)?;
    println!("{:.3?}", beam.reactions()?);
    Ok(take_printed())
}

/// README example `SimpleEndMoments`.
fn readme_example_7() -> Result<String, ricemath_beams::Error> {
    macro_rules! println {
        ($($t:tt)*) => {
            capture(&format!($($t)*))
        };
    }
    use ricemath_beams::{Beam, SimpleEndMoments};
    // Lengths in m, forces in kN.
    let beam = SimpleEndMoments::new(6.0_f64, 0.0, 12.0)?;
    println!("{:.3?}", beam.reactions()?);
    Ok(take_printed())
}

/// README example `CantileverPoint`.
fn readme_example_8() -> Result<String, ricemath_beams::Error> {
    macro_rules! println {
        ($($t:tt)*) => {
            capture(&format!($($t)*))
        };
    }
    use ricemath_beams::{Beam, CantileverPoint};
    // Lengths in m, forces in kN.
    let beam = CantileverPoint::new(3.0_f64, 2.0, 8.0)?;
    println!("{:.3?}", beam.reactions()?);
    Ok(take_printed())
}

/// README example `CantileverUniform`.
fn readme_example_9() -> Result<String, ricemath_beams::Error> {
    macro_rules! println {
        ($($t:tt)*) => {
            capture(&format!($($t)*))
        };
    }
    use ricemath_beams::{Beam, CantileverUniform};
    // Lengths in m, forces in kN.
    let beam = CantileverUniform::new(3.0_f64, 4.0)?;
    println!("{:.3?}", beam.reactions()?);
    Ok(take_printed())
}

/// README example `CantileverEndCouple`.
fn readme_example_10() -> Result<String, ricemath_beams::Error> {
    macro_rules! println {
        ($($t:tt)*) => {
            capture(&format!($($t)*))
        };
    }
    use ricemath_beams::{Beam, CantileverEndCouple};
    // Lengths in m, forces in kN.
    let beam = CantileverEndCouple::new(3.0_f64, 6.0)?;
    println!("{:.3?}", beam.reactions()?);
    Ok(take_printed())
}

/// README example `CantileverPartialUniform`.
fn readme_example_11() -> Result<String, ricemath_beams::Error> {
    macro_rules! println {
        ($($t:tt)*) => {
            capture(&format!($($t)*))
        };
    }
    use ricemath_beams::{Beam, CantileverPartialUniform};
    // Lengths in m, forces in kN.
    let beam = CantileverPartialUniform::new(3.0_f64, 1.0, 2.0, 4.0)?;
    println!("{:.3?}", beam.reactions()?);
    Ok(take_printed())
}

/// README example `CantileverTriangular`.
fn readme_example_12() -> Result<String, ricemath_beams::Error> {
    macro_rules! println {
        ($($t:tt)*) => {
            capture(&format!($($t)*))
        };
    }
    use ricemath_beams::{Beam, CantileverTriangular};
    // Lengths in m, forces in kN.
    let beam = CantileverTriangular::new(3.0_f64, 4.0)?;
    println!("{:.3?}", beam.reactions()?);
    Ok(take_printed())
}

/// README example `FixedPoint`.
fn readme_example_13() -> Result<String, ricemath_beams::Error> {
    macro_rules! println {
        ($($t:tt)*) => {
            capture(&format!($($t)*))
        };
    }
    use ricemath_beams::{Beam, FixedPoint};
    // Lengths in m, forces in kN.
    let beam = FixedPoint::new(6.0_f64, 2.0, 12.0)?;
    println!("{:.3?}", beam.reactions()?);
    Ok(take_printed())
}

/// README example `FixedUniform`.
fn readme_example_14() -> Result<String, ricemath_beams::Error> {
    macro_rules! println {
        ($($t:tt)*) => {
            capture(&format!($($t)*))
        };
    }
    use ricemath_beams::{Beam, FixedUniform};
    // Lengths in m, forces in kN.
    let beam = FixedUniform::new(6.0_f64, 10.0)?;
    println!("{:.3?}", beam.reactions()?);
    Ok(take_printed())
}

/// README example `ProppedPoint`.
fn readme_example_15() -> Result<String, ricemath_beams::Error> {
    macro_rules! println {
        ($($t:tt)*) => {
            capture(&format!($($t)*))
        };
    }
    use ricemath_beams::{Beam, ProppedPoint};
    // Lengths in m, forces in kN.
    let beam = ProppedPoint::new(6.0_f64, 2.0, 12.0)?;
    println!("{:.3?}", beam.reactions()?);
    Ok(take_printed())
}

/// README example `ProppedUniform`.
fn readme_example_16() -> Result<String, ricemath_beams::Error> {
    macro_rules! println {
        ($($t:tt)*) => {
            capture(&format!($($t)*))
        };
    }
    use ricemath_beams::{Beam, ProppedUniform};
    // Lengths in m, forces in kN.
    let beam = ProppedUniform::new(6.0_f64, 10.0)?;
    println!("{:.3?}", beam.reactions()?);
    Ok(take_printed())
}

/// README example `OverhangPoint`.
fn readme_example_17() -> Result<String, ricemath_beams::Error> {
    macro_rules! println {
        ($($t:tt)*) => {
            capture(&format!($($t)*))
        };
    }
    use ricemath_beams::{Beam, OverhangPoint};
    // Lengths in m, forces in kN.
    let beam = OverhangPoint::new(6.0_f64, 2.0, 10.0)?;
    println!("{:.3?}", beam.reactions()?);
    Ok(take_printed())
}

/// README example `OverhangUniform`.
fn readme_example_18() -> Result<String, ricemath_beams::Error> {
    macro_rules! println {
        ($($t:tt)*) => {
            capture(&format!($($t)*))
        };
    }
    use ricemath_beams::{Beam, OverhangUniform};
    // Lengths in m, forces in kN.
    let beam = OverhangUniform::new(6.0_f64, 2.0, 10.0)?;
    println!("{:.3?}", beam.reactions()?);
    Ok(take_printed())
}

/// README example `LoadedBeam`.
fn readme_example_19() -> Result<String, ricemath_beams::Error> {
    macro_rules! println {
        ($($t:tt)*) => {
            capture(&format!($($t)*))
        };
    }
    use ricemath_beams::{Beam, Load, LoadedBeam, Supports};
    // Lengths in m, forces in kN.
    let loads = [
        Load::Point { a: 2.0, p: 12.0 },
        Load::Distributed {
            a1: 0.0,
            a2: 6.0,
            w1: 5.0,
            w2: 5.0,
        },
    ];
    let beam = LoadedBeam::new(6.0_f64, Supports::SimpleSimple, &loads)?;
    println!("{:.3?}", beam.reactions()?);
    Ok(take_printed())
}

/// README example `influence_reaction_a`.
fn readme_example_20() -> Result<String, ricemath_beams::Error> {
    macro_rules! println {
        ($($t:tt)*) => {
            capture(&format!($($t)*))
        };
    }
    use ricemath_beams::influence_reaction_a;
    // Span 10 m, unit force 2.5 m from the left support.
    println!("{}", influence_reaction_a(10.0_f64, 2.5)?);
    Ok(take_printed())
}

/// README example `influence_reaction_b`.
fn readme_example_21() -> Result<String, ricemath_beams::Error> {
    macro_rules! println {
        ($($t:tt)*) => {
            capture(&format!($($t)*))
        };
    }
    use ricemath_beams::influence_reaction_b;
    // Span 10 m, unit force 2.5 m from the left support.
    println!("{}", influence_reaction_b(10.0_f64, 2.5)?);
    Ok(take_printed())
}

/// README example `influence_shear`.
fn readme_example_22() -> Result<String, ricemath_beams::Error> {
    macro_rules! println {
        ($($t:tt)*) => {
            capture(&format!($($t)*))
        };
    }
    use ricemath_beams::influence_shear;
    // Span 10 m, section 4 m from the left support, unit force at 2.5 m.
    println!("{}", influence_shear(10.0_f64, 4.0, 2.5)?);
    Ok(take_printed())
}

/// README example `influence_moment`.
fn readme_example_23() -> Result<String, ricemath_beams::Error> {
    macro_rules! println {
        ($($t:tt)*) => {
            capture(&format!($($t)*))
        };
    }
    use ricemath_beams::influence_moment;
    // Span 10 m, section 4 m from the left support, unit force at 2.5 m.
    println!("{}", influence_moment(10.0_f64, 4.0, 2.5)?);
    Ok(take_printed())
}

/// README example `moving_max_moment_at`.
// The call is broken as in the README, so rustfmt must not join it.
#[rustfmt::skip]
fn readme_example_24() -> Result<String, ricemath_beams::Error> {
    macro_rules! println {
        ($($t:tt)*) => {
            capture(&format!($($t)*))
        };
    }
    use ricemath_beams::moving_max_moment_at;
    // Span 12 m, two axles of 100 kN with 3 m between them, section at 6 m.
    let result =
        moving_max_moment_at(12.0_f64, 6.0, &[100.0, 100.0], &[3.0])?;
    println!("{:.3?}", result);
    Ok(take_printed())
}

/// README example `moving_max_moment`.
fn readme_example_25() -> Result<String, ricemath_beams::Error> {
    macro_rules! println {
        ($($t:tt)*) => {
            capture(&format!($($t)*))
        };
    }
    use ricemath_beams::moving_max_moment;
    // Span 12 m, two axles of 100 kN with 3 m between them.
    let result = moving_max_moment(12.0_f64, &[100.0, 100.0], &[3.0])?;
    println!("{:.3?}", result);
    Ok(take_printed())
}

/// README example `continuous_span_ends`.
fn readme_example_26() -> Result<String, ricemath_beams::Error> {
    macro_rules! println {
        ($($t:tt)*) => {
            capture(&format!($($t)*))
        };
    }
    use ricemath_beams::{SpanLoad, continuous_span_ends};
    // Two spans. Lengths in m, forces in kN.
    let spans = [
        SpanLoad {
            length: 5.0_f64,
            w: 10.0,
            p: 0.0,
            a: 0.0,
        },
        SpanLoad {
            length: 6.0,
            w: 10.0,
            p: 20.0,
            a: 3.0,
        },
    ];
    for (k, ends) in continuous_span_ends(&spans)?.iter().enumerate() {
        println!("span {k}: {ends:.3?}");
    }
    Ok(take_printed())
}

/// README example `continuous_at`.
fn readme_example_27() -> Result<String, ricemath_beams::Error> {
    macro_rules! println {
        ($($t:tt)*) => {
            capture(&format!($($t)*))
        };
    }
    use ricemath_beams::{SpanLoad, continuous_at};
    // Two spans. Look at 3 m from the left support of span 1.
    let spans = [
        SpanLoad {
            length: 5.0_f64,
            w: 10.0,
            p: 0.0,
            a: 0.0,
        },
        SpanLoad {
            length: 6.0,
            w: 10.0,
            p: 20.0,
            a: 3.0,
        },
    ];
    println!("{:.6?}", continuous_at(&spans, 1, 3.0, 210.0e6, 8.0e-5)?);
    Ok(take_printed())
}

/// README example `search_extremes`.
fn readme_example_28() -> Result<String, ricemath_beams::Error> {
    macro_rules! println {
        ($($t:tt)*) => {
            capture(&format!($($t)*))
        };
    }
    use ricemath_beams::{SimpleUniform, search_extremes};
    let beam = SimpleUniform::new(6.0_f64, 10.0)?;
    // No couples on this beam.
    println!("{:.6?}", search_extremes(&beam, 210.0e6, 8.0e-5, &[])?);
    Ok(take_printed())
}

/// README example `beam_check`.
fn readme_example_29() -> Result<String, ricemath_beams::Error> {
    macro_rules! println {
        ($($t:tt)*) => {
            capture(&format!($($t)*))
        };
    }
    use ricemath_beams::whole_task::{BeamCase, beam_check};
    let c = beam_check(
        6.0_f64,
        BeamCase::SimpleUniform { w: 10000.0 },
        210e9,
        8.356e-5,
        0.15,
    )?;
    println!(
        "{} {:.4} {:.1}",
        c.reactions.force_a, c.extremes.deflection.value, c.stress
    );
    Ok(take_printed())
}

/// README example `length`.
fn readme_example_30() -> Result<String, ricemath_beams::Error> {
    macro_rules! println {
        ($($t:tt)*) => {
            capture(&format!($($t)*))
        };
    }
    use ricemath_beams::{Beam, SimpleUniform};
    let beam = SimpleUniform::new(6.0_f64, 10.0)?;
    println!("{}", beam.length());
    Ok(take_printed())
}

/// README example `reactions`.
fn readme_example_31() -> Result<String, ricemath_beams::Error> {
    macro_rules! println {
        ($($t:tt)*) => {
            capture(&format!($($t)*))
        };
    }
    use ricemath_beams::{Beam, SimpleUniform};
    let beam = SimpleUniform::new(6.0_f64, 10.0)?;
    println!("{:.3?}", beam.reactions()?);
    Ok(take_printed())
}

/// README example `at`.
fn readme_example_32() -> Result<String, ricemath_beams::Error> {
    macro_rules! println {
        ($($t:tt)*) => {
            capture(&format!($($t)*))
        };
    }
    use ricemath_beams::{Beam, SimpleUniform};
    // E = 210e6 kN/m², I = 8e-5 m⁴, at midspan.
    let beam = SimpleUniform::new(6.0_f64, 10.0)?;
    println!("{:.6?}", beam.at(3.0, 210.0e6, 8.0e-5)?);
    Ok(take_printed())
}

/// README example `extremes`.
fn readme_example_33() -> Result<String, ricemath_beams::Error> {
    macro_rules! println {
        ($($t:tt)*) => {
            capture(&format!($($t)*))
        };
    }
    use ricemath_beams::{ClosedFormExtremes, SimpleUniform};
    let beam = SimpleUniform::new(6.0_f64, 10.0)?;
    println!("{:.6?}", beam.extremes(210.0e6, 8.0e-5)?);
    Ok(take_printed())
}

// Given each README example, when it runs, then it prints the text of the block after it.
#[test]
fn readme_examples_print_their_output() -> Result<(), Box<dyn core::error::Error>> {
    let readme = include_str!("../README.md");
    let source = include_str!("doc_examples.rs");
    let runs: [fn() -> Result<String, ricemath_beams::Error>; 34] = [
        readme_example_0,
        readme_example_1,
        readme_example_2,
        readme_example_3,
        readme_example_4,
        readme_example_5,
        readme_example_6,
        readme_example_7,
        readme_example_8,
        readme_example_9,
        readme_example_10,
        readme_example_11,
        readme_example_12,
        readme_example_13,
        readme_example_14,
        readme_example_15,
        readme_example_16,
        readme_example_17,
        readme_example_18,
        readme_example_19,
        readme_example_20,
        readme_example_21,
        readme_example_22,
        readme_example_23,
        readme_example_24,
        readme_example_25,
        readme_example_26,
        readme_example_27,
        readme_example_28,
        readme_example_29,
        readme_example_30,
        readme_example_31,
        readme_example_32,
        readme_example_33,
    ];
    let mut printed = Vec::new();
    let mut expected_all = Vec::new();
    let mut count = 0;
    for block in readme.split("```rust\n").skip(1) {
        let (body, rest) = block.split_once("```\n").ok_or("closed Rust block")?;
        assert!(
            source.contains(&indent(body)),
            "README block {count} not replayed"
        );
        let run = runs.get(count).ok_or("more README blocks than replays")?;
        let output = run()?;
        let after = rest
            .strip_prefix("\n```text\n")
            .ok_or("an output block after the example")?;
        let expected = after.split_once("```").ok_or("closed output block")?.0;
        printed.push(output.clone());
        expected_all.push(expected.to_string());
        count += 1;
    }
    assert_eq!(count, runs.len());
    // Keep the printed text for the page tools in the target folder of the build.
    std::fs::write(
        concat!(env!("CARGO_TARGET_TMPDIR"), "/readme_examples.txt"),
        printed.join("\u{1}"),
    )?;
    assert_eq!(
        printed, expected_all,
        "a README output block differs from the printed text"
    );
    Ok(())
}
// END README REPLAYS

// Replay each worked example and retain its printed lines for the page check.
fn worked_capture(line: &str) {
    PRINTED.with(|p| {
        let mut p = p.borrow_mut();
        p.push_str(line);
        p.push('\n');
    });
}

fn worked_example_0() -> Result<String, ricemath_beams::Error> {
    macro_rules! println { ($($t:tt)*) => { worked_capture(&format!($($t)*)) }; }
    use ricemath_beams::{Beam, SimpleUniform};
    let beam = SimpleUniform::new(6.0_f64, 10.0)?;
    let reactions = beam.reactions()?;
    println!("{:.0} {:.0}", reactions.force_a, reactions.force_b);
    Ok(take_printed())
}

fn worked_example_1() -> Result<String, ricemath_beams::Error> {
    macro_rules! println { ($($t:tt)*) => { worked_capture(&format!($($t)*)) }; }
    use ricemath_beams::moving_max_moment_at;
    let result = moving_max_moment_at(10.0_f64, 5.0, &[10.0, 10.0], &[2.0])?;
    println!("{:.0}", result.value);
    Ok(take_printed())
}

fn worked_example_2() -> Result<String, ricemath_beams::Error> {
    macro_rules! println { ($($t:tt)*) => { worked_capture(&format!($($t)*)) }; }
    use ricemath_beams::{SpanLoad, continuous_span_ends};
    let spans = [SpanLoad {
        length: 4.0_f64,
        w: 3.0,
        p: 0.0,
        a: 0.0,
    }; 2];
    let ends = continuous_span_ends(&spans)?;
    println!("{:.0}", ends[0].moment_right);
    Ok(take_printed())
}

fn worked_example_3() -> Result<String, ricemath_beams::Error> {
    macro_rules! println { ($($t:tt)*) => { worked_capture(&format!($($t)*)) }; }
    use ricemath_beams::{Beam, FixedUniform, ProppedUniform};
    let fixed = FixedUniform::new(6.0_f64, 10.0)?;
    let propped = ProppedUniform::new(6.0_f64, 10.0)?;
    println!(
        "{:.2} {:.2}",
        fixed.reactions()?.force_a,
        propped.reactions()?.force_a
    );
    Ok(take_printed())
}

// Given a worked page, when its Rust examples run, then their output matches each displayed result.
#[test]
fn worked_examples_match_the_page() -> Result<(), Box<dyn core::error::Error>> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let pages = root.join("docs/pages");
    if !pages.exists() {
        eprintln!("docs/pages absent from unpacked crate; skipping repository-page replay");
        return Ok(());
    }
    let page = std::fs::read_to_string(pages.join("examples.md"))?;
    let source = include_str!("doc_examples.rs");
    let runs: [fn() -> Result<String, ricemath_beams::Error>; 4] = [
        worked_example_0,
        worked_example_1,
        worked_example_2,
        worked_example_3,
    ];
    let mut count = 0;
    for block in page.split("```rust\n").skip(1) {
        let (body, rest) = block.split_once("```\n").ok_or("closed Rust block")?;
        assert!(
            source.contains(&indent(body)),
            "worked page Rust block {count} not replayed"
        );
        let after = rest
            .strip_prefix("\n```python\n")
            .ok_or("Python block after Rust")?;
        assert!(
            after.contains("```\n\n```text\n"),
            "worked page Python and output blocks {count}"
        );
        let expected = after
            .split_once("```text\n")
            .ok_or("output block")?
            .1
            .split_once("```")
            .ok_or("closed output block")?
            .0;
        assert_eq!(
            runs.get(count).ok_or("more worked blocks than replays")?()?,
            expected
        );
        count += 1;
    }
    assert_eq!(
        count,
        runs.len(),
        "worked page must contain four replayed examples"
    );
    Ok(())
}

// Given the README, when its sections and root exports are inspected, then each is indexed in order.
#[test]
fn readme_sections_and_root_functions() -> Result<(), &'static str> {
    let readme = include_str!("../README.md");
    let mut rest = readme;
    for heading in [
        "# ricemath-beams",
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
                assert!(
                    readme.contains(&format!("- [`{name}`](#{name}): returns ")),
                    "missing {name}"
                );
                assert!(
                    readme.contains(&format!("\n### `{name}`\n")),
                    "no section for {name}"
                );
            }
        }
    }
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
        assert_eq!(page.matches("```rust\n").count(), 1, "{name}: one example");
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

// Route H (hand value): the body below is replayed from the guide, so its bounds are fixed text.
// Each bound `< 1e-12` is `k_h = 1e-12` times a hand value of 1 kN or more, within a few dozen eps.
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

// Route H (hand value): the body below is replayed from the guide, so its bounds are fixed text.
// Each bound `< 1e-12` is `k_h = 1e-12` times a hand value of order 1 m per unit force.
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

// Route H (hand value): the body below is replayed from the guide, so its bounds are fixed text.
// Each bound `< 1e-12` is `k_h = 1e-12` times a hand value of 4.5 kN or more.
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
                // The multilingual guide compiles its displayed Rust in the gate,
                // alongside the programs for every other supported language.
                let external_replay = page == "docs/guide/numbers-with-an-uncertainty.md"
                    && include_str!("../tools/gate.sh")
                        .contains("node tools/run_uncertainty_docs.mjs")
                    && include_str!("../tools/run_uncertainty_docs.mjs").contains("case 'rust'");
                assert!(
                    source.contains(&indent(body)) || external_replay,
                    "{page}: block not replayed"
                );
            }
        }
    }
    Ok(())
}
