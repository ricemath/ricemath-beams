//! Replay the checked fixtures and write a deterministic validation report.
use core::fmt::Write;
use ricemath_beams::{
    Beam, CantileverEndCouple, CantileverPartialUniform, CantileverPoint, CantileverTriangular,
    CantileverUniform, ClosedFormExtremes, Error, Extremes, FixedPoint, FixedUniform, Float, Load,
    LoadedBeam, OverhangPoint, OverhangUniform, ProppedPoint, ProppedUniform, Reactions, Response,
    SimpleCouple, SimpleEndMoments, SimplePartialUniform, SimplePoint, SimpleTriangular,
    SimpleUniform, SpanLoad, Supports, continuous_at, continuous_span_ends, influence_moment,
    influence_reaction_a, influence_reaction_b, influence_shear, moving_max_moment,
    moving_max_moment_at, search_extremes,
};
use std::fs;
use std::path::PathBuf;

type Closed<T, B> = Option<fn(&B, T, T) -> Result<Extremes<T>, Error>>;
type BeamMaker<'a, T, B> = &'a dyn Fn(&[T]) -> Result<Result<B, Error>, String>;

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
struct Report {
    rows: usize,
    errors: usize,
    max_o_err: f64,
}

struct BeamReport {
    new: Report,
    reactions: Report,
    at: Report,
}

impl BeamReport {
    const fn counts(&self) -> [(usize, usize); 3] {
        [
            (self.new.rows, self.new.errors),
            (self.reactions.rows, self.reactions.errors),
            (self.at.rows, self.at.errors),
        ]
    }

    fn max_o_err(&self) -> f64 {
        self.new
            .max_o_err
            .max(self.reactions.max_o_err)
            .max(self.at.max_o_err)
    }
}

fn fixture_file<T: Float>() -> &'static str {
    if T::MANTISSA_DIGITS == 53 {
        "beams.tsv"
    } else {
        "beams_f32.tsv"
    }
}

fn parse_num(field: &str, line: &str) -> Result<f64, String> {
    field
        .parse()
        .map_err(|err| format!("bad number {field:?} in {line:?}: {err}"))
}

fn parse_list(field: &str, line: &str) -> Result<Vec<f64>, String> {
    if field == "-" {
        return Ok(Vec::new());
    }
    field.split(',').map(|v| parse_num(v, line)).collect()
}

fn parse_row(name: &str, line: &str) -> Result<Row, String> {
    let fields: Vec<&str> = line.split('\t').collect();
    let [function, what, case_s, args, oracle, scale, k_s] = fields.as_slice() else {
        return Err(format!("{name}: bad row {line:?}"));
    };
    let Some((ctor, call)) = args.split_once(';') else {
        return Err(format!("{name}: args without ';' in {line:?}"));
    };
    let o = match oracle.strip_prefix("err:") {
        Some(tag) => Err(tag.to_string()),
        None => Ok(parse_list(oracle, line)?),
    };
    let case = case_s.parse().map_err(|err| format!("case: {err}"))?;
    let k = if *k_s == "-" {
        0.0
    } else {
        parse_num(k_s, line)?
    };
    Ok(Row {
        function: (*function).to_string(),
        what: (*what).to_string(),
        case,
        ctor: parse_list(ctor, line)?,
        call: parse_list(call, line)?,
        o,
        scale: parse_list(scale, line)?,
        k,
    })
}

fn read_fixtures(name: &str) -> Result<Vec<Row>, String> {
    let path: PathBuf = [env!("CARGO_MANIFEST_DIR"), "tests", "fixtures", name]
        .iter()
        .collect();
    let text = fs::read_to_string(&path).map_err(|err| format!("{}: {err}", path.display()))?;
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    let columns = "function\twhat\tcase\targs\to\tscale\tk";
    if lines.next() != Some(columns) {
        return Err(format!("{name}: column line"));
    }
    lines.map(|line| parse_row(name, line)).collect()
}

fn fixture_rows<T: Float>(function: &str, what: &str) -> Result<Vec<Row>, String> {
    let file = fixture_file::<T>();
    let rows: Vec<Row> = read_fixtures(file)?
        .into_iter()
        .filter(|r| r.function == function && r.what == what)
        .collect();
    if rows.is_empty() {
        return Err(format!("{file}: no rows for {function} {what}"));
    }
    Ok(rows)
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
    let Some((first, rest)) = v.split_first() else {
        return Err("engine row: empty".into());
    };
    let n = parse_size(first.to_f64())?;
    if rest.len() != 5 * n {
        return Err("engine row: bad number of values".into());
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
            _ => Err("engine row: bad load chunk".into()),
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
    let [axle_count, spacing_count, rest @ ..] = v else {
        return Err("moving load row: too few values".into());
    };
    let (n, ns) = (
        parse_size(axle_count.to_f64())?,
        parse_size(spacing_count.to_f64())?,
    );
    if rest.len() != n + ns {
        return Err("moving load row: bad number of values".into());
    }
    let Some((axles, spacings)) = rest.split_at_checked(n) else {
        return Err("moving load row: bad split".into());
    };
    Ok((axles.to_vec(), spacings.to_vec()))
}

fn parse_spans<T: Float>(v: &[T]) -> Result<(Vec<SpanLoad<T>>, Vec<T>), String> {
    let Some((first, rest)) = v.split_first() else {
        return Err("continuous beam row: empty".into());
    };
    let n = parse_size(first.to_f64())?;
    let Some((span_data, tail)) = rest.split_at_checked(4 * n) else {
        return Err("continuous beam row: bad number of values".into());
    };
    let spans = span_data
        .chunks_exact(4)
        .map(|chunk| match *chunk {
            [length, w, p, a] => Ok(SpanLoad { length, w, p, a }),
            _ => Err("continuous beam row: bad span chunk".into()),
        })
        .collect::<Result<Vec<_>, String>>()?;
    Ok((spans, tail.to_vec()))
}

fn check_values(
    row: &Row,
    at: &str,
    y: &[f64],
    o: &[f64],
    eps: f64,
    report: &mut Report,
    failures: &mut Vec<String>,
) {
    if y.len() != o.len() || row.scale.len() != o.len() {
        failures.push(format!(
            "{at}: {} values, the fixture has {}",
            y.len(),
            o.len()
        ));
        return;
    }
    for (i, ((&yi, &oi), &s)) in y.iter().zip(o).zip(&row.scale).enumerate() {
        if !yi.is_finite() {
            failures.push(format!("{at}: value {i} is {yi}"));
            continue;
        }
        if s.is_infinite() {
            continue;
        }
        let err = (yi - oi).abs();
        if s > 0.0 {
            report.max_o_err = report.max_o_err.max(err / (eps * s));
        }
        if err > row.k * eps * s {
            failures.push(format!(
                "{at}: O: value {i} = {yi:e} vs oracle {oi:e} (bound {:e})",
                row.k * eps * s
            ));
        }
    }
}

fn replay<T: Float, F: Fn(&[T], &[T]) -> Result<Result<Vec<T>, Error>, String>>(
    function: &str,
    what: &str,
    f: F,
) -> Result<Report, String> {
    let file = fixture_file::<T>();
    let eps = T::EPSILON.to_f64();
    let mut report = Report::default();
    let mut failures = Vec::new();
    for row in fixture_rows::<T>(function, what)? {
        report.rows += 1;
        let ctor: Vec<T> = row.ctor.iter().map(|&v| T::from_f64(v)).collect();
        let call: Vec<T> = row.call.iter().map(|&v| T::from_f64(v)).collect();
        let at = format!(
            "{function} {what} case {} {:?} {:?}",
            row.case, row.ctor, row.call
        );
        let result = f(&ctor, &call)?;
        let o = match &row.o {
            Err(want) => {
                report.errors += 1;
                match &result {
                    Err(got) if err_tag(got) == *want => {}
                    _ => failures.push(format!("{at}: expected err:{want}, got {result:?}")),
                }
                continue;
            }
            Ok(o) => o,
        };
        let y: Vec<f64> = match result {
            Ok(vals) => vals.into_iter().map(T::to_f64).collect(),
            Err(err) => {
                failures.push(format!("{at}: error {err}"));
                continue;
            }
        };
        check_values(&row, &at, &y, o, eps, &mut report, &mut failures);
    }
    if !failures.is_empty() {
        return Err(format!(
            "{file}: {} failed rows:\n{}",
            failures.len(),
            failures.join("\n")
        ));
    }
    Ok(report)
}

fn replay_beam<T: Float, B: Beam<T>>(
    function: &str,
    make: BeamMaker<'_, T, B>,
) -> Result<BeamReport, String> {
    Ok(BeamReport {
        new: replay::<T, _>(function, "new", |c, _| Ok(make(c)?.map(|_| Vec::new())))?,
        reactions: replay::<T, _>(function, "reactions", |c, _| {
            Ok(make(c)?.and_then(|b| {
                let r = b.reactions()?;
                Ok(vec![r.force_a, r.force_b, r.moment_a, r.moment_b])
            }))
        })?,
        at: replay::<T, _>(function, "at", |c, a| {
            let [x, e, i] = *a else {
                return Err(format!("{function} at: expected 3 args, got {}", a.len()));
            };
            Ok(make(c)?.and_then(|b| {
                let r = b.at(x, e, i)?;
                Ok(vec![r.shear, r.moment, r.slope, r.deflection])
            }))
        })?,
    })
}

fn replay_extremes<T, B, X>(
    function: &str,
    make: BeamMaker<'_, T, B>,
    ext: X,
) -> Result<Report, String>
where
    T: Float,
    B: Beam<T>,
    X: Fn(&B, T, T) -> Result<Extremes<T>, Error>,
{
    replay::<T, _>(function, "extremes", |c, a| {
        let [e, i] = *a else {
            return Err(format!(
                "{function} extremes: expected 2 args, got {}",
                a.len()
            ));
        };
        Ok(make(c)?.and_then(|b| {
            let r = ext(&b, e, i)?;
            Ok(vec![
                r.moment.value,
                r.moment.x,
                r.deflection.value,
                r.deflection.x,
            ])
        }))
    })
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
        self.rows += r.rows;
        self.errors += r.errors;
        self.max = self.max.max(r.max_o_err);
    }

    fn json(&self) -> String {
        let number = |n: Option<f64>| n.map_or("null".into(), |v| format!("{v:.3e}"));
        format!(
            "{{\"rows\":{},\"errors\":{},\"max_o_err\":{:.3e},\"search_max_o_err\":{},\"closed_form_max_o_err\":{}}}",
            self.rows,
            self.errors,
            self.max,
            number(self.search),
            number(self.closed)
        )
    }
}

// Carry the caller-supplied couple positions alongside each constructed beam.
struct WithCouples<T, B>(B, Vec<T>);
impl<T: Float, B: Beam<T>> Beam<T> for WithCouples<T, B> {
    fn length(&self) -> T {
        self.0.length()
    }
    fn reactions(&self) -> Result<Reactions<T>, Error> {
        self.0.reactions()
    }
    fn at(&self, x: T, e: T, i: T) -> Result<Response<T>, Error> {
        self.0.at(x, e, i)
    }
}

fn beam<T: Float, B: Beam<T>>(
    name: &str,
    make: impl Fn(&[T]) -> Result<Result<B, Error>, String>,
    couple: bool,
    closed: Closed<T, B>,
) -> Result<Entry, String> {
    let r = replay_beam(name, &make)?;
    if !r.counts().iter().all(|(rows, errors)| rows >= errors) {
        return Err(format!("{name}: errors exceed rows"));
    }
    if !r.max_o_err().is_finite() {
        return Err(format!("{name}: non-finite max_o_err"));
    }
    let mut entry = Entry::default();
    for report in [&r.new, &r.reactions, &r.at] {
        entry.add(report);
    }
    let with_couples = |c: &[T]| -> Result<Result<WithCouples<T, B>, Error>, String> {
        let pos = if couple {
            let Some(&p) = c.get(1) else {
                return Err(format!("{name}: missing couple position"));
            };
            vec![p]
        } else {
            vec![]
        };
        Ok(make(c)?.map(|b| WithCouples(b, pos)))
    };
    let search = replay_extremes(name, &with_couples, |b, e, i| {
        search_extremes(&b.0, e, i, &b.1)
    })?;
    entry.add(&search);
    entry.search = Some(search.max_o_err);
    if let Some(extremes) = closed {
        let r = replay_extremes(name, &make, extremes)?;
        entry.closed = Some(r.max_o_err);
        // Count fixture rows once; both routes contribute to the maximum.
        entry.max = entry.max.max(r.max_o_err);
    }
    Ok(entry)
}

fn eval_loaded_beam<T: Float>(
    what: &str,
    b: &LoadedBeam<'_, T>,
    loads: &[Load<T>],
    a: &[T],
) -> Result<Result<Vec<T>, Error>, String> {
    match what {
        "new" => Ok(Ok(vec![])),
        "reactions" => Ok(b
            .reactions()
            .map(|r| vec![r.force_a, r.force_b, r.moment_a, r.moment_b])),
        "at" => {
            let [x, e, i] = *a else {
                return Err(format!("loaded_beam at: expected 3 args, got {}", a.len()));
            };
            Ok(b.at(x, e, i)
                .map(|r| vec![r.shear, r.moment, r.slope, r.deflection]))
        }
        _ => {
            let [e, i] = *a else {
                return Err(format!(
                    "loaded_beam extremes: expected 2 args, got {}",
                    a.len()
                ));
            };
            let couples: Vec<T> = loads
                .iter()
                .filter_map(|l| match l {
                    Load::Couple { a, .. } => Some(*a),
                    _ => None,
                })
                .collect();
            Ok(search_extremes(b, e, i, &couples).map(|r| {
                vec![
                    r.moment.value,
                    r.moment.x,
                    r.deflection.value,
                    r.deflection.x,
                ]
            }))
        }
    }
}

fn engine<T: Float>(name: &str, supports: bool) -> Result<Entry, String> {
    let mut entry = Entry::default();
    for what in ["new", "reactions", "at", "extremes"] {
        let r = replay::<T, _>(name, what, |c, a| {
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
            match built {
                Ok(b) => eval_loaded_beam(what, &b, &loads, a),
                Err(err) => Ok(Err(err)),
            }
        })?;
        entry.add(&r);
        if what == "extremes" {
            entry.search = Some(r.max_o_err);
        }
    }
    Ok(entry)
}

fn continuous_n<T: Float, const N: usize>(
    s: Vec<SpanLoad<T>>,
    rest: &[T],
) -> Result<Result<Vec<T>, Error>, String> {
    let a: [SpanLoad<T>; N] = s
        .try_into()
        .map_err(|rejected| format!("N spans: {rejected:?}"))?;
    if rest.is_empty() {
        Ok(continuous_span_ends(&a).map(|ends| {
            ends.iter()
                .flat_map(|r| [r.moment_left, r.moment_right, r.shear_left, r.shear_right])
                .collect()
        }))
    } else {
        let [span_idx, x, e, i] = *rest else {
            return Err(format!(
                "continuous_at: expected 4 args, got {}",
                rest.len()
            ));
        };
        let idx = parse_size(span_idx.to_f64())?;
        Ok(continuous_at(&a, idx, x, e, i).map(|r| vec![r.shear, r.moment, r.slope, r.deflection]))
    }
}

fn continuous<T: Float>(c: &[T]) -> Result<Result<Vec<T>, Error>, String> {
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

fn beam_entries<T: Float>(out: &mut Vec<(&'static str, Entry)>) -> Result<(), String> {
    macro_rules! beam {
        ($name:literal, $ty:ident, [$($p:ident),+], closed) => {
            beam!($name, $ty, [$($p),+], Some($ty::extremes));
        };
        ($name:literal, $ty:ident, [$($p:ident),+], $closed:expr) => {
            out.push((
                $name,
                beam::<T, _>(
                    $name,
                    |c| match *c {
                        [$($p),+] => Ok($ty::new($($p),+)),
                        _ => Err(format!("{}: bad arity {}", $name, c.len())),
                    },
                    $name == "simple_couple",
                    $closed,
                )?,
            ));
        };
    }
    beam!("simple_point", SimplePoint, [a, b, c], closed);
    beam!("simple_uniform", SimpleUniform, [a, b], closed);
    beam!(
        "simple_partial_uniform",
        SimplePartialUniform,
        [a, b, c, d],
        None
    );
    beam!("simple_triangular", SimpleTriangular, [a, b], closed);
    beam!("simple_couple", SimpleCouple, [a, b, c], None);
    beam!("simple_end_moments", SimpleEndMoments, [a, b, c], None);
    beam!("cantilever_point", CantileverPoint, [a, b, c], closed);
    beam!("cantilever_uniform", CantileverUniform, [a, b], closed);
    beam!("cantilever_end_couple", CantileverEndCouple, [a, b], closed);
    beam!(
        "cantilever_partial_uniform",
        CantileverPartialUniform,
        [a, b, c, d],
        closed
    );
    beam!(
        "cantilever_triangular",
        CantileverTriangular,
        [a, b],
        closed
    );
    beam!("fixed_point", FixedPoint, [a, b, c], closed);
    beam!("fixed_uniform", FixedUniform, [a, b], closed);
    beam!("propped_point", ProppedPoint, [a, b, c], None);
    beam!("propped_uniform", ProppedUniform, [a, b], closed);
    beam!("overhang_point", OverhangPoint, [a, b, c], closed);
    beam!("overhang_uniform", OverhangUniform, [a, b, c], None);
    out.push(("loaded_beam", engine::<T>("loaded_beam", false)?));
    out.push((
        "loaded_beam_supports",
        engine::<T>("loaded_beam_supports", true)?,
    ));
    Ok(())
}

fn value_entries<T: Float>(out: &mut Vec<(&'static str, Entry)>) -> Result<(), String> {
    macro_rules! value {
        ($name:literal, $f:expr) => {{
            let r = replay::<T, _>($name, "value", $f)?;
            let mut e = Entry::default();
            e.add(&r);
            out.push(($name, e));
        }};
    }
    value!("influence_reaction_a", |c, _| match *c {
        [a, b] => Ok(influence_reaction_a(a, b).map(|v| vec![v])),
        _ => Err(format!("influence_reaction_a: bad arity {}", c.len())),
    });
    value!("influence_reaction_b", |c, _| match *c {
        [a, b] => Ok(influence_reaction_b(a, b).map(|v| vec![v])),
        _ => Err(format!("influence_reaction_b: bad arity {}", c.len())),
    });
    value!("influence_shear", |c, _| match *c {
        [a, b, d] => Ok(influence_shear(a, b, d).map(|v| vec![v])),
        _ => Err(format!("influence_shear: bad arity {}", c.len())),
    });
    value!("influence_moment", |c, _| match *c {
        [a, b, d] => Ok(influence_moment(a, b, d).map(|v| vec![v])),
        _ => Err(format!("influence_moment: bad arity {}", c.len())),
    });
    value!("moving_max_moment_at", |c, _| {
        let [l, x, rest @ ..] = c else {
            return Err(format!("moving_max_moment_at: bad arity {}", c.len()));
        };
        let (ax, sp) = parse_train(rest)?;
        Ok(moving_max_moment_at(*l, *x, &ax, &sp).map(|m| vec![m.value, m.section, m.front]))
    });
    value!("moving_max_moment", |c, _| {
        let [l, rest @ ..] = c else {
            return Err(format!("moving_max_moment: bad arity {}", c.len()));
        };
        let (ax, sp) = parse_train(rest)?;
        Ok(moving_max_moment(*l, &ax, &sp).map(|m| vec![m.value, m.section, m.front]))
    });
    value!("continuous_span_ends", |c, _| continuous(c));
    value!("continuous_at", |c, _| continuous(c));
    Ok(())
}

fn entries<T: Float>() -> Result<Vec<(&'static str, Entry)>, String> {
    let mut out = Vec::new();
    beam_entries::<T>(&mut out)?;
    value_entries::<T>(&mut out)?;
    Ok(out)
}

// Given fixture rows, when replayed, then every row and error is counted exactly once.
fn check_coverage<T: Float>(entries: &[(&str, Entry)]) -> Result<(), String> {
    let rows = read_fixtures(fixture_file::<T>())?;
    let search_count = entries.iter().filter(|(_, e)| e.search.is_some()).count();
    if search_count != 19 {
        return Err(format!("expected 19 search entries, got {search_count}"));
    }
    for (name, entry) in entries {
        let expected: Vec<_> = rows.iter().filter(|r| r.function == *name).collect();
        if entry.rows != expected.len() {
            return Err(format!(
                "{name}: row coverage {} != {}",
                entry.rows,
                expected.len()
            ));
        }
        let expected_errors = expected.iter().filter(|r| r.o.is_err()).count();
        if entry.errors != expected_errors {
            return Err(format!(
                "{name}: error coverage {} != {expected_errors}",
                entry.errors
            ));
        }
    }
    let total_rows: usize = entries.iter().map(|(_, e)| e.rows).sum();
    if total_rows != rows.len() {
        return Err(format!("total rows {total_rows} != {}", rows.len()));
    }
    Ok(())
}

fn main() -> Result<(), String> {
    let Some(path) = std::env::args_os().nth(1) else {
        return Err("output path required".into());
    };
    let (f64s, f32s) = (entries::<f64>()?, entries::<f32>()?);
    if (f64s.len(), f32s.len()) != (27, 27) {
        return Err(format!(
            "expected 27 entries, got ({}, {})",
            f64s.len(),
            f32s.len()
        ));
    }
    check_coverage::<f64>(&f64s)?;
    check_coverage::<f32>(&f32s)?;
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
        .map_err(|err| format!("write report: {err}"))?;
    }
    json.push_str("}\n");
    fs::write(&path, json).map_err(|err| format!("write report: {err}"))
}
