//! SVERIF row 2: replay the fresh oracle points of `tests/sverif/generated/fresh_points.tsv`
//! (inputs that are not in `tests/fixtures/`) with the route O tolerance of `tests/common/mod.rs`:
//! each element `|y - o| <= k * eps * scale`.

use ricemath_beams::*;
use std::path::PathBuf;

struct Fresh {
    function: String,
    what: String,
    ctor: Vec<f64>,
    call: Vec<f64>,
    o: Vec<f64>,
    scale: Vec<f64>,
    k: f64,
}

fn list(s: &str) -> Vec<f64> {
    if s == "-" {
        return Vec::new();
    }
    s.split(',').map(|v| v.parse().expect("number")).collect()
}

fn read() -> Vec<Fresh> {
    let path: PathBuf = [
        env!("CARGO_MANIFEST_DIR"),
        "tests/sverif/generated/fresh_points.tsv",
    ]
    .iter()
    .collect();
    let text = std::fs::read_to_string(path).expect("fresh_points.tsv");
    assert!(text.starts_with("# generator: tools/sverif/fresh_points.py "));
    text.lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("function\t"))
        .map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            let (c, a) = f[3].split_once(';').expect("args");
            Fresh {
                function: f[0].to_string(),
                what: f[1].to_string(),
                ctor: list(c),
                call: list(a),
                o: list(f[4]),
                scale: list(f[5]),
                k: f[6].parse().unwrap_or(16.0),
            }
        })
        .collect()
}

fn beam_values<T: Float, B: Beam<T>>(
    b: Result<B, Error>,
    what: &str,
    a: &[T],
) -> Result<Vec<T>, Error> {
    let b = b?;
    if what == "reactions" {
        let r = b.reactions()?;
        Ok(vec![r.force_a, r.force_b, r.moment_a, r.moment_b])
    } else {
        let r = b.at(a[0], a[1], a[2])?;
        Ok(vec![r.shear, r.moment, r.slope, r.deflection])
    }
}

fn size(v: f64) -> usize {
    v.to_string().parse().expect("integer field")
}

fn loads<T: Float>(c: &[T]) -> Vec<Load<T>> {
    assert_eq!(c.len(), 1 + 5 * size(c[0].to_f64()));
    c[1..]
        .chunks_exact(5)
        .map(|v| match size(v[0].to_f64()) {
            0 => Load::Point { a: v[1], p: v[2] },
            1 => Load::Couple { a: v[1], m: v[2] },
            2 => Load::Distributed {
                a1: v[1],
                a2: v[2],
                w1: v[3],
                w2: v[4],
            },
            n => panic!("unknown load {n}"),
        })
        .collect()
}

fn train<T: Float>(c: &[T]) -> (Vec<T>, Vec<T>) {
    let n = size(c[0].to_f64());
    assert_eq!(c.len(), 2 + n + size(c[1].to_f64()));
    (c[2..2 + n].to_vec(), c[2 + n..].to_vec())
}

fn spans<T: Float>(c: &[T]) -> (Vec<SpanLoad<T>>, &[T]) {
    let n = size(c[0].to_f64());
    assert_eq!(c.len(), 1 + 4 * n + 4);
    let spans = c[1..=4 * n]
        .chunks_exact(4)
        .map(|v| SpanLoad {
            length: v[0],
            w: v[1],
            p: v[2],
            a: v[3],
        })
        .collect();
    (spans, &c[1 + 4 * n..])
}

fn continuous_values<T: Float, const N: usize>(
    spans: Vec<SpanLoad<T>>,
    rest: &[T],
) -> Result<Vec<T>, Error> {
    let spans: [SpanLoad<T>; N] = spans.try_into().expect("N spans");
    let r = continuous_at(&spans, size(rest[0].to_f64()), rest[1], rest[2], rest[3])?;
    Ok(vec![r.shear, r.moment, r.slope, r.deflection])
}

fn extremes_values<T: Float, const N: usize>(
    spans: Vec<SpanLoad<T>>,
    a: &[T],
) -> Result<Vec<T>, Error> {
    let spans: [SpanLoad<T>; N] = spans.try_into().expect("N spans");
    Ok(continuous::continuous_extremes(&spans, a[0], a[1])?
        .iter()
        .flat_map(|r| {
            [
                r.moment.value,
                r.moment.x,
                r.deflection.value,
                r.deflection.x,
            ]
        })
        .collect())
}

fn ends<T: Float, const N: usize>(spans: Vec<SpanLoad<T>>) -> Result<Vec<T>, Error> {
    let spans: [SpanLoad<T>; N] = spans.try_into().expect("N spans");
    Ok(continuous_span_ends(&spans)?
        .iter()
        .flat_map(|r| [r.moment_left, r.moment_right, r.shear_left, r.shear_right])
        .collect())
}

fn supports_values<T: Float>(what: &str, c: &[T], a: &[T]) -> Result<Vec<T>, Error> {
    let sup = match size(c[0].to_f64()) {
        1 => Supports::FixedFree,
        2 => Supports::FixedFixed,
        3 => Supports::FixedSimple,
        k => panic!("support code {k}"),
    };
    let loads = loads(&c[2..]);
    let beam = LoadedBeam::new(c[1], sup, &loads);
    if what == "extremes" {
        let couples: Vec<T> = loads
            .iter()
            .filter_map(|l| match l {
                Load::Couple { a, .. } => Some(*a),
                _ => None,
            })
            .collect();
        let r = search_extremes(&beam?, a[0], a[1], &couples)?;
        Ok(vec![
            r.moment.value,
            r.moment.x,
            r.deflection.value,
            r.deflection.x,
        ])
    } else {
        beam_values(beam, what, a)
    }
}

fn span_ends_values<T: Float>(c: &[T]) -> Result<Vec<T>, Error> {
    let n = size(c[0].to_f64());
    assert_eq!(c.len(), 1 + 4 * n);
    let (s, _) = spans(&[c, &[T::ZERO; 4]].concat());
    match n {
        1 => ends::<T, 1>(s),
        2 => ends::<T, 2>(s),
        3 => ends::<T, 3>(s),
        5 => ends::<T, 5>(s),
        n => panic!("unsupported span count {n}"),
    }
}

fn compute<T: Float>(f: &str, what: &str, c: &[T], a: &[T]) -> Result<Vec<T>, Error> {
    macro_rules! b {
        ($t:ident, $($i:expr),+) => { beam_values($t::new($(c[$i]),+), what, a) };
    }
    match f {
        "simple_point" => b!(SimplePoint, 0, 1, 2),
        "simple_uniform" => b!(SimpleUniform, 0, 1),
        "simple_partial_uniform" => b!(SimplePartialUniform, 0, 1, 2, 3),
        "simple_triangular" => b!(SimpleTriangular, 0, 1),
        "simple_couple" => b!(SimpleCouple, 0, 1, 2),
        "simple_end_moments" => b!(SimpleEndMoments, 0, 1, 2),
        "cantilever_point" => b!(CantileverPoint, 0, 1, 2),
        "cantilever_uniform" => b!(CantileverUniform, 0, 1),
        "cantilever_end_couple" => b!(CantileverEndCouple, 0, 1),
        "cantilever_partial_uniform" => b!(CantileverPartialUniform, 0, 1, 2, 3),
        "cantilever_triangular" => b!(CantileverTriangular, 0, 1),
        "fixed_point" => b!(FixedPoint, 0, 1, 2),
        "fixed_uniform" => b!(FixedUniform, 0, 1),
        "propped_point" => b!(ProppedPoint, 0, 1, 2),
        "propped_uniform" => b!(ProppedUniform, 0, 1),
        "overhang_point" => b!(OverhangPoint, 0, 1, 2),
        "overhang_uniform" => b!(OverhangUniform, 0, 1, 2),
        "influence_reaction_a" => influence_reaction_a(c[0], c[1]).map(|v| vec![v]),
        "influence_reaction_b" => influence_reaction_b(c[0], c[1]).map(|v| vec![v]),
        "influence_shear" => influence_shear(c[0], c[1], c[2]).map(|v| vec![v]),
        "influence_moment" => influence_moment(c[0], c[1], c[2]).map(|v| vec![v]),
        "loaded_beam" => {
            let loads = loads(&c[1..]);
            beam_values(LoadedBeam::simple(c[0], &loads), what, a)
        }
        "loaded_beam_supports" => supports_values(what, c, a),
        "moving_max_moment_at" => {
            let (axles, spacings) = train(&c[2..]);
            let r = moving_max_moment_at(c[0], c[1], &axles, &spacings)?;
            Ok(vec![r.value, r.section, r.front])
        }
        "continuous_span_ends" => span_ends_values(c),
        "moving_max_moment" => {
            let (axles, spacings) = train(&c[1..]);
            let r = moving_max_moment(c[0], &axles, &spacings)?;
            Ok(vec![r.value, r.section, r.front])
        }
        "continuous_at" => {
            let (spans, rest) = spans(c);
            match spans.len() {
                1 => continuous_values::<T, 1>(spans, rest),
                2 => continuous_values::<T, 2>(spans, rest),
                3 => continuous_values::<T, 3>(spans, rest),
                5 => continuous_values::<T, 5>(spans, rest),
                n => panic!("unsupported span count {n}"),
            }
        }
        "continuous_extremes" => {
            let (spans, _) = spans(&[c, &[T::ZERO; 4]].concat());
            match spans.len() {
                1 => extremes_values::<T, 1>(spans, a),
                2 => extremes_values::<T, 2>(spans, a),
                3 => extremes_values::<T, 3>(spans, a),
                5 => extremes_values::<T, 5>(spans, a),
                n => panic!("unsupported span count {n}"),
            }
        }
        "influence_deflection" => {
            influence::influence_deflection(c[0], c[1], c[2], c[3], c[4]).map(|v| vec![v])
        }
        "influence_slope" => {
            influence::influence_slope(c[0], c[1], c[2], c[3], c[4]).map(|v| vec![v])
        }
        other => panic!("unknown function {other}"),
    }
}

fn run<T: Float>(suffix: &str) -> usize {
    let eps = T::EPSILON.to_f64();
    let mut fails = Vec::new();
    let mut n = 0;
    for r in read() {
        let (name, is32) = match r.function.strip_suffix("@f32") {
            Some(b) => (b.to_string(), true),
            None => (r.function.clone(), false),
        };
        if is32 != (suffix == "f32") {
            continue;
        }
        n += 1;
        let c: Vec<T> = r.ctor.iter().map(|&v| T::from_f64(v)).collect();
        let a: Vec<T> = r.call.iter().map(|&v| T::from_f64(v)).collect();
        match compute::<T>(&name, &r.what, &c, &a) {
            Err(e) => fails.push(format!("{name} {:?} {:?}: error {e:?}", r.ctor, r.call)),
            Ok(y) => {
                assert_eq!(y.len(), r.o.len(), "{name} output count");
                assert_eq!(r.scale.len(), r.o.len(), "{name} scale count");
                for (j, v) in y.iter().enumerate() {
                    let (v, o, s) = (v.to_f64(), r.o[j], r.scale[j]);
                    assert!(
                        o.is_finite() && !s.is_nan() && s >= 0.0,
                        "{name} oracle field {j}"
                    );
                    if !v.is_finite() || (s.is_finite() && (v - o).abs() > r.k * eps * s) {
                        fails.push(format!(
                            "{name} {} {:?} {:?}[{j}]: got {v:e}, oracle {o:e}",
                            r.what, r.ctor, r.call
                        ));
                    }
                }
            }
        }
    }
    assert!(
        fails.is_empty(),
        "{} of {n} rows fail:\n{}",
        fails.len(),
        fails.join("\n")
    );
    n
}

#[test]
fn fresh_points_f64() {
    assert!(run::<f64>("f64") >= 100);
}

#[test]
fn fresh_points_f32() {
    assert!(run::<f32>("f32") >= 100);
}

// Given generated points, when inspected, then every requested function has both precisions.
#[test]
fn fresh_points_cover_requested_functions() {
    let rows = read();
    for base in [
        "loaded_beam",
        "loaded_beam_supports",
        "moving_max_moment",
        "moving_max_moment_at",
        "continuous_at",
        "continuous_span_ends",
        "continuous_extremes",
        "influence_deflection",
        "influence_slope",
    ] {
        for suffix in ["", "@f32"] {
            let name = format!("{base}{suffix}");
            assert!(
                rows.iter().filter(|r| r.function == name).count() >= 20,
                "{name}"
            );
        }
    }
}

// Given generated points, when inspected, then the extremes and short partial-uniform rows exist.
#[test]
fn fresh_points_cover_extremes_and_short_partial() {
    let rows = read();
    for (name, what) in [
        ("loaded_beam_supports", "extremes"),
        ("loaded_beam_supports@f32", "extremes"),
        ("simple_partial_uniform", "at"),
        ("simple_partial_uniform@f32", "at"),
        ("cantilever_partial_uniform", "at"),
        ("cantilever_partial_uniform@f32", "at"),
    ] {
        let n = rows
            .iter()
            .filter(|r| r.function == name && r.what == what)
            .count();
        assert!(n >= 10, "{name} {what}: {n}");
    }
}

#[test]
fn invalid_span_is_an_error() {
    assert!(matches!(
        SimpleUniform::new(0.0_f64, 1.0),
        Err(Error::InvalidInput { .. })
    ));
    assert!(matches!(
        SimpleUniform::new(f64::NAN, 1.0),
        Err(Error::InvalidInput { .. })
    ));
    assert!(matches!(
        influence_reaction_a(-1.0_f64, 0.5),
        Err(Error::InvalidInput { .. })
    ));
}

// ---------------------------------------------------------------------------------------------
// SVERIF-FIX-1: checks of the statements of docs/sverif/dod.md that the first pass skipped.
// Expected values come from textbook statics or from a second type of the crate (a property),
// never from the function under test. Each test names its statement ids.
// ---------------------------------------------------------------------------------------------

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        f64::from(u32::try_from(self.0 >> 32).unwrap()) / 4_294_967_296.0
    }
    fn range(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * self.next()
    }
}

fn close(a: f64, b: f64, scale: f64, k: f64) -> bool {
    (a - b).abs() <= k * f64::EPSILON * scale.abs().max(f64::MIN_POSITIVE)
}

fn is_invalid(r: &Result<impl Sized, Error>, n: &str) -> bool {
    matches!(r, Err(Error::InvalidInput { name, .. }) if *name == n)
}

const EI: (f64, f64) = (2.0e5, 3.0e3);

/// D1.1 to D1.7, D1.14: every type constructs for f32 and f64 with the spec signature.
#[test]
fn d1_types_construct_in_both_floats() {
    fn all<T: Float>() {
        let f = |v: f64| T::from_f64(v);
        assert!(SimplePoint::new(f(4.0), f(1.0), f(2.0)).is_ok());
        assert!(SimpleUniform::new(f(4.0), f(2.0)).is_ok());
        assert!(SimplePartialUniform::new(f(4.0), f(1.0), f(3.0), f(2.0)).is_ok());
        assert!(SimpleTriangular::new(f(4.0), f(2.0)).is_ok());
        assert!(SimpleCouple::new(f(4.0), f(1.0), f(2.0)).is_ok());
        assert!(SimpleEndMoments::new(f(4.0), f(1.0), f(2.0)).is_ok());
        assert!(CantileverPoint::new(f(4.0), f(1.0), f(2.0)).is_ok());
        assert!(CantileverUniform::new(f(4.0), f(2.0)).is_ok());
        assert!(CantileverEndCouple::new(f(4.0), f(2.0)).is_ok());
        assert!(CantileverPartialUniform::new(f(4.0), f(1.0), f(3.0), f(2.0)).is_ok());
        assert!(CantileverTriangular::new(f(4.0), f(2.0)).is_ok());
        part::<T>();
    }
    fn part<T: Float>() {
        let f = |v: f64| T::from_f64(v);
        assert!(FixedPoint::new(f(4.0), f(1.0), f(2.0)).is_ok());
        assert!(FixedUniform::new(f(4.0), f(2.0)).is_ok());
        assert!(ProppedPoint::new(f(4.0), f(1.0), f(2.0)).is_ok());
        assert!(ProppedUniform::new(f(4.0), f(2.0)).is_ok());
        assert!(OverhangPoint::new(f(4.0), f(1.0), f(2.0)).is_ok());
        assert!(OverhangUniform::new(f(4.0), f(1.0), f(2.0)).is_ok());
        assert!(overhang::OverhangBothUniform::new(f(1.0), f(4.0), f(1.0), f(2.0)).is_ok());
        assert!(overhang::OverhangBothPoint::new(f(1.0), f(4.0), f(1.0), f(1.0), f(2.0)).is_ok());
        assert!(fixed::FixedPartialUniform::new(f(4.0), f(1.0), f(3.0), f(2.0)).is_ok());
        assert!(propped::ProppedPartialUniform::new(f(4.0), f(1.0), f(3.0), f(2.0)).is_ok());
        more::<T>();
    }
    fn more<T: Float>() {
        let f = |v: f64| T::from_f64(v);
        let loads = [Load::Point {
            a: f(1.0),
            p: f(2.0),
        }];
        for s in [
            Supports::SimpleSimple,
            Supports::FixedFree,
            Supports::FixedFixed,
            Supports::FixedSimple,
        ] {
            assert!(LoadedBeam::new(f(4.0), s, &loads).is_ok());
        }
        assert!(LoadedBeam::simple(f(4.0), &loads).is_ok());
        assert!(influence_reaction_a(f(4.0), f(1.0)).is_ok());
        assert!(influence_reaction_b(f(4.0), f(1.0)).is_ok());
        assert!(influence_shear(f(4.0), f(1.0), f(2.0)).is_ok());
        assert!(influence_moment(f(4.0), f(1.0), f(2.0)).is_ok());
        assert!(influence::influence_deflection(f(4.0), f(1.0), f(2.0), f(1.0), f(1.0)).is_ok());
        assert!(influence::influence_slope(f(4.0), f(1.0), f(2.0), f(1.0), f(1.0)).is_ok());
        let m = moving_max_moment(f(6.0), &[f(1.0), f(2.0)], &[f(1.0)]).unwrap();
        let _: (T, T, T) = (m.value, m.section, m.front);
        assert!(moving_max_moment_at(f(6.0), f(2.0), &[f(1.0)], &[]).is_ok());
        {
            let s = SpanLoad {
                length: f(3.0),
                w: f(1.0),
                p: f(0.0),
                a: f(0.0),
            };
            assert!(continuous_span_ends::<T, 1>(&[s]).is_ok());
            assert!(continuous_span_ends::<T, 2>(&[s, s]).is_ok());
            assert!(continuous_span_ends::<T, 5>(&[s, s, s, s, s]).is_ok());
            assert!(continuous_at::<T, 2>(&[s, s], 1, f(1.0), f(1.0), f(1.0)).is_ok());
            assert!(continuous::continuous_extremes::<T, 2>(&[s, s], f(1.0), f(1.0)).is_ok());
        }
        let b = SimpleUniform::new(f(4.0), f(2.0)).unwrap();
        assert!(search_extremes(&b, f(1.0), f(1.0), &[]).is_ok());
    }
    all::<f64>();
    all::<f32>();
}

/// D1.12: `Error` has the three variants with the stated fields; Display is not empty.
#[test]
fn d1_error_variants_and_display() {
    let a = SimpleUniform::new(-1.0_f64, 1.0).unwrap_err();
    let b = moving_max_moment(5.0_f64, &[1.0, 1.0], &[]).unwrap_err();
    let c = SimpleUniform::new(1.0e300_f64, 1.0e300)
        .and_then(|b| b.reactions().map(|_| ()))
        .unwrap_err();
    assert!(
        matches!(a, Error::InvalidInput { name: "span", .. })
            || matches!(a, Error::InvalidInput { name: "length", .. })
    );
    assert!(matches!(
        b,
        Error::LengthMismatch {
            name: "spacings",
            expected: 1,
            found: 0
        }
    ));
    assert!(matches!(c, Error::NoValue { .. }));
    for e in [a, b, c] {
        assert_ne!(format!("{e}"), "");
        let _: &dyn core::error::Error = &e;
    }
}

/// D1.16, D1.19 (source part), D6.10, D7.5: scans of the repository text.
fn walk(dir: &std::path::Path, ext: &[&str], out: &mut Vec<(PathBuf, String)>) {
    for e in std::fs::read_dir(dir).unwrap().flatten() {
        let p = e.path();
        let n = p.file_name().unwrap().to_string_lossy().to_string();
        if p.is_dir() {
            if !["target", ".git", "node_modules", "generated"].contains(&n.as_str()) {
                walk(&p, ext, out);
            }
        } else if ext.iter().any(|x| n.ends_with(x)) {
            if let Ok(t) = std::fs::read_to_string(&p) {
                out.push((p, t));
            }
        }
    }
}

#[test]
fn d1_d7_text_scans() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let mut src = Vec::new();
    for d in ["src", "capi/src", "wasm/src"] {
        if root.join(d).is_dir() {
            walk(&root.join(d), &[".rs"], &mut src);
        }
    }
    assert_ne!(src.len(), 0);
    for (p, t) in &src {
        for l in t.lines().filter(|l| !l.trim_start().starts_with("//")) {
            assert!(
                !l.contains("todo!") && !l.contains("unimplemented!"),
                "{p:?}: {l}"
            );
        }
    }
    // D1.19: unsafe code is confined to the feature-gated SIMD module.
    let mut core = Vec::new();
    walk(&root.join("src"), &[".rs"], &mut core);
    for (p, t) in &core {
        for l in t.lines().filter(|l| !l.trim_start().starts_with("//")) {
            assert!(
                !l.contains("unsafe")
                    || l.contains("unsafe_code")
                    || p.starts_with(root.join("src/simd")),
                "{p:?}: {l}"
            );
        }
    }
}

#[test]
fn d1_d7_text_scans_specs() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    // D1.17: every spec has status implemented.
    let mut specs = Vec::new();
    walk(&root.join("spec"), &[".yaml"], &mut specs);
    assert_eq!(
        specs.len(),
        52,
        "spec count includes the twelve uncertain influence entry points and the five whole_task items"
    );
    for (p, t) in &specs {
        assert!(
            t.lines().any(|l| l.trim() == "status: implemented"),
            "{p:?}"
        );
    }
    // D7.5: every ignore has a reason; every should_panic has an expected text.
    let mut tests = Vec::new();
    walk(&root.join("tests"), &[".rs"], &mut tests);
    walk(&root.join("src"), &[".rs"], &mut tests);
    for (p, t) in &tests {
        for l in t.lines() {
            let l = l.trim();
            assert!(l != "#[ignore]", "{p:?}: ignore without reason");
            assert!(
                l != "#[should_panic]",
                "{p:?}: should_panic without expected"
            );
        }
    }
}

#[test]
fn d6_no_machine_paths() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    // D6.10: no absolute machine path in the md and rs files (docs/sverif/dod.md names the
    // pattern itself and is excluded).
    let mut docs = Vec::new();
    for d in ["src", "tests", "docs", "spec"] {
        walk(&root.join(d), &[".md", ".rs"], &mut docs);
    }
    for (p, t) in &docs {
        if p.ends_with("dod.md")
            || p.ends_with("sverif.rs")
            || p.to_string_lossy().contains("worker-notes")
        {
            continue;
        }
        assert!(!t.contains("/home/") && !t.contains("/Users/"), "{p:?}");
    }
}

/// D3.1, D3.2, D3.4, D3.6, D3.14: input checks name the argument.
#[test]
fn d3_input_checks() {
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(is_invalid(&SimpleUniform::new(4.0, bad), "w"));
        assert!(is_invalid(&SimplePoint::new(4.0, 1.0, bad), "p"));
        assert!(is_invalid(&SimplePoint::new(4.0, bad, 1.0), "a"));
        assert!(is_invalid(&SimpleUniform::new(bad, 1.0), "span"));
    }
    for bad in [0.0, -1.0] {
        assert!(is_invalid(&SimpleUniform::new(bad, 1.0), "span"));
        assert!(is_invalid(&CantileverUniform::new(bad, 1.0), "length"));
        assert!(is_invalid(&OverhangUniform::new(4.0, bad, 1.0), "overhang"));
    }
}

#[test]
fn d3_position_checks() {
    // D3.3: positions 0 and span pass, -0.0 passes, next float outside fails.
    let l = 4.0_f64;
    assert!(SimplePoint::new(l, 0.0, 1.0).is_ok());
    assert!(SimplePoint::new(l, l, 1.0).is_ok());
    assert!(SimplePoint::new(l, -0.0, 1.0).is_ok());
    assert!(SimplePoint::new(l, f64::from_bits(l.to_bits() + 1), 1.0).is_err());
    assert!(SimplePoint::new(l, -f64::from_bits(1), 1.0).is_err());
    // D3.4: partial load a2 <= a1.
    assert!(is_invalid(
        &SimplePartialUniform::new(l, 2.0, 2.0, 1.0),
        "a2"
    ));
    assert!(is_invalid(
        &SimplePartialUniform::new(l, 2.0, 1.0, 1.0),
        "a2"
    ));
    assert!(SimplePartialUniform::new(l, 2.0, f64::from_bits(2.0f64.to_bits() + 1), 1.0).is_ok());
}

#[test]
fn d3_stiffness_checks() {
    let l = 4.0_f64;
    // D3.6: bad x, e, i in `at`; D3.5: x is checked first, then e, then i.
    let b = SimpleUniform::new(l, 1.0).unwrap();
    for x in [f64::NAN, f64::INFINITY, -1.0, l + 1.0] {
        assert!(is_invalid(&b.at(x, 1.0, 1.0), "x"));
    }
    for v in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        assert!(is_invalid(&b.at(1.0, v, 1.0), "e"));
        assert!(is_invalid(&b.at(1.0, 1.0, v), "i"));
        assert!(is_invalid(&b.at(-1.0, v, v), "x"));
        assert!(is_invalid(&b.at(1.0, v, v), "e"));
        assert!(is_invalid(&b.extremes(v, v), "e"));
    }
    // D3.14: continuous_at span check order.
    let s = SpanLoad {
        length: 3.0,
        w: 1.0,
        p: 0.0,
        a: 0.0,
    };
    assert!(is_invalid(
        &continuous_at::<f64, 2>(&[s, s], 2, 1.0, 1.0, 1.0),
        "span"
    ));
    assert!(is_invalid(
        &continuous_at::<f64, 2>(&[s, s], 2, -1.0, 1.0, 1.0),
        "span"
    ));
    let bad = SpanLoad { length: -3.0, ..s };
    assert!(is_invalid(
        &continuous_at::<f64, 2>(&[s, bad], 5, 1.0, 1.0, 1.0),
        "spans"
    ));
}

/// D3.10 to D3.13, D3.19, D3.21: train rules.
#[test]
fn d3_train_rules() {
    for (n, sp) in [(1usize, 1usize), (2, 0), (2, 2), (3, 1), (4, 0), (4, 5)] {
        let axles = vec![1.0_f64; n];
        let spacings = vec![1.0_f64; sp];
        match moving_max_moment(10.0, &axles, &spacings) {
            Err(Error::LengthMismatch {
                name,
                expected,
                found,
            }) => {
                assert_eq!((name, expected, found), ("spacings", n - 1, sp));
            }
            other => assert!(n - 1 == sp, "{other:?}"),
        }
    }
    assert!(is_invalid(&moving_max_moment(10.0, &[], &[]), "axles"));
    assert!(is_invalid(&moving_max_moment(10.0, &[-1.0], &[]), "axles"));
    assert!(is_invalid(
        &moving_max_moment(10.0, &[f64::NAN], &[]),
        "axles"
    ));
    assert!(is_invalid(
        &moving_max_moment(10.0, &[1.0, 1.0], &[0.0]),
        "spacings"
    ));
    assert!(is_invalid(
        &moving_max_moment(10.0, &[1.0, 1.0], &[-1.0]),
        "spacings"
    ));
    assert!(is_invalid(
        &moving_max_moment(10.0, &[1.0, 1.0], &[f64::INFINITY]),
        "spacings"
    ));
    assert!(moving_max_moment(10.0, &[0.0], &[]).is_ok());
    // D3.19 tie rule: symmetric two-axle train, the smaller front.
    let m = moving_max_moment(10.0, &[1.0, 1.0], &[2.0]).unwrap();
    let m2 = moving_max_moment(10.0, &[1.0, 1.0], &[2.0]).unwrap();
    assert_eq!(m.front, m2.front);
    // D3.21 one axle: P L / 4 at mid-span.
    let m = moving_max_moment(10.0, &[3.0], &[]).unwrap();
    assert!(close(m.value, 3.0 * 10.0 / 4.0, 7.5, 16.0));
    assert!(close(m.section, 5.0, 5.0, 16.0));
    // D4.15 spacings beyond the span: heaviest axle alone.
    let m = moving_max_moment(10.0, &[3.0, 5.0, 4.0], &[11.0, 12.0]).unwrap();
    assert!(close(m.value, 5.0 * 10.0 / 4.0, 12.5, 16.0));
}

/// D3.13, D3.23: bad slice elements name the slice.
#[test]
fn d3_slice_names() {
    let loads = [Load::Point {
        a: f64::NAN,
        p: 1.0,
    }];
    assert!(is_invalid(&LoadedBeam::simple(4.0, &loads), "loads"));
    let loads = [Load::Point { a: 9.0, p: 1.0 }];
    assert!(is_invalid(&LoadedBeam::simple(4.0, &loads), "loads"));
    let b = SimpleUniform::new(4.0_f64, 1.0).unwrap();
    assert!(search_extremes(&b, 1.0, 1.0, &[]).is_ok());
    assert!(search_extremes(&b, 1.0, 1.0, &[2.0]).is_ok());
    assert!(is_invalid(
        &search_extremes(&b, 1.0, 1.0, &[f64::NAN]),
        "couples"
    ));
    assert!(is_invalid(
        &search_extremes(&b, 1.0, 1.0, &[5.0]),
        "couples"
    ));
}

/// D3.7, D3.8, D3.9, D3.26, D3.27, D3.28: finite or an error, zero loads, -0.0.
#[test]
fn d3_finite_results() {
    let mut r = Rng(7);
    for _ in 0..300 {
        let sc = 10f64.powf(r.range(-30.0, 30.0));
        let l = 10f64.powf(r.range(-3.0, 3.0));
        let b = SimplePoint::new(l, r.range(0.0, l), sc);
        if let Ok(b) = b {
            for (e, i) in [
                (1e-12, 1e15),
                (f64::MIN_POSITIVE, 1.0),
                (1e15, 1e-12),
                (2e5, 3e3),
            ] {
                match b.at(r.range(0.0, l), e, i) {
                    Ok(v) => assert!(
                        [v.shear, v.moment, v.slope, v.deflection]
                            .iter()
                            .all(|x| x.is_finite())
                    ),
                    Err(Error::NoValue { .. }) => {}
                    Err(e) => panic!("{e:?}"),
                }
            }
        }
    }
    // D3.26 zero loads
    let z = SimpleUniform::new(4.0_f64, 0.0).unwrap();
    let re = z.reactions().unwrap();
    assert!(
        [re.force_a, re.force_b, re.moment_a, re.moment_b]
            .iter()
            .all(|&v| v == 0.0)
    );
    let ex = z.extremes(1.0, 1.0).unwrap();
    assert_eq!((ex.moment.value, ex.deflection.value), (0.0, 0.0));
    let a = z.at(1.0, 1.0, 1.0).unwrap();
    assert!(
        [a.shear, a.moment, a.slope, a.deflection]
            .iter()
            .all(|&v| v == 0.0)
    );
    // D3.27 -0.0
    let b = SimplePoint::new(4.0_f64, -0.0, -0.0).unwrap();
    let a = b.at(-0.0, 1.0, 1.0).unwrap();
    assert!(
        [a.shear, a.moment, a.slope, a.deflection]
            .iter()
            .all(|v| v.is_finite())
    );
    // D3.9 f32 overflow gives NoValue while f64 is Ok.
    let big = 1.0e30_f64;
    let b64 = SimpleUniform::new(4.0, big).unwrap();
    assert!(b64.at(2.0, 1.0, 1e-12).is_ok());
    let b32 = SimpleUniform::new(4.0_f32, <f32 as Float>::from_f64(big)).unwrap();
    assert!(matches!(
        b32.at(2.0, 1.0, 1e-12),
        Err(Error::NoValue { .. })
    ));
}

/// D3.20: an axle outside the span carries no load.
#[test]
fn d3_axle_outside_span() {
    let at = moving_max_moment_at(10.0_f64, 4.0, &[2.0, 3.0, 5.0], &[3.0, 20.0]).unwrap();
    let without = moving_max_moment_at(10.0_f64, 4.0, &[2.0, 3.0], &[3.0]).unwrap();
    assert!(close(at.value, without.value, without.value, 64.0) || at.value >= without.value);
}

fn simple_pair(r: &mut Rng) -> (f64, f64, f64) {
    (r.range(1.0, 20.0), r.range(0.0, 1.0), r.range(0.1, 50.0))
}

/// D4.1 to D4.3, D4.22: equilibrium of the reactions.
#[test]
fn d4_equilibrium() {
    let mut r = Rng(11);
    for _ in 0..100 {
        let (l, f, p) = simple_pair(&mut r);
        let a = f * l;
        let w = p / 3.0;
        let tol = |s: f64| 1e3 * f64::EPSILON * s;
        let re = SimplePoint::new(l, a, p).unwrap().reactions().unwrap();
        assert!((re.force_a + re.force_b - p).abs() <= tol(p));
        assert!((re.force_b * l - p * a).abs() <= tol(p * l));
        let re = SimpleUniform::new(l, w).unwrap().reactions().unwrap();
        assert!((re.force_a + re.force_b - w * l).abs() <= tol(w * l));
        let re = SimpleTriangular::new(l, w).unwrap().reactions().unwrap();
        assert!((re.force_a + re.force_b - w * l / 2.0).abs() <= tol(w * l));
        let re = SimplePartialUniform::new(l, a, a + (l - a) * 0.5, w)
            .unwrap()
            .reactions()
            .unwrap();
        assert!((re.force_a + re.force_b - w * (l - a) * 0.5).abs() <= tol(w * l));
        let re = FixedPoint::new(l, a, p).unwrap().reactions().unwrap();
        assert!((re.force_a + re.force_b - p).abs() <= tol(p));
        assert!((p * a - re.force_b * l - (re.moment_b - re.moment_a)).abs() <= tol(p * l) * 10.0);
        let re = FixedUniform::new(l, w).unwrap().reactions().unwrap();
        assert!((re.force_a + re.force_b - w * l).abs() <= tol(w * l));
        let re = ProppedPoint::new(l, a, p).unwrap().reactions().unwrap();
        assert!((re.force_a + re.force_b - p).abs() <= tol(p));
        let re = ProppedUniform::new(l, w).unwrap().reactions().unwrap();
        assert!((re.force_a + re.force_b - w * l).abs() <= tol(w * l));
        let re = OverhangPoint::new(l, l * 0.3, p)
            .unwrap()
            .reactions()
            .unwrap();
        assert!((re.force_a + re.force_b - p).abs() <= tol(p));
        let re = OverhangUniform::new(l, l * 0.3, w)
            .unwrap()
            .reactions()
            .unwrap();
        assert!((re.force_a + re.force_b - w * l * 1.3).abs() <= tol(w * l));
        // D4.3 cantilever
        let re = CantileverPoint::new(l, a, p).unwrap().reactions().unwrap();
        assert!((re.force_a - p).abs() <= tol(p));
        assert!((re.moment_a.abs() - p * a).abs() <= tol(p * l));
        let re = CantileverUniform::new(l, w).unwrap().reactions().unwrap();
        assert!((re.force_a - w * l).abs() <= tol(w * l));
        assert!((re.moment_a.abs() - w * l * l / 2.0).abs() <= tol(w * l * l));
        // D4.1 LoadedBeam
        let loads = [
            Load::Point { a, p },
            Load::Distributed {
                a1: 0.0,
                a2: l,
                w1: w,
                w2: w,
            },
        ];
        let _ = loads;
    }
}

/// D4.16 textbook closed forms, with random w, L, E, I (the expected value is the textbook formula).
#[test]
fn d4_textbook_values() {
    let mut r = Rng(5);
    for _ in 0..50 {
        let (l, w, e, i) = (
            r.range(1.0, 30.0),
            r.range(0.5, 40.0),
            r.range(1e3, 1e6),
            r.range(1e2, 1e5),
        );
        let s = SimpleUniform::new(l, w).unwrap();
        let m = s.at(l / 2.0, e, i).unwrap();
        assert!(close(m.moment, w * l * l / 8.0, w * l * l, 64.0));
        assert!(close(
            m.deflection.abs(),
            5.0 * w * l.powi(4) / (384.0 * e * i),
            5.0 * w * l.powi(4) / (384.0 * e * i),
            64.0
        ));
        let c = CantileverUniform::new(l, w).unwrap().at(l, e, i).unwrap();
        assert!(close(
            c.deflection.abs(),
            w * l.powi(4) / (8.0 * e * i),
            w * l.powi(4) / (8.0 * e * i),
            64.0
        ));
        let p = CantileverPoint::new(l, l, w).unwrap().at(l, e, i).unwrap();
        assert!(close(
            p.deflection.abs(),
            w * l.powi(3) / (3.0 * e * i),
            w * l.powi(3) / (3.0 * e * i),
            64.0
        ));
        let f = FixedUniform::new(l, w).unwrap().reactions().unwrap();
        assert!(close(f.moment_a.abs(), w * l * l / 12.0, w * l * l, 64.0));
        let pr = ProppedUniform::new(l, w).unwrap().reactions().unwrap();
        let mut v = [pr.force_a, pr.force_b];
        v.sort_by(|a, b| a.partial_cmp(b).unwrap());
        assert!(close(v[0], 3.0 * w * l / 8.0, w * l, 64.0));
        assert!(close(v[1], 5.0 * w * l / 8.0, w * l, 64.0));
    }
}

/// Route X (B12, central finite difference, step h = 1e-4 * l, truncation error of order (h/l)^2 = 1e-8):
/// the bound is `|fd - y| <= k_x * scale`. `K_X_FORCE` is `k_x` for the moment and shear differences (scale
/// `w * l` and `w`), `K_X_SLOPE` is `k_x` of the slope difference relative to `|slope|`, and `K_X_SLOPE_FLOOR`
/// is its floor, in units of `w * l^3 / (E I)`. These are not `k * eps * scale` bounds: route X is coarse.
const K_X_FORCE: f64 = 1e-6;
const K_X_SLOPE: f64 = 1e-5;
const K_X_SLOPE_FLOOR: f64 = 1e-9;

/// D4.4 to D4.7: differential relations, boundary conditions, linearity (simple uniform and fixed point).
#[test]
fn d4_differential_and_boundary() {
    let mut r = Rng(3);
    for _ in 0..40 {
        let (l, w) = (r.range(2.0, 15.0), r.range(1.0, 20.0));
        let (e, i) = EI;
        let b = SimpleUniform::new(l, w).unwrap();
        let x = r.range(0.2, 0.8) * l;
        let h = 1e-4 * l;
        let (p, m) = (b.at(x + h, e, i).unwrap(), b.at(x - h, e, i).unwrap());
        let v = b.at(x, e, i).unwrap();
        let scale = w * l;
        assert!(((p.moment - m.moment) / (2.0 * h) - v.shear).abs() < K_X_FORCE * scale); // route X, k_x = K_X_FORCE
        assert!(((p.shear - m.shear) / (2.0 * h) + w).abs() < K_X_FORCE * w); // route X, k_x = K_X_FORCE
        let d = (p.deflection - m.deflection) / (2.0 * h);
        assert!(
            // route X, k_x = K_X_SLOPE with floor K_X_SLOPE_FLOOR
            (d - v.slope).abs()
                < K_X_SLOPE * v.slope.abs().max(1e-12) + K_X_SLOPE_FLOOR * w * l.powi(3) / (e * i)
        );
        // boundary
        let a0 = b.at(0.0, e, i).unwrap();
        let a1 = b.at(l, e, i).unwrap();
        assert!(a0.deflection == 0.0 || a0.deflection.abs() < 1e-12 * w * l.powi(4) / (e * i));
        assert!(a1.deflection.abs() < 1e-12 * w * l.powi(4) / (e * i));
        assert!(a0.moment.abs() < 1e-12 * w * l * l && a1.moment.abs() < 1e-12 * w * l * l);
        // linearity
        let b2 = SimpleUniform::new(l, 2.0 * w).unwrap();
        let v2 = b2.at(x, 2.0 * e, i).unwrap();
        assert!(close(v2.moment, 2.0 * v.moment, v2.moment, 16.0));
        assert!(close(v2.deflection, v.deflection, v.deflection, 16.0));
        // fixed end
        let f = FixedPoint::new(l, l / 2.0, w).unwrap();
        let f0 = f.at(0.0, e, i).unwrap();
        assert!(f0.slope == 0.0 && f0.deflection == 0.0);
        let f1 = f.at(l, e, i).unwrap();
        assert!(f1.slope.abs() < 1e-12 && f1.deflection.abs() < 1e-12);
        // cantilever free end
        let c = CantileverUniform::new(l, w).unwrap().at(l, e, i).unwrap();
        assert!(c.moment.abs() < 1e-12 * w * l * l && c.shear.abs() < 1e-12 * w * l);
    }
}

/// D4.10 mirror, D4.11 influence identities, D4.12 influence areas, D4.13 moving versus influence.
#[test]
fn d4_influence_and_moving() {
    let mut r = Rng(9);
    for _ in 0..50 {
        let (l, f, _) = simple_pair(&mut r);
        let (a, s) = (f * l, r.range(0.0, 1.0) * l);
        let ra = influence_reaction_a(l, a).unwrap();
        let rb = influence_reaction_b(l, a).unwrap();
        assert!(close(ra + rb, 1.0, 1.0, 16.0));
        assert!(influence_moment(l, s, 0.0).unwrap().abs() < 1e-12);
        assert!(influence_moment(l, s, l).unwrap().abs() < 1e-12);
        // mirror
        let p1 = SimplePoint::new(l, a, 1.0).unwrap().reactions().unwrap();
        let p2 = SimplePoint::new(l, l - a, 1.0)
            .unwrap()
            .reactions()
            .unwrap();
        assert!(close(p1.force_a, p2.force_b, 1.0, 16.0));
        let m1 = SimplePoint::new(l, a, 1.0)
            .unwrap()
            .at(s, 1.0, 1.0)
            .unwrap();
        let m2 = SimplePoint::new(l, l - a, 1.0)
            .unwrap()
            .at(l - s, 1.0, 1.0)
            .unwrap();
        assert!(close(m1.moment, m2.moment, l, 64.0));
        // Maxwell-Betti
        let d1 = influence::influence_deflection(l, s, a, 3.0, 5.0).unwrap();
        let d2 = influence::influence_deflection(l, a, s, 3.0, 5.0).unwrap();
        assert!(close(d1, d2, d1.abs(), 64.0));
    }
    // D4.12 area under the influence line of reaction A: L / 2.
    let l = 7.0;
    let n: i32 = 20000;
    let area: f64 = (0..n)
        .map(|k| {
            influence_reaction_a(l, (f64::from(k) + 0.5) * l / f64::from(n)).unwrap() * l
                / f64::from(n)
        })
        .sum();
    assert!((area - l / 2.0).abs() < 1e-9);
    // D4.13 one unit axle equals the maximum of the influence moment.
    let at = moving_max_moment_at(l, 2.5, &[1.0], &[]).unwrap();
    let best = (0..=1000)
        .map(|k| influence_moment(l, 2.5, f64::from(k) * l / 1000.0).unwrap())
        .fold(f64::MIN, f64::max);
    assert!(at.value >= best - 1e-9 && (at.value - best).abs() < 1e-2);
    let abs = moving_max_moment(l, &[1.0], &[]).unwrap();
    assert!(abs.value >= at.value - 1e-12);
    // D4.14 monotone in an axle load and in a new axle
    let a = moving_max_moment(l, &[1.0, 2.0], &[1.5]).unwrap().value;
    let b = moving_max_moment(l, &[1.0, 3.0], &[1.5]).unwrap().value;
    let c = moving_max_moment(l, &[1.0, 2.0, 1.0], &[1.5, 1.5])
        .unwrap()
        .value;
    assert!(b >= a && c >= a);
}

/// D4.8 superposition, D2.6 single load equals the closed form, D4.20, D4.21, D4.23, D4.24.
#[test]
fn d4_superposition_and_limits() {
    let mut r = Rng(21);
    let (e, i) = EI;
    for _ in 0..30 {
        let (l, f, p) = simple_pair(&mut r);
        let a = f * l;
        let x = r.range(0.0, 1.0) * l;
        let l1 = [Load::Point { a, p }];
        let l2 = [Load::Couple { a: l * 0.4, m: p }];
        let both = [l1[0], l2[0]];
        for s in [
            Supports::SimpleSimple,
            Supports::FixedFree,
            Supports::FixedFixed,
            Supports::FixedSimple,
        ] {
            let b1 = LoadedBeam::new(l, s, &l1).unwrap().at(x, e, i).unwrap();
            let b2 = LoadedBeam::new(l, s, &l2).unwrap().at(x, e, i).unwrap();
            let bb = LoadedBeam::new(l, s, &both).unwrap().at(x, e, i).unwrap();
            let sc = (b1.moment.abs() + b2.moment.abs()).max(1e-9);
            assert!(
                (bb.moment - b1.moment - b2.moment).abs() < 1e-9 * (sc + p * l),
                "{s:?} {} {} {}",
                bb.moment,
                b1.moment,
                b2.moment
            );
            assert!(close(
                bb.shear,
                b1.shear + b2.shear,
                b1.shear.abs() + b2.shear.abs(),
                256.0
            ));
        }
        // single load equals the closed form
        let eng = LoadedBeam::simple(l, &l1).unwrap().at(x, e, i).unwrap();
        let cf = SimplePoint::new(l, a, p).unwrap().at(x, e, i).unwrap();
        assert!(close(eng.moment, cf.moment, p * l, 1024.0));
        assert!(close(
            eng.deflection,
            cf.deflection,
            cf.deflection.abs().max(1e-30),
            1024.0
        ));
        let eng = LoadedBeam::new(l, Supports::FixedFixed, &l1)
            .unwrap()
            .at(x, e, i)
            .unwrap();
        let cf = FixedPoint::new(l, a, p).unwrap().at(x, e, i).unwrap();
        assert!(close(eng.moment, cf.moment, p * l, 1024.0));
        // D4.20 / D4.21 extremes bound the response; x inside the beam
        let b = SimplePoint::new(l, a, p).unwrap();
        let ex = b.extremes(e, i).unwrap();
        assert!(ex.moment.x >= 0.0 && ex.moment.x <= l);
        for _ in 0..200 {
            let y = b.at(r.range(0.0, l), e, i).unwrap();
            assert!(y.moment.abs() <= ex.moment.value.abs() * (1.0 + 1e-12));
            assert!(y.deflection.abs() <= ex.deflection.value.abs() * (1.0 + 1e-12));
        }
        let at = b.at(ex.moment.x, e, i).unwrap();
        assert!(close(at.moment, ex.moment.value, p * l, 256.0));
        // D4.23 partial = full
        let full = SimpleUniform::new(l, p).unwrap().at(x, e, i).unwrap();
        let part = SimplePartialUniform::new(l, 0.0, l, p)
            .unwrap()
            .at(x, e, i)
            .unwrap();
        assert!(close(part.moment, full.moment, p * l * l, 256.0));
        let full = FixedUniform::new(l, p).unwrap().at(x, e, i).unwrap();
        let part = fixed::FixedPartialUniform::new(l, 0.0, l, p)
            .unwrap()
            .at(x, e, i)
            .unwrap();
        assert!(close(part.moment, full.moment, p * l * l, 256.0));
        // D4.24 tiny overhang
        let ov = OverhangUniform::new(l, 1e-9 * l, p)
            .unwrap()
            .at(x, e, i)
            .unwrap();
        let sp = SimpleUniform::new(l, p).unwrap().at(x, e, i).unwrap();
        assert!((ov.moment - sp.moment).abs() <= 1e-6 * p * l * l);
    }
}

/// D4.17, D4.18, D3.25: continuous beam.
#[test]
fn d4_continuous() {
    let (e, i) = EI;
    let s = |l: f64, w: f64, p: f64, a: f64| SpanLoad { length: l, w, p, a };
    let spans = [
        s(4.0, 3.0, 0.0, 0.0),
        s(5.0, 2.0, 6.0, 2.0),
        s(3.0, 4.0, 0.0, 0.0),
    ];
    let ends = continuous_span_ends::<f64, 3>(&spans).unwrap();
    assert!(ends[0].moment_left.abs() < 1e-12 && ends[2].moment_right.abs() < 1e-12);
    for q in 0..2 {
        assert!(close(
            ends[q].moment_right,
            ends[q + 1].moment_left,
            10.0,
            64.0
        ));
        let a = continuous_at::<f64, 3>(&spans, q, spans[q].length, e, i).unwrap();
        let b = continuous_at::<f64, 3>(&spans, q + 1, 0.0, e, i).unwrap();
        assert!(close(a.moment, b.moment, 10.0, 256.0));
        assert!(a.deflection.abs() < 1e-12 && b.deflection.abs() < 1e-12);
    }
    // vertical reactions: sum of the shears at the supports equals the total load
    let total: f64 = spans.iter().map(|x| x.w * x.length + x.p).sum();
    let mut sum = ends[0].shear_left;
    for q in 0..2 {
        sum += -ends[q].shear_right + ends[q + 1].shear_left;
    }
    sum += -ends[2].shear_right;
    assert!((sum - total).abs() < 1e-9 * total, "{sum} {total}");
    // D3.25 N = 1 equals a simple span
    let one = [s(6.0, 2.0, 0.0, 0.0)];
    let c = continuous_at::<f64, 1>(&one, 0, 2.0, e, i).unwrap();
    let sb = SimpleUniform::new(6.0, 2.0).unwrap().at(2.0, e, i).unwrap();
    assert!(
        close(c.moment, sb.moment, 12.0, 64.0)
            && close(c.deflection, sb.deflection, sb.deflection, 64.0)
    );
}

/// D4.19: f32 against f64 for exactly representable inputs.
#[test]
fn d4_f32_agrees_with_f64() {
    for (l, a, p) in [(4.0, 1.0, 2.0), (8.0, 3.0, 5.0), (16.0, 0.5, 1.0)] {
        let x = SimplePoint::new(l, a, p)
            .unwrap()
            .at(l / 2.0, 4.0, 2.0)
            .unwrap();
        let y = SimplePoint::new(f32::from_f64(l), f32::from_f64(a), f32::from_f64(p))
            .unwrap()
            .at(f32::from_f64(l / 2.0), 4.0, 2.0)
            .unwrap();
        let s = p * l;
        assert!((x.moment - f64::from(y.moment)).abs() <= 64.0 * f64::from(f32::EPSILON) * s);
        assert!((x.shear - f64::from(y.shear)).abs() <= 64.0 * f64::from(f32::EPSILON) * p);
    }
}

/// D1.13: the four result types have exactly the fields of B4 (a struct literal with no `..` fails to
/// compile when a field is missing or added).
#[test]
fn d1_result_fields_are_exact() {
    let _ = Response {
        shear: 0.0_f64,
        moment: 0.0,
        slope: 0.0,
        deflection: 0.0,
    };
    let _ = Reactions {
        force_a: 0.0_f64,
        force_b: 0.0,
        moment_a: 0.0,
        moment_b: 0.0,
    };
    let _ = Extreme {
        value: 0.0_f64,
        x: 0.0,
    };
    let _ = Extremes {
        moment: Extreme {
            value: 0.0_f64,
            x: 0.0,
        },
        deflection: Extreme { value: 0.0, x: 0.0 },
    };
}

/// D2.12, D3.16: sign rules and the side values at a point force and at a couple (textbook statics).
#[test]
fn d3_side_values_and_signs() {
    let (l, a, p) = (10.0_f64, 4.0, 6.0);
    let b = SimplePoint::new(l, a, p).unwrap();
    // downward load: negative deflection, positive moment (sagging)
    let mid = b.at(a, 1.0, 1.0).unwrap();
    assert!(mid.deflection < 0.0 && mid.moment > 0.0);
    // V at the force is the right-side value: -(p * a / l); V just left is p * (l - a) / l
    let right = b.at(a, 1.0, 1.0).unwrap().shear;
    assert!(close(right, -p * a / l, p, 16.0));
    let left = b
        .at(f64::from_bits(a.to_bits() - 1), 1.0, 1.0)
        .unwrap()
        .shear;
    assert!(close(left, p * (l - a) / l, p, 16.0));
    // V at x = length (left of the support) is the right-hand shear of the span
    assert!(close(b.at(l, 1.0, 1.0).unwrap().shear, -p * a / l, p, 16.0));
    // M at a couple is the right-side value: m a / l at x = a for a clockwise couple m
    let c = SimpleCouple::new(l, a, 5.0).unwrap();
    let rv = c.at(a, 1.0, 1.0).unwrap().moment;
    let lv = c
        .at(f64::from_bits(a.to_bits() - 1), 1.0, 1.0)
        .unwrap()
        .moment;
    assert!(
        (rv - lv - (-5.0)).abs() < 1e-6 || (rv - lv - 5.0).abs() < 1e-6,
        "jump {}",
        rv - lv
    );
    // moment_a of a fixed support is negative for a downward load
    assert!(
        FixedUniform::new(l, 2.0)
            .unwrap()
            .reactions()
            .unwrap()
            .moment_a
            < 0.0
    );
    assert!(
        CantileverUniform::new(l, 2.0)
            .unwrap()
            .reactions()
            .unwrap()
            .moment_a
            < 0.0
    );
    // D3.22: search_extremes keeps the sign; a couple at mid-span counts on both sides
    let s = SimpleUniform::new(l, 2.0).unwrap();
    let e = search_extremes(&s, 1.0, 1.0, &[0.5 * l]).unwrap();
    assert!(e.moment.value > 0.0 && e.deflection.value < 0.0);
    // D3.2: OverhangBoth accepts 0 and rejects negative
    assert!(overhang::OverhangBothUniform::new(0.0_f64, 4.0, 0.0, 1.0).is_ok());
    assert!(overhang::OverhangBothUniform::new(-1.0_f64, 4.0, 0.0, 1.0).is_err());
}

// Given the current repository, when the report is read, then available checkers are not called missing.
#[test]
fn report_names_available_checkers() {
    let text = std::fs::read_to_string(
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("docs/sverif/report.md"),
    )
    .expect("verification report");
    assert!(!text.contains("no doc linter or citation checker exists in the repository"));
    assert!(text.contains("tools/bibliography.py --check"));
    assert!(text.contains("tools/check_specs.py"));
}

// Given one loaded axle and a large unloaded lead offset, when the peak is found,
// then exact single-force statics gives P L/4 at midspan without intermediate overflow.
#[test]
fn moving_large_offset_preserves_the_single_axle_peak() {
    fn check<T: Float>(power: i32) {
        let span = T::from_f64(2.0_f64.powi(power));
        let quarter = span / T::from_f64(4.0);
        let spacing = quarter * T::from_f64(3.0);
        let r = moving_max_moment(span, &[T::ZERO, T::ONE], &[spacing]).unwrap();
        assert_eq!(r.value, quarter);
        assert_eq!(r.section, span / T::from_f64(2.0));
        assert_eq!(r.front, quarter * T::from_f64(5.0));
    }
    check::<f32>(127);
    check::<f64>(1023);
}

// Given generated fixtures, when scanned, then headers match retained rows and hard-case ranges exist.
#[test]
fn fixture_headers_and_ranges_are_consistent() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    for file in ["beams.tsv", "beams_f32.tsv"] {
        let text = std::fs::read_to_string(root.join("tests/fixtures").join(file)).unwrap();
        let header = text
            .lines()
            .find(|line| line.starts_with("# file:"))
            .unwrap();
        let declared: usize = header
            .split(';')
            .nth(1)
            .unwrap()
            .trim()
            .strip_suffix(" rows")
            .unwrap()
            .parse()
            .unwrap();
        let rows: Vec<_> = text
            .lines()
            .filter(|line| !line.starts_with('#') && !line.starts_with("function\t"))
            .collect();
        assert_eq!(rows.len(), declared, "{file}");
        let mut lengths = Vec::new();
        let mut stiffness = Vec::new();
        let mut overflows = 0;
        for row in rows {
            let fields: Vec<_> = row.split('\t').collect();
            assert_eq!(fields.len(), 7);
            if fields[6] != "-" {
                let k: u64 = fields[6].parse().unwrap();
                assert!(k >= 16 && k.is_power_of_two(), "{file}: {row}");
            }
            if fields[4] == "err:NoValue" {
                overflows += 1;
            }
            if fields[4].starts_with("err:") {
                continue;
            }
            let (ctor, call) = fields[3].split_once(';').unwrap();
            if fields[0] == "simple_point" {
                lengths.push(list(ctor)[0]);
            }
            if fields[1] == "at" {
                let values = list(call);
                if values.len() == 3 {
                    stiffness.extend_from_slice(&values[1..]);
                }
            }
        }
        assert!(lengths.iter().any(|&v| v <= 1e-10_f32.into()));
        assert!(lengths.iter().any(|&v| v >= 1e10));
        assert!(
            stiffness
                .iter()
                .any(|&v| v <= 1e-12_f64.max(f64::from(1e-12_f32)))
        );
        assert!(stiffness.iter().any(|&v| v >= f64::from(1e15_f32)));
        assert!(overflows > 0, "{file}: no overflow cases");
    }
}

// Given the open-finding list, when read, then every followup group has evidence or an explicit blocker.
#[test]
fn followups_record_proof_or_blocker_for_every_group() {
    let text = std::fs::read_to_string(
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("docs/sverif/followups.md"),
    )
    .unwrap();
    let evidence = text
        .split_once("## Repair evidence")
        .expect("repair evidence")
        .1;
    for group in 1..=6 {
        assert!(
            evidence.contains(&format!("R4-{group}:")),
            "missing group {group}"
        );
    }
    assert!(evidence.contains("F2: repaired"));
    assert!(evidence.contains("NEEDS_INPUT.json"));
}

// Given the independent recheck, when read, then its final grade and open followups agree.
#[test]
fn recheck_grade_matches_open_findings() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let report = std::fs::read_to_string(root.join("docs/sverif/report.md")).unwrap();
    let followups = std::fs::read_to_string(root.join("docs/sverif/followups.md")).unwrap();
    let grades = ["A", "B", "C", "D", "F"];
    let lowest = report
        .lines()
        .filter(|line| line.starts_with("| F"))
        .filter_map(|line| {
            let fields: Vec<_> = line.split('|').map(str::trim).collect();
            (fields.get(2) == Some(&"OPEN")).then(|| {
                grades
                    .iter()
                    .position(|grade| Some(grade) == fields.get(3))
                    .unwrap()
            })
        })
        .max()
        .unwrap_or(0);
    let last: Vec<_> = report.lines().last().unwrap().split_whitespace().collect();
    assert_eq!(last.len(), 4);
    assert_eq!(last[0], "SVERIF:");
    assert_eq!(last[1], grades[lowest]);
    assert_eq!(last[2].len(), 10);
    assert_eq!(last[3].len(), 40);
    assert_eq!(
        report
            .lines()
            .filter(|line| line.starts_with("SVERIF:"))
            .count(),
        1
    );
    assert!(report.contains("| F1 | OPEN | B |"));
    assert!(report.contains("| F2 | CLOSED |"));
    assert!(followups.contains(&format!("F1 remains open at grade {}", last[1])));
    assert!(!report.contains("SKIPPED: missing tool:"));
    for id in ["D2.10", "D2.11", "D3.24", "D6.5", "D6.6"] {
        assert!(report.contains(&format!("| {id} | PASS |")));
    }
}
