//! Replay the checked fixtures and write a deterministic validation report.
use core::fmt::Write;
use ricemath_beams::{
    Beam, CantileverEndCouple, CantileverPartialUniform, CantileverPoint, CantileverTriangular,
    CantileverUniform, ClosedFormExtremes, Error, Extremes, FixedPoint, FixedUniform, Float, Load,
    LoadedBeam, OverhangPoint, OverhangUniform, ProppedPoint, ProppedUniform, SimpleCouple,
    SimpleEndMoments, SimplePartialUniform, SimplePoint, SimpleTriangular, SimpleUniform, SpanLoad,
    Supports, continuous_at, continuous_span_ends, influence_moment, influence_reaction_a,
    influence_reaction_b, influence_shear, moving_max_moment, moving_max_moment_at,
    search_extremes,
};
use std::fs;
use std::path::PathBuf;

type Closed<T, B> = Option<fn(&B, T, T) -> Result<Extremes<T>, Error>>;
type EvalResult<T> = Result<Result<Vec<T>, Error>, String>;

struct Row {
    function: String,
    what: String,
    case: u32,
    ctor: Vec<f64>,
    call: Vec<f64>,
    o: Result<Vec<f64>, String>,
    scale: Vec<f64>,
    k: f64,
}

#[derive(Default)]
struct Report(usize, usize, f64);

fn parse_list(field: &str) -> Result<Vec<f64>, String> {
    if field == "-" {
        return Ok(Vec::new());
    }
    field
        .split(',')
        .map(|v| v.parse().map_err(|e| format!("bad number {v:?}: {e}")))
        .collect()
}

fn read_fixtures<T: Float>() -> Result<Vec<Row>, String> {
    let name = if T::MANTISSA_DIGITS == 53 {
        "beams.tsv"
    } else {
        "beams_f32.tsv"
    };
    let path: PathBuf = [env!("CARGO_MANIFEST_DIR"), "tests", "fixtures", name]
        .iter()
        .collect();
    let text = fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    if lines.next() != Some("function\twhat\tcase\targs\to\tscale\tk") {
        return Err(format!("{name}: column line"));
    }
    lines
        .map(|line| {
            let f: Vec<&str> = line.split('\t').collect();
            let [func, what, case_s, args, oracle, scale, k_s] = f.as_slice() else {
                return Err(format!("{name}: bad row {line:?}"));
            };
            let (ctor, call) = args
                .split_once(';')
                .ok_or_else(|| format!("{name}: args without ';'"))?;
            let o = match oracle.strip_prefix("err:") {
                Some(tag) => Err(tag.to_string()),
                None => Ok(parse_list(oracle)?),
            };
            let k = if *k_s == "-" {
                0.0
            } else {
                k_s.parse().map_err(|e| format!("bad k {k_s:?}: {e}"))?
            };
            Ok(Row {
                function: (*func).to_string(),
                what: (*what).to_string(),
                case: case_s.parse().map_err(|e| format!("case: {e}"))?,
                ctor: parse_list(ctor)?,
                call: parse_list(call)?,
                o,
                scale: parse_list(scale)?,
                k,
            })
        })
        .collect()
}

fn err_tag(e: &Error) -> String {
    match e {
        Error::InvalidInput { name, .. } => format!("InvalidInput:{name}"),
        Error::LengthMismatch { name, .. } => format!("LengthMismatch:{name}"),
        Error::NoValue { .. } => "NoValue".to_string(),
        _ => format!("{e:?}"),
    }
}

fn parse_size(v: f64) -> Result<usize, String> {
    if !(v >= 0.0 && v.fract() == 0.0 && v <= 1e9) {
        return Err(format!("not a count: {v}"));
    }
    v.to_string()
        .parse::<i32>()
        .ok()
        .and_then(|n| usize::try_from(n).ok())
        .ok_or_else(|| format!("not a count: {v}"))
}

fn parse_loads<T: Float>(v: &[T]) -> Result<Vec<Load<T>>, String> {
    let (first, rest) = v.split_first().ok_or("engine row: empty")?;
    if rest.len() != 5 * parse_size(first.to_f64())? {
        return Err("engine row: bad count".into());
    }
    rest.chunks_exact(5)
        .map(|chunk| match *chunk {
            [kind, a, b, c, d] => match parse_size(kind.to_f64())? {
                0 => Ok(Load::Point { a, p: b }),
                1 => Ok(Load::Couple { a, m: b }),
                2 => Ok(Load::Distributed {
                    a1: a,
                    a2: b,
                    w1: c,
                    w2: d,
                }),
                k => Err(format!("engine row: load kind {k}")),
            },
            _ => Err("engine row: bad chunk".into()),
        })
        .collect()
}

fn parse_supports(code: f64) -> Result<Supports, String> {
    match parse_size(code)? {
        0 => Ok(Supports::SimpleSimple),
        1 => Ok(Supports::FixedFree),
        2 => Ok(Supports::FixedFixed),
        3 => Ok(Supports::FixedSimple),
        k => Err(format!("support code {k}")),
    }
}

fn parse_train<T: Float>(v: &[T]) -> Result<(Vec<T>, Vec<T>), String> {
    let [na, ns, rest @ ..] = v else {
        return Err("moving load row: too few values".into());
    };
    let (n, m) = (parse_size(na.to_f64())?, parse_size(ns.to_f64())?);
    if rest.len() != n + m {
        return Err("moving load row: bad count".into());
    }
    let (ax, sp) = rest.split_at_checked(n).ok_or("moving load: bad split")?;
    Ok((ax.to_vec(), sp.to_vec()))
}

fn parse_spans<T: Float>(v: &[T]) -> Result<(Vec<SpanLoad<T>>, Vec<T>), String> {
    let (first, rest) = v.split_first().ok_or("continuous row: empty")?;
    let (data, tail) = rest
        .split_at_checked(4 * parse_size(first.to_f64())?)
        .ok_or("continuous row: bad count")?;
    let spans = data
        .chunks_exact(4)
        .map(|chunk| match *chunk {
            [length, w, p, a] => Ok(SpanLoad { length, w, p, a }),
            _ => Err("continuous row: bad chunk".into()),
        })
        .collect::<Result<Vec<_>, String>>()?;
    Ok((spans, tail.to_vec()))
}

fn check_values(row: &Row, y: &[f64], o: &[f64], eps: f64, max: &mut f64) -> Result<(), String> {
    if y.len() != o.len() || row.scale.len() != o.len() {
        return Err(format!(
            "{} {} case {}: {} values, fixture has {}",
            row.function,
            row.what,
            row.case,
            y.len(),
            o.len()
        ));
    }
    for (i, ((&yi, &oi), &s)) in y.iter().zip(o).zip(&row.scale).enumerate() {
        if !yi.is_finite() {
            return Err(format!(
                "{} case {}: value {i} is {yi}",
                row.function, row.case
            ));
        }
        if s.is_infinite() {
            continue;
        }
        let err = (yi - oi).abs();
        if s > 0.0 {
            *max = max.max(err / (eps * s));
        }
        if err > row.k * eps * s {
            return Err(format!(
                "{} {} case {}: value {i} = {yi:e} vs {oi:e} (bound {:e})",
                row.function,
                row.what,
                row.case,
                row.k * eps * s
            ));
        }
    }
    Ok(())
}

fn replay<T: Float>(
    rows: &[Row],
    function: &str,
    what: &str,
    f: impl Fn(&[T], &[T]) -> EvalResult<T>,
) -> Result<Report, String> {
    let eps = T::EPSILON.to_f64();
    let mut r = Report::default();
    for row in rows
        .iter()
        .filter(|x| x.function == function && x.what == what)
    {
        r.0 += 1;
        let ctor: Vec<T> = row.ctor.iter().map(|&v| T::from_f64(v)).collect();
        let call: Vec<T> = row.call.iter().map(|&v| T::from_f64(v)).collect();
        let res = f(&ctor, &call)?;
        match (&row.o, res) {
            (Err(want), Err(got)) if err_tag(&got) == *want => r.1 += 1,
            (Err(want), other) => {
                return Err(format!(
                    "{function} {what} case {}: want err:{want}, got {other:?}",
                    row.case
                ));
            }
            (Ok(o), Ok(vals)) => {
                let y: Vec<f64> = vals.into_iter().map(T::to_f64).collect();
                check_values(row, &y, o, eps, &mut r.2)?;
            }
            (Ok(_), Err(err)) => return Err(format!("{function} {what} case {}: {err}", row.case)),
        }
    }
    if r.0 == 0 {
        return Err(format!("no rows for {function} {what}"));
    }
    Ok(r)
}

#[derive(Default)]
struct Entry {
    rows: usize,
    errors: usize,
    max: f64,
    search: Option<f64>,
    closed: Option<f64>,
}

impl Entry {
    fn add(&mut self, r: &Report) {
        self.rows += r.0;
        self.errors += r.1;
        self.max = self.max.max(r.2);
    }

    fn json(&self) -> String {
        let num = |n: Option<f64>| n.map_or("null".into(), |v| format!("{v:.3e}"));
        format!(
            "{{\"rows\":{},\"errors\":{},\"max_o_err\":{:.3e},\"search_max_o_err\":{},\"closed_form_max_o_err\":{}}}",
            self.rows,
            self.errors,
            self.max,
            num(self.search),
            num(self.closed)
        )
    }
}

fn extremes_vec<T: Float>(r: &Extremes<T>) -> Vec<T> {
    vec![
        r.moment.value,
        r.moment.x,
        r.deflection.value,
        r.deflection.x,
    ]
}

fn eval_beam<T: Float, B: Beam<T>>(what: &str, b: &B, couples: &[T], a: &[T]) -> EvalResult<T> {
    match what {
        "new" => Ok(Ok(vec![])),
        "reactions" => Ok(b
            .reactions()
            .map(|r| vec![r.force_a, r.force_b, r.moment_a, r.moment_b])),
        "at" => {
            let [x, e, i] = *a else {
                return Err(format!("at: expected 3 args, got {}", a.len()));
            };
            Ok(b.at(x, e, i)
                .map(|r| vec![r.shear, r.moment, r.slope, r.deflection]))
        }
        _ => {
            let [e, i] = *a else {
                return Err(format!("extremes: expected 2 args, got {}", a.len()));
            };
            Ok(search_extremes(b, e, i, couples).map(|r| extremes_vec(&r)))
        }
    }
}

fn beam<T: Float, B: Beam<T>>(
    rows: &[Row],
    name: &str,
    make: impl Fn(&[T]) -> Result<Result<B, Error>, String>,
    couple: bool,
    closed: Closed<T, B>,
) -> Result<Entry, String> {
    let mut entry = Entry::default();
    for what in ["new", "reactions", "at", "extremes"] {
        let r = replay::<T>(rows, name, what, |c, a| {
            let pos = if couple && what == "extremes" {
                vec![*c.get(1).ok_or_else(|| format!("{name}: missing couple"))?]
            } else {
                vec![]
            };
            match make(c)? {
                Ok(b) => eval_beam(what, &b, &pos, a),
                Err(err) => Ok(Err(err)),
            }
        })?;
        entry.add(&r);
        if what == "extremes" {
            entry.search = Some(r.2);
        }
    }
    if let Some(ext) = closed {
        let r = replay::<T>(rows, name, "extremes", |c, a| {
            let [e, i] = *a else {
                return Err(format!("{name} extremes: expected 2 args, got {}", a.len()));
            };
            Ok(make(c)?.and_then(|b| ext(&b, e, i).map(|r| extremes_vec(&r))))
        })?;
        entry.closed = Some(r.2);
        // Count fixture rows once; both routes contribute to the maximum.
        entry.max = entry.max.max(r.2);
    }
    Ok(entry)
}

fn engine<T: Float>(rows: &[Row], name: &str, supports: bool) -> Result<Entry, String> {
    let mut entry = Entry::default();
    for what in ["new", "reactions", "at", "extremes"] {
        let r = replay::<T>(rows, name, what, |c, a| {
            let (len, sup, rest) = if supports {
                let [code, len, rest @ ..] = c else {
                    return Err(format!("{name}: missing support/length"));
                };
                (*len, Some(parse_supports(code.to_f64())?), rest)
            } else {
                let [len, rest @ ..] = c else {
                    return Err(format!("{name}: missing length"));
                };
                (*len, None, rest)
            };
            let loads = parse_loads(rest)?;
            let built = match sup {
                Some(s) => LoadedBeam::new(len, s, &loads),
                None => LoadedBeam::simple(len, &loads),
            };
            let couples: Vec<T> = loads
                .iter()
                .filter_map(|l| match l {
                    Load::Couple { a, .. } => Some(*a),
                    _ => None,
                })
                .collect();
            match built {
                Ok(b) => eval_beam(what, &b, &couples, a),
                Err(err) => Ok(Err(err)),
            }
        })?;
        entry.add(&r);
        if what == "extremes" {
            entry.search = Some(r.2);
        }
    }
    Ok(entry)
}

fn continuous_n<T: Float, const N: usize>(s: Vec<SpanLoad<T>>, rest: &[T]) -> EvalResult<T> {
    let a: [SpanLoad<T>; N] = s.try_into().map_err(|r| format!("N spans: {r:?}"))?;
    if rest.is_empty() {
        Ok(continuous_span_ends(&a).map(|ends| {
            ends.iter()
                .flat_map(|r| [r.moment_left, r.moment_right, r.shear_left, r.shear_right])
                .collect()
        }))
    } else {
        let [idx, x, e, i] = *rest else {
            return Err(format!(
                "continuous_at: expected 4 args, got {}",
                rest.len()
            ));
        };
        let idx = parse_size(idx.to_f64())?;
        Ok(continuous_at(&a, idx, x, e, i).map(|r| vec![r.shear, r.moment, r.slope, r.deflection]))
    }
}

fn continuous<T: Float>(c: &[T]) -> EvalResult<T> {
    let (s, rest) = parse_spans(c)?;
    match s.len() {
        0 => continuous_n::<T, 0>(s, &rest),
        1 => continuous_n::<T, 1>(s, &rest),
        2 => continuous_n::<T, 2>(s, &rest),
        3 => continuous_n::<T, 3>(s, &rest),
        4 => continuous_n::<T, 4>(s, &rest),
        5 => continuous_n::<T, 5>(s, &rest),
        n => Err(format!("unsupported span count {n}")),
    }
}

fn beam_entries<T: Float>(
    rows: &[Row],
    out: &mut Vec<(&'static str, Entry)>,
) -> Result<(), String> {
    macro_rules! b {
        ($n:literal, $ty:ident, [$($p:ident),+], closed) => {
            b!($n, $ty, [$($p),+], Some($ty::extremes));
        };
        ($n:literal, $ty:ident, [$($p:ident),+], $cl:expr) => {
            out.push(($n, beam::<T, _>(
                rows,
                $n,
                |c| match *c {
                    [$($p),+] => Ok($ty::new($($p),+)),
                    _ => Err(format!("{}: bad arity {}", $n, c.len())),
                },
                $n == "simple_couple",
                $cl,
            )?));
        };
    }
    b!("simple_point", SimplePoint, [a, b, c], closed);
    b!("simple_uniform", SimpleUniform, [a, b], closed);
    b!(
        "simple_partial_uniform",
        SimplePartialUniform,
        [a, b, c, d],
        None
    );
    b!("simple_triangular", SimpleTriangular, [a, b], closed);
    b!("simple_couple", SimpleCouple, [a, b, c], None);
    b!("simple_end_moments", SimpleEndMoments, [a, b, c], None);
    b!("cantilever_point", CantileverPoint, [a, b, c], closed);
    b!("cantilever_uniform", CantileverUniform, [a, b], closed);
    b!("cantilever_end_couple", CantileverEndCouple, [a, b], closed);
    b!(
        "cantilever_partial_uniform",
        CantileverPartialUniform,
        [a, b, c, d],
        closed
    );
    b!(
        "cantilever_triangular",
        CantileverTriangular,
        [a, b],
        closed
    );
    b!("fixed_point", FixedPoint, [a, b, c], closed);
    b!("fixed_uniform", FixedUniform, [a, b], closed);
    b!("propped_point", ProppedPoint, [a, b, c], None);
    b!("propped_uniform", ProppedUniform, [a, b], closed);
    b!("overhang_point", OverhangPoint, [a, b, c], closed);
    b!("overhang_uniform", OverhangUniform, [a, b, c], None);
    out.push(("loaded_beam", engine::<T>(rows, "loaded_beam", false)?));
    out.push((
        "loaded_beam_supports",
        engine::<T>(rows, "loaded_beam_supports", true)?,
    ));
    Ok(())
}

fn value_entries<T: Float>(
    rows: &[Row],
    out: &mut Vec<(&'static str, Entry)>,
) -> Result<(), String> {
    macro_rules! v {
        ($n:literal, $f:expr) => {{
            let mut e = Entry::default();
            e.add(&replay::<T>(rows, $n, "value", $f)?);
            out.push(($n, e));
        }};
        ($n:literal, $fn:ident, [$($p:ident),+]) => {
            v!($n, |c, _| match *c {
                [$($p),+] => Ok($fn($($p),+).map(|x| vec![x])),
                _ => Err(format!("{}: bad arity {}", $n, c.len())),
            });
        };
    }
    v!("influence_reaction_a", influence_reaction_a, [a, b]);
    v!("influence_reaction_b", influence_reaction_b, [a, b]);
    v!("influence_shear", influence_shear, [a, b, d]);
    v!("influence_moment", influence_moment, [a, b, d]);
    v!("moving_max_moment_at", |c, _| {
        let [l, x, rest @ ..] = c else {
            return Err(format!("moving_max_moment_at: bad arity {}", c.len()));
        };
        let (ax, sp) = parse_train(rest)?;
        Ok(moving_max_moment_at(*l, *x, &ax, &sp).map(|m| vec![m.value, m.section, m.front]))
    });
    v!("moving_max_moment", |c, _| {
        let [l, rest @ ..] = c else {
            return Err(format!("moving_max_moment: bad arity {}", c.len()));
        };
        let (ax, sp) = parse_train(rest)?;
        Ok(moving_max_moment(*l, &ax, &sp).map(|m| vec![m.value, m.section, m.front]))
    });
    v!("continuous_span_ends", |c, _| continuous(c));
    v!("continuous_at", |c, _| continuous(c));
    Ok(())
}

// Given fixture rows, when replayed, then every row and error is counted exactly once.
fn run_type<T: Float>() -> Result<Vec<(&'static str, Entry)>, String> {
    let rows = read_fixtures::<T>()?;
    let mut out = Vec::new();
    beam_entries::<T>(&rows, &mut out)?;
    value_entries::<T>(&rows, &mut out)?;
    if out.iter().filter(|(_, e)| e.search.is_some()).count() != 19 {
        return Err("expected 19 search entries".into());
    }
    for (name, entry) in &out {
        let exp: Vec<_> = rows.iter().filter(|r| r.function == *name).collect();
        let errs = exp.iter().filter(|r| r.o.is_err()).count();
        if entry.rows != exp.len() || entry.errors != errs {
            return Err(format!("{name}: coverage mismatch"));
        }
    }
    if out.iter().map(|(_, e)| e.rows).sum::<usize>() != rows.len() {
        return Err("total row coverage mismatch".into());
    }
    Ok(out)
}

fn main() -> Result<(), String> {
    let path = std::env::args_os().nth(1).ok_or("output path required")?;
    let (f64s, f32s) = (run_type::<f64>()?, run_type::<f32>()?);
    if (f64s.len(), f32s.len()) != (27, 27) {
        return Err("expected 27 entries".into());
    }
    let mut json = String::from("{\n");
    for (q, ((name, a), (other, b))) in f64s.iter().zip(&f32s).enumerate() {
        if name != other {
            return Err(format!("mismatched entry names: {name} != {other}"));
        }
        writeln!(
            json,
            "  \"{name}\":{{\"f64\":{},\"f32\":{}}}{}",
            a.json(),
            b.json(),
            if q == 26 { "" } else { "," }
        )
        .map_err(|e| format!("write report: {e}"))?;
    }
    json.push_str("}\n");
    fs::write(&path, json).map_err(|e| format!("write report: {e}"))
}
