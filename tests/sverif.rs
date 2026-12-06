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
                for (j, v) in y.iter().enumerate().take(r.o.len()) {
                    let (v, o, s) = (v.to_f64(), r.o[j], r.scale[j]);
                    if s.is_finite() && ((v - o).abs().is_nan() || (v - o).abs() > r.k * eps * s) {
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
