//! The fixture reader and the replay helpers, shared by every test file (`mod common;`).
//!
//! The fixture files are `tests/fixtures/beams.tsv` (f64) and `beams_f32.tsv` (f32); the rules
//! are in the file header. A row has a function name (the spec name), a `what` value (`new`,
//! `reactions`, `at`, `extremes` for a beam type; `value` for a plain function), the
//! constructor inputs and the call inputs (in the order of the spec field `args`).
//!
//! - [`replay`] replays the rows of one function and one `what` through a closure
//!   `|ctor, call| ...` that returns the result as a `Vec`.
//! - [`replay_beam`] replays the rows `new`, `reactions` and `at` of a beam type through a
//!   closure that makes the beam from the constructor inputs.
//! - [`replay_extremes`] replays the rows `extremes` through a closure that gives the extreme
//!   values of a beam (the closed form of the type, or the search).
//! - [`loads`], [`supports`], [`train`] and [`spans`] read the inputs of the rows of the
//!   engine, the moving loads and the continuous beams. A beam that borrows a slice (the
//!   engine) is replayed with [`replay`]: the closure makes the slice and the beam.
//!
//! The checks (`y` is the computed value, `eps` the machine epsilon of the type):
//!
//! - A row with `o = err:<Kind>[:<name>]` must give that error ([`tag`] names an error).
//! - Route O: each element `|y - o| <= k * eps * scale`. A scale of `inf` means that the
//!   element is not compared (the position of an extreme value that has a tie).
//! - Every `y` is finite.
//!
//! A helper panics at the end with the list of every failed row, and returns the rows with
//! their computed values, so that a test can check the route P property of its spec. Items
//! here are used by some test files and not by others. Each affected test module declares
//! its own reasoned dead-code expectation.

use std::fs;
use std::path::PathBuf;

use ricemath_beams::{Beam, Error, Extremes, Float, Load, SpanLoad, Supports};

/// One data row of a fixture file.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Row {
    pub function: String,
    pub what: String,
    pub case: u32,
    /// The constructor inputs (the function inputs of a plain function).
    pub ctor: Vec<f64>,
    /// The call inputs (`at`: x, e, i; `extremes`: e, i).
    pub call: Vec<f64>,
    /// The oracle values, or `Err(tag)` for an error row.
    pub o: Result<Vec<f64>, String>,
    /// One scale for each oracle value.
    pub scale: Vec<f64>,
    pub k: f64,
}

fn num(field: &str, line: &str) -> f64 {
    field
        .parse()
        .unwrap_or_else(|e| panic!("bad number {field:?} in {line:?}: {e}"))
}

fn list(field: &str, line: &str) -> Vec<f64> {
    if field == "-" {
        return Vec::new();
    }
    field.split(',').map(|v| num(v, line)).collect()
}

/// The fixture file of the type `T`.
pub(crate) fn fixture_file<T: Float>() -> &'static str {
    if T::MANTISSA_DIGITS == 53 {
        "beams.tsv"
    } else {
        "beams_f32.tsv"
    }
}

/// Reads a fixture file of `tests/fixtures/` (lines starting with `#` are the header).
pub(crate) fn read(name: &str) -> Vec<Row> {
    let path: PathBuf = [env!("CARGO_MANIFEST_DIR"), "tests", "fixtures", name]
        .iter()
        .collect();
    let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    let columns = "function\twhat\tcase\targs\to\tscale\tk";
    assert_eq!(lines.next(), Some(columns), "{name}: column line");
    lines
        .map(|line| {
            let f: Vec<&str> = line.split('\t').collect();
            assert_eq!(f.len(), 7, "{name}: bad row {line:?}");
            let (ctor, call) = f[3]
                .split_once(';')
                .unwrap_or_else(|| panic!("{name}: args without ';' in {line:?}"));
            let o = match f[4].strip_prefix("err:") {
                Some(tag) => Err(tag.to_string()),
                None => Ok(list(f[4], line)),
            };
            Row {
                function: f[0].to_string(),
                what: f[1].to_string(),
                case: match f[2].parse() {
                    Ok(case) => case,
                    Err(err) => panic!("case: {err}"),
                },
                ctor: list(ctor, line),
                call: list(call, line),
                o,
                scale: list(f[5], line),
                k: if f[6] == "-" { 0.0 } else { num(f[6], line) },
            }
        })
        .collect()
}

/// The rows of `function` with the `what` value in the fixture file of `T`.
pub(crate) fn rows<T: Float>(function: &str, what: &str) -> Vec<Row> {
    let file = fixture_file::<T>();
    let rows: Vec<Row> = read(file)
        .into_iter()
        .filter(|r| r.function == function && r.what == what)
        .collect();
    assert!(!rows.is_empty(), "{file}: no rows for {function} {what}");
    rows
}

/// The fixture tag of an error: `InvalidInput:<name>`, `LengthMismatch:<name>`, `NoValue`.
pub(crate) fn tag(e: &Error) -> String {
    match e {
        Error::InvalidInput { name, .. } => format!("InvalidInput:{name}"),
        Error::LengthMismatch { name, .. } => format!("LengthMismatch:{name}"),
        Error::NoValue { .. } => "NoValue".to_string(),
        _ => format!("{e:?}"),
    }
}

/// A fixture argument that is a `usize` input (a count, a span index).
pub(crate) fn size(v: f64) -> usize {
    assert!(v >= 0.0 && v.fract() == 0.0 && v <= 1e9, "not a count: {v}");
    // The bound fits i32; parsing a signed integer also preserves negative zero.
    v.to_string()
        .parse::<i32>()
        .ok()
        .and_then(|n| usize::try_from(n).ok())
        .unwrap_or_else(|| panic!("not a count: {v}"))
}

/// The loads of an engine row (`loaded_beam`, `loaded_beam_supports`): `v` is the number of
/// loads, then for each load its kind (0 point, 1 couple, 2 distributed) and 4 numbers (point:
/// a, p, 0, 0; couple: a, m, 0, 0; distributed: a1, a2, w1, w2).
pub(crate) fn loads<T: Float>(v: &[T]) -> Vec<Load<T>> {
    let n = size(v[0].to_f64());
    assert_eq!(v.len(), 1 + 5 * n, "engine row: bad number of values");
    (0..n)
        .map(|q| {
            let l = &v[1 + 5 * q..6 + 5 * q];
            match size(l[0].to_f64()) {
                0 => Load::Point { a: l[1], p: l[2] },
                1 => Load::Couple { a: l[1], m: l[2] },
                2 => Load::Distributed {
                    a1: l[1],
                    a2: l[2],
                    w1: l[3],
                    w2: l[4],
                },
                k => panic!("engine row: load kind {k}"),
            }
        })
        .collect()
}

/// The support pair of a fixture support code: 0 simple-simple, 1 fixed-free, 2 fixed-fixed,
/// 3 fixed-simple.
pub(crate) fn supports(code: f64) -> Supports {
    match size(code) {
        0 => Supports::SimpleSimple,
        1 => Supports::FixedFree,
        2 => Supports::FixedFixed,
        3 => Supports::FixedSimple,
        k => panic!("support code {k}"),
    }
}

/// The train of a moving load row: `v` is the number of axles, the number of spacings, the
/// axle loads, the spacings. Returns the axle loads and the spacings.
pub(crate) fn train<T: Float>(v: &[T]) -> (Vec<T>, Vec<T>) {
    let (n, ns) = (size(v[0].to_f64()), size(v[1].to_f64()));
    assert_eq!(v.len(), 2 + n + ns, "moving load row: bad number of values");
    (v[2..2 + n].to_vec(), v[2 + n..].to_vec())
}

/// The spans of a continuous beam row: `v` is N, then for each span its length, w, p and a.
/// Returns the spans and the values after them (none, or the span index, x, e, i).
pub(crate) fn spans<T: Float>(v: &[T]) -> (Vec<SpanLoad<T>>, Vec<T>) {
    let n = size(v[0].to_f64());
    assert!(v.len() > 4 * n, "continuous beam row: bad number of values");
    let spans = (0..n)
        .map(|q| SpanLoad {
            length: v[1 + 4 * q],
            w: v[2 + 4 * q],
            p: v[3 + 4 * q],
            a: v[4 + 4 * q],
        })
        .collect();
    (spans, v[1 + 4 * n..].to_vec())
}

/// The result of a replay.
#[derive(Debug, Default)]
pub(crate) struct Report {
    /// Rows replayed.
    pub rows: usize,
    /// Error rows.
    pub errors: usize,
    /// The largest route O error, in units of `eps * scale`.
    pub max_o_err: f64,
    /// Each value row with its computed values (f64), for the route P checks.
    pub values: Vec<(Row, Vec<f64>)>,
}

/// Replays every row of `function` with the `what` value in the fixture file of `T` through
/// `f(ctor, call)`.
pub(crate) fn replay<T: Float, F: Fn(&[T], &[T]) -> Result<Vec<T>, Error>>(
    function: &str,
    what: &str,
    f: F,
) -> Report {
    let file = fixture_file::<T>();
    let e = T::EPSILON.to_f64();
    let mut report = Report::default();
    let mut failures = Vec::new();
    for row in rows::<T>(function, what) {
        report.rows += 1;
        let ctor: Vec<T> = row.ctor.iter().map(|&v| T::from_f64(v)).collect();
        let call: Vec<T> = row.call.iter().map(|&v| T::from_f64(v)).collect();
        let at = format!(
            "{function} {what} case {} {:?} {:?}",
            row.case, row.ctor, row.call
        );
        let result = f(&ctor, &call);
        let o = match &row.o {
            Err(want) => {
                report.errors += 1;
                match &result {
                    Err(got) if tag(got) == *want => {}
                    _ => failures.push(format!("{at}: expected err:{want}, got {result:?}")),
                }
                continue;
            }
            Ok(o) => o.clone(),
        };
        let y: Vec<f64> = match result {
            Ok(y) => y.into_iter().map(T::to_f64).collect(),
            Err(err) => {
                failures.push(format!("{at}: error {err}"));
                continue;
            }
        };
        if y.len() != o.len() || row.scale.len() != o.len() {
            failures.push(format!(
                "{at}: {} values, the fixture has {}",
                y.len(),
                o.len()
            ));
            continue;
        }
        for (i, (&yi, &oi)) in y.iter().zip(&o).enumerate() {
            let s = row.scale[i];
            if !yi.is_finite() {
                failures.push(format!("{at}: value {i} is {yi}"));
                continue;
            }
            if s.is_infinite() {
                continue;
            }
            let err = (yi - oi).abs();
            if s > 0.0 {
                report.max_o_err = report.max_o_err.max(err / (e * s));
            }
            if err > row.k * e * s {
                failures.push(format!(
                    "{at}: O: value {i} = {yi:e} vs oracle {oi:e} (bound {:e})",
                    row.k * e * s
                ));
            }
        }
        report.values.push((row, y));
    }
    assert!(
        failures.is_empty(),
        "{file}: {} failed rows:\n{}",
        failures.len(),
        failures.join("\n")
    );
    report
}

/// The reports of the rows `new`, `reactions` and `at` of a beam type.
#[derive(Debug)]
pub(crate) struct BeamReport {
    pub new: Report,
    pub reactions: Report,
    pub at: Report,
}

impl BeamReport {
    /// `(rows, error rows)` of `new`, `reactions` and `at`.
    pub(crate) fn counts(&self) -> [(usize, usize); 3] {
        [
            (self.new.rows, self.new.errors),
            (self.reactions.rows, self.reactions.errors),
            (self.at.rows, self.at.errors),
        ]
    }

    /// The largest route O error of the three reports.
    pub(crate) fn max_o_err(&self) -> f64 {
        self.new
            .max_o_err
            .max(self.reactions.max_o_err)
            .max(self.at.max_o_err)
    }
}

/// Replays the rows `new`, `reactions` and `at` of a beam type. `make` makes the beam from
/// the constructor inputs of a row. A `new` row is an error row: `make` must give its error.
pub(crate) fn replay_beam<T: Float, B: Beam<T>, M: Fn(&[T]) -> Result<B, Error>>(
    function: &str,
    make: M,
) -> BeamReport {
    BeamReport {
        new: replay::<T, _>(function, "new", |c, _| make(c).map(|_| Vec::new())),
        reactions: replay::<T, _>(function, "reactions", |c, _| {
            let r = make(c)?.reactions()?;
            Ok(vec![r.force_a, r.force_b, r.moment_a, r.moment_b])
        }),
        at: replay::<T, _>(function, "at", |c, a| {
            let r = make(c)?.at(a[0], a[1], a[2])?;
            Ok(vec![r.shear, r.moment, r.slope, r.deflection])
        }),
    }
}

/// Replays the rows `extremes` of a beam type. `ext(beam, e, i)` gives the extreme values:
/// the closed form of the type, or the search.
pub(crate) fn replay_extremes<T, B, M, X>(function: &str, make: M, ext: X) -> Report
where
    T: Float,
    B: Beam<T>,
    M: Fn(&[T]) -> Result<B, Error>,
    X: Fn(&B, T, T) -> Result<Extremes<T>, Error>,
{
    replay::<T, _>(function, "extremes", |c, a| {
        let r = ext(&make(c)?, a[0], a[1])?;
        Ok(vec![
            r.moment.value,
            r.moment.x,
            r.deflection.value,
            r.deflection.x,
        ])
    })
}
