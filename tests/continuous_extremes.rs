//! Replay and route P checks for `continuous_extremes`.
//! The data files are made by `tools/oracle/gen_continuous_extremes.py` (columns as `beams.tsv`).

use ricemath_beams::continuous::{continuous_at, continuous_extremes};
use ricemath_beams::{
    Beam, Error, Float, Reactions, Response, SimplePoint, SimpleUniform, SpanLoad, search_extremes,
};

/// Route P (property check against `search_extremes` on f64): the bound is `|g - w| <= k_p * scale`
/// with `k_p = K_P`, the relative multiplier of the scale (about 4500 eps for f64).
const K_P: f64 = 1e-12;

const F64_DATA: &str = include_str!("data/continuous_extremes.tsv");
const F32_DATA: &str = include_str!("data/continuous_extremes_f32.tsv");

struct Row {
    case: String,
    spans: Vec<f64>,
    e_i: Vec<f64>,
    o: Result<Vec<f64>, String>,
    scale: Vec<f64>,
    k: f64,
}

fn list(field: &str) -> Vec<f64> {
    if field == "-" {
        return Vec::new();
    }
    field
        .split(',')
        .map(|v| {
            v.parse()
                .unwrap_or_else(|e| panic!("bad number {v:?}: {e}"))
        })
        .collect()
}

fn parse(text: &str) -> Vec<Row> {
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    assert_eq!(
        lines.next(),
        Some("function\twhat\tcase\targs\to\tscale\tk"),
        "column line"
    );
    lines
        .map(|line| {
            let f: Vec<&str> = line.split('\t').collect();
            assert_eq!(f.len(), 7, "bad row {line:?}");
            let (a, b) = f[3].split_once(';').expect("args need ';'");
            Row {
                case: format!("{} {}", f[1], f[2]),
                spans: list(a),
                e_i: list(b),
                o: match f[4].strip_prefix("err:") {
                    Some(t) => Err(t.to_string()),
                    None => Ok(list(f[4])),
                },
                scale: list(f[5]),
                k: if f[6] == "-" {
                    0.0
                } else {
                    f[6].parse().expect("k")
                },
            }
        })
        .collect()
}

fn tag(e: &Error) -> String {
    match e {
        Error::InvalidInput { name, .. } => format!("InvalidInput:{name}"),
        Error::NoValue { .. } => "NoValue".to_string(),
        _ => format!("{e:?}"),
    }
}

fn spans_of<T: Float>(v: &[f64]) -> Vec<SpanLoad<T>> {
    let n = (v.len() - 1) / 4;
    assert_eq!(v[0], f64::from(u32::try_from(n).expect("span count")));
    (0..n)
        .map(|q| SpanLoad {
            length: T::from_f64(v[1 + 4 * q]),
            w: T::from_f64(v[2 + 4 * q]),
            p: T::from_f64(v[3 + 4 * q]),
            a: T::from_f64(v[4 + 4 * q]),
        })
        .collect()
}

fn run_n<T: Float, const N: usize>(s: Vec<SpanLoad<T>>, e: T, i: T) -> Result<Vec<T>, Error> {
    let a: [SpanLoad<T>; N] = s.try_into().expect("N spans");
    Ok(continuous_extremes(&a, e, i)?
        .iter()
        .flat_map(|x| {
            [
                x.moment.value,
                x.moment.x,
                x.deflection.value,
                x.deflection.x,
            ]
        })
        .collect())
}

fn run<T: Float>(s: Vec<SpanLoad<T>>, e: T, i: T) -> Result<Vec<T>, Error> {
    match s.len() {
        0 => run_n::<T, 0>(s, e, i),
        1 => run_n::<T, 1>(s, e, i),
        2 => run_n::<T, 2>(s, e, i),
        3 => run_n::<T, 3>(s, e, i),
        5 => run_n::<T, 5>(s, e, i),
        n => panic!("unsupported span count {n}"),
    }
}

// Given oracle and error rows, when replayed, then each value meets k eps scale and each error row its Error.
fn replay<T: Float>(text: &str) -> (usize, usize) {
    let eps = T::EPSILON.to_f64();
    let (mut rows, mut errors, mut failures) = (0, 0, Vec::new());
    for r in parse(text) {
        rows += 1;
        let got = run::<T>(
            spans_of(&r.spans),
            T::from_f64(r.e_i[0]),
            T::from_f64(r.e_i[1]),
        );
        match (&r.o, got) {
            (Err(want), Err(e)) => {
                errors += 1;
                if tag(&e) != *want {
                    failures.push(format!("{}: want {want}, got {e:?}", r.case));
                }
            }
            (Err(want), Ok(_)) => {
                errors += 1;
                failures.push(format!("{}: want {want}, got a value", r.case));
            }
            (Ok(_), Err(e)) => failures.push(format!("{}: error {e:?}", r.case)),
            (Ok(o), Ok(y)) => {
                assert_eq!(y.len(), o.len(), "{}: value count", r.case);
                for (q, ((yv, ov), s)) in y.iter().zip(o).zip(&r.scale).enumerate() {
                    let err = (yv.to_f64() - ov).abs();
                    if !err.is_finite() || err > r.k * eps * s {
                        failures.push(format!("{}: value {q} = {yv:?} vs {ov:e}", r.case));
                    }
                }
            }
        }
    }
    assert!(
        failures.is_empty(),
        "{} failed rows:\n{}",
        failures.len(),
        failures.join("\n")
    );
    (rows, errors)
}

#[test]
fn replay_f64() {
    let (rows, errors) = replay::<f64>(F64_DATA);
    assert!(rows >= 60 && errors == 6, "rows {rows}, errors {errors}");
}

#[test]
fn replay_f32() {
    let (rows, errors) = replay::<f32>(F32_DATA);
    assert!(rows >= 60 && errors == 6, "rows {rows}, errors {errors}");
}

/// The simple span of one span load, without end moments.
struct Simple<T: Float> {
    u: SimpleUniform<T>,
    p: SimplePoint<T>,
}

impl<T: Float> Beam<T> for Simple<T> {
    fn length(&self) -> T {
        self.u.length()
    }
    fn reactions(&self) -> Result<Reactions<T>, Error> {
        let (u, p) = (self.u.reactions()?, self.p.reactions()?);
        Ok(Reactions {
            force_a: u.force_a + p.force_a,
            force_b: u.force_b + p.force_b,
            moment_a: u.moment_a + p.moment_a,
            moment_b: u.moment_b + p.moment_b,
        })
    }
    fn at(&self, x: T, e: T, i: T) -> Result<Response<T>, Error> {
        let (u, p) = (self.u.at(x, e, i)?, self.p.at(x, e, i)?);
        Ok(Response {
            shear: u.shear + p.shear,
            moment: u.moment + p.moment,
            slope: u.slope + p.slope,
            deflection: u.deflection + p.deflection,
        })
    }
}

// Given one span, when extremes are asked, then they equal search_extremes of the simple span.
#[test]
fn one_span_equals_simple_search() {
    for r in parse(F64_DATA)
        .iter()
        .filter(|r| r.o.is_ok() && r.spans.len() == 5)
    {
        let s = spans_of::<f64>(&r.spans);
        let (e, i) = (r.e_i[0], r.e_i[1]);
        let a: [SpanLoad<f64>; 1] = s.clone().try_into().expect("1 span");
        let got = continuous_extremes(&a, e, i).expect("extremes")[0];
        let beam = Simple {
            u: SimpleUniform::new(s[0].length, s[0].w).expect("uniform"),
            p: SimplePoint::new(s[0].length, s[0].a, s[0].p).expect("point"),
        };
        let want = search_extremes(&beam, e, i, &[]).expect("search");
        for (g, w) in [
            (got.moment.value, want.moment.value),
            (got.moment.x, want.moment.x),
            (got.deflection.value, want.deflection.value),
            (got.deflection.x, want.deflection.x),
        ] {
            assert!(
                (g - w).abs() <= K_P * (1.0 + w.abs()), // route P, k_p = K_P, scale = 1 + |w|
                "{}: {g} vs {w}",
                r.case
            );
        }
    }
}

// Given any beam, when extremes are asked, then each value equals continuous_at at the reported x
// and no point of a 512 grid in the span is larger.
fn properties<T: Float>(text: &str, rel: f64) {
    let eps = T::EPSILON.to_f64();
    for r in parse(text).iter().filter(|r| r.o.is_ok()) {
        let (e, i) = (T::from_f64(r.e_i[0]), T::from_f64(r.e_i[1]));
        let s = spans_of::<T>(&r.spans);
        let n = s.len();
        let ext = match n {
            1 => run_n::<T, 1>(s.clone(), e, i),
            2 => run_n::<T, 2>(s.clone(), e, i),
            3 => run_n::<T, 3>(s.clone(), e, i),
            _ => run_n::<T, 5>(s.clone(), e, i),
        }
        .expect("extremes");
        for (k, sp) in s.iter().enumerate() {
            let (mv, mx, dv, dx) = (ext[4 * k], ext[4 * k + 1], ext[4 * k + 2], ext[4 * k + 3]);
            let at = |x: T| -> Response<T> {
                match n {
                    1 => continuous_at::<T, 1>(&s.clone().try_into().expect("1"), k, x, e, i),
                    2 => continuous_at::<T, 2>(&s.clone().try_into().expect("2"), k, x, e, i),
                    3 => continuous_at::<T, 3>(&s.clone().try_into().expect("3"), k, x, e, i),
                    _ => continuous_at::<T, 5>(&s.clone().try_into().expect("5"), k, x, e, i),
                }
                .expect("continuous_at")
            };
            let (m_at, d_at) = (at(mx).moment.to_f64(), at(dx).deflection.to_f64());
            let (mvf, dvf) = (mv.to_f64(), dv.to_f64());
            assert!(
                (m_at - mvf).abs() <= 64.0 * eps * (mvf.abs() + 1e-30) + 64.0 * eps * m_at.abs(),
                "{} moment",
                r.case
            );
            assert!(
                (d_at - dvf).abs() <= 64.0 * eps * (dvf.abs() + 1e-30) + 64.0 * eps * d_at.abs(),
                "{} deflection",
                r.case
            );
            let (mm, dd) = (mvf.abs(), dvf.abs());
            for j in 0..=512 {
                let x = sp.length * (T::from_f64(f64::from(j)) / T::from_f64(512.0));
                let y = at(x);
                assert!(
                    y.moment.to_f64().abs() <= mm * (1.0 + rel) + 1e-300,
                    "{} grid moment",
                    r.case
                );
                assert!(
                    y.deflection.to_f64().abs() <= dd * (1.0 + rel) + 1e-300,
                    "{} grid deflection",
                    r.case
                );
            }
        }
    }
}

#[test]
fn properties_f64() {
    properties::<f64>(F64_DATA, 1e-9);
}

#[test]
fn properties_f32() {
    properties::<f32>(F32_DATA, 1e-4);
}
