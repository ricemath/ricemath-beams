//! Checks of the fixture files themselves: both types hold the same functions, every function
//! of the plan has rows, and every value row has one scale for each value and k >= 16.

mod common;

const FUNCTIONS: [&str; 27] = [
    "simple_point",
    "simple_uniform",
    "simple_partial_uniform",
    "simple_triangular",
    "simple_couple",
    "simple_end_moments",
    "cantilever_point",
    "cantilever_uniform",
    "cantilever_end_couple",
    "cantilever_partial_uniform",
    "cantilever_triangular",
    "fixed_point",
    "fixed_uniform",
    "propped_point",
    "propped_uniform",
    "overhang_point",
    "overhang_uniform",
    "loaded_beam",
    "loaded_beam_supports",
    "influence_reaction_a",
    "influence_reaction_b",
    "influence_shear",
    "influence_moment",
    "moving_max_moment_at",
    "moving_max_moment",
    "continuous_span_ends",
    "continuous_at",
];

const WHAT: [&str; 5] = ["new", "reactions", "at", "extremes", "value"];

#[test]
fn both_files_hold_the_functions_of_the_plan() {
    let mut want = FUNCTIONS.to_vec();
    want.sort_unstable();
    for (file, total) in [("beams.tsv", 5489), ("beams_f32.tsv", 5374)] {
        let rows = common::read(file);
        assert_eq!(rows.len(), total, "{file}");
        let mut names: Vec<&str> = rows.iter().map(|r| r.function.as_str()).collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names, want, "{file}");
        for r in &rows {
            assert!(WHAT.contains(&r.what.as_str()), "{file}: {r:?}");
            assert!(r.ctor.iter().chain(&r.call).count() > 0, "{file}: {r:?}");
            match &r.o {
                Ok(o) => {
                    assert!(
                        !o.is_empty() && o.iter().all(|v| v.is_finite()),
                        "{file}: {r:?}"
                    );
                    assert_eq!(r.scale.len(), o.len(), "{file}: {r:?}");
                    assert!(r.scale.iter().all(|s| *s >= 0.0), "{file}: {r:?}");
                    assert!(r.k >= 16.0, "{file}: {r:?}");
                    assert_ne!(r.what, "new", "{file}: {r:?}");
                }
                Err(tag) => {
                    let kind = tag.split(':').next().unwrap();
                    assert!(
                        ["InvalidInput", "LengthMismatch", "NoValue"].contains(&kind),
                        "{file}: {r:?}"
                    );
                }
            }
        }
    }
}

#[test]
fn a_position_scale_is_infinite_only_for_a_position() {
    // `inf` marks the position of an extreme value that has a tie: elements 1 and 3 of an
    // `extremes` row, elements 1 and 2 (section, front) of a moving load row.
    for file in ["beams.tsv", "beams_f32.tsv"] {
        for r in common::read(file) {
            for (q, s) in r.scale.iter().enumerate() {
                if s.is_infinite() {
                    let position = match r.what.as_str() {
                        "extremes" => q == 1 || q == 3,
                        "value" => r.function.starts_with("moving_") && (q == 1 || q == 2),
                        _ => false,
                    };
                    assert!(position, "{file}: {r:?}");
                }
            }
        }
    }
}

#[test]
fn the_row_helpers_read_the_engine_train_and_span_rows() {
    for (file, want) in [
        ("beams.tsv", (861, 188, 396)),
        ("beams_f32.tsv", (825, 188, 396)),
    ] {
        let (mut loads, mut axles, mut spans) = (0, 0, 0);
        for r in common::read(file) {
            match r.function.as_str() {
                "loaded_beam" => loads += common::loads::<f64>(&r.ctor[1..]).len(),
                "loaded_beam_supports" => {
                    let _ = common::supports(r.ctor[0]);
                    loads += common::loads::<f64>(&r.ctor[2..]).len();
                }
                "moving_max_moment_at" => axles += common::train::<f64>(&r.ctor[2..]).0.len(),
                "moving_max_moment" => axles += common::train::<f64>(&r.ctor[1..]).0.len(),
                "continuous_span_ends" => {
                    let (s, rest) = common::spans::<f64>(&r.ctor);
                    assert!(rest.is_empty(), "{file}: {r:?}");
                    spans += s.len();
                }
                "continuous_at" => {
                    let (s, rest) = common::spans::<f64>(&r.ctor);
                    assert_eq!(rest.len(), 4, "{file}: {r:?}");
                    spans += s.len();
                }
                _ => {}
            }
        }
        assert_eq!((loads, axles, spans), want, "{file}");
    }
}

// Given point-beam fixtures, when replayed through both helpers, then coverage and error summaries agree.
#[test]
fn fixture_beam_reports_cover_all_rows() {
    let make = |c: &[f64]| ricemath_beams::SimplePoint::new(c[0], c[1], c[2]);
    let report = common::replay_beam("simple_point", make);
    let counts = report.counts();
    assert!(
        counts
            .iter()
            .all(|(rows, errors)| rows >= errors && *rows > 0)
    );
    assert_eq!(
        report.max_o_err(),
        report
            .new
            .max_o_err
            .max(report.reactions.max_o_err)
            .max(report.at.max_o_err)
    );
    let extremes = common::replay_extremes(
        "simple_point",
        make,
        ricemath_beams::ClosedFormExtremes::extremes,
    );
    assert!(extremes.rows > extremes.errors);
    assert!(extremes.max_o_err.is_finite());
    assert_eq!(extremes.values.len(), extremes.rows - extremes.errors);
}
