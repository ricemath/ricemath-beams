//! Replay the checked fixtures and write a deterministic validation report.
#![cfg_attr(
    not(test),
    expect(
        clippy::indexing_slicing,
        clippy::panic,
        reason = "stays: the lints fire in the shared tests/common/mod.rs assertions, which this row may not change"
    )
)]
#[path = "../tests/common/mod.rs"]
mod common;
use core::fmt::Write;
use ricemath_beams::{
    Beam, CantileverEndCouple, CantileverPartialUniform, CantileverPoint, CantileverTriangular,
    CantileverUniform, ClosedFormExtremes, Error, Extremes, FixedPoint, FixedUniform, Float, Load,
    LoadedBeam, OverhangPoint, OverhangUniform, ProppedPoint, ProppedUniform, Reactions, Response,
    SimpleCouple, SimpleEndMoments, SimplePartialUniform, SimplePoint, SimpleTriangular,
    SimpleUniform, SpanLoad, continuous_at, continuous_span_ends, influence_moment,
    influence_reaction_a, influence_reaction_b, influence_shear, moving_max_moment,
    moving_max_moment_at, search_extremes,
};

type Closed<T, B> = Option<fn(&B, T, T) -> Result<Extremes<T>, Error>>;
#[derive(Default)]
struct Entry {
    rows: usize,
    errors: usize,
    max: f64,
    search: Option<f64>,
    closed: Option<f64>,
}
impl Entry {
    fn add(&mut self, r: &common::Report) {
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
    make: impl Fn(&[T]) -> Result<B, Error>,
    couple: bool,
    closed: Closed<T, B>,
) -> Entry {
    let r = common::replay_beam(name, &make);
    assert!(r.counts().iter().all(|(rows, errors)| rows >= errors));
    assert!(r.max_o_err().is_finite());
    let mut entry = Entry::default();
    for report in [&r.new, &r.reactions, &r.at] {
        entry.add(report);
    }
    let search = common::replay_extremes(
        name,
        |c| {
            Ok(WithCouples(
                make(c)?,
                if couple { vec![c[1]] } else { vec![] },
            ))
        },
        |b, e, i| search_extremes(&b.0, e, i, &b.1),
    );
    entry.add(&search);
    entry.search = Some(search.max_o_err);
    if let Some(extremes) = closed {
        let r = common::replay_extremes(name, make, extremes);
        entry.closed = Some(r.max_o_err);
        // Count fixture rows once; both routes contribute to the maximum.
        entry.max = entry.max.max(r.max_o_err);
    }
    entry
}
fn engine<T: Float>(name: &str, supports: bool) -> Entry {
    let mut entry = Entry::default();
    for what in ["new", "reactions", "at", "extremes"] {
        let r = common::replay::<T, _>(name, what, |c, a| {
            let offset = usize::from(supports);
            let loads = common::loads(&c[1 + offset..]);
            let b = if supports {
                LoadedBeam::new(c[1], common::supports(c[0].to_f64()), &loads)
            } else {
                LoadedBeam::simple(c[0], &loads)
            }?;
            match what {
                "new" => Ok(vec![]),
                "reactions" => {
                    let r = b.reactions()?;
                    Ok(vec![r.force_a, r.force_b, r.moment_a, r.moment_b])
                }
                "at" => {
                    let r = b.at(a[0], a[1], a[2])?;
                    Ok(vec![r.shear, r.moment, r.slope, r.deflection])
                }
                _ => {
                    let couples: Vec<T> = loads
                        .iter()
                        .filter_map(|l| match l {
                            Load::Couple { a, .. } => Some(*a),
                            _ => None,
                        })
                        .collect();
                    let r = search_extremes(&b, a[0], a[1], &couples)?;
                    Ok(vec![
                        r.moment.value,
                        r.moment.x,
                        r.deflection.value,
                        r.deflection.x,
                    ])
                }
            }
        });
        entry.add(&r);
        if what == "extremes" {
            entry.search = Some(r.max_o_err);
        }
    }
    entry
}
fn continuous_n<T: Float, const N: usize>(
    s: Vec<SpanLoad<T>>,
    rest: &[T],
) -> Result<Vec<T>, Error> {
    let a: [SpanLoad<T>; N] = match s.try_into() {
        Ok(a) => a,
        Err(rejected) => panic!("N spans: {rejected:?}"),
    };
    if rest.is_empty() {
        Ok(continuous_span_ends(&a)?
            .iter()
            .flat_map(|r| [r.moment_left, r.moment_right, r.shear_left, r.shear_right])
            .collect())
    } else {
        let r = continuous_at(
            &a,
            common::size(rest[0].to_f64()),
            rest[1],
            rest[2],
            rest[3],
        )?;
        Ok(vec![r.shear, r.moment, r.slope, r.deflection])
    }
}
fn continuous<T: Float>(c: &[T]) -> Result<Vec<T>, Error> {
    let (s, rest) = common::spans(c);
    match s.len() {
        0 => continuous_n::<T, 0>(s, &rest),
        1 => continuous_n::<T, 1>(s, &rest),
        2 => continuous_n::<T, 2>(s, &rest),
        3 => continuous_n::<T, 3>(s, &rest),
        4 => continuous_n::<T, 4>(s, &rest),
        5 => continuous_n::<T, 5>(s, &rest),
        n => panic!("unsupported span count {n}"),
    }
}
fn entries<T: Float>() -> Vec<(&'static str, Entry)> {
    let mut out = Vec::new();
    macro_rules! beam {
        ($name:literal, $ty:ident, [$($q:literal),*], closed) => {
            beam!($name, $ty, [$($q),*], Some($ty::extremes));
        };
        ($name:literal, $ty:ident, [$($q:literal),*], $closed:expr) => {
            out.push(($name, beam::<T, _>($name, |c| $ty::new($(c[$q]),*),
                $name == "simple_couple", $closed)));
        };
    }
    beam!("simple_point", SimplePoint, [0, 1, 2], closed);
    beam!("simple_uniform", SimpleUniform, [0, 1], closed);
    beam!(
        "simple_partial_uniform",
        SimplePartialUniform,
        [0, 1, 2, 3],
        None
    );
    beam!("simple_triangular", SimpleTriangular, [0, 1], closed);
    beam!("simple_couple", SimpleCouple, [0, 1, 2], None);
    beam!("simple_end_moments", SimpleEndMoments, [0, 1, 2], None);
    beam!("cantilever_point", CantileverPoint, [0, 1, 2], closed);
    beam!("cantilever_uniform", CantileverUniform, [0, 1], closed);
    beam!("cantilever_end_couple", CantileverEndCouple, [0, 1], closed);
    beam!(
        "cantilever_partial_uniform",
        CantileverPartialUniform,
        [0, 1, 2, 3],
        closed
    );
    beam!(
        "cantilever_triangular",
        CantileverTriangular,
        [0, 1],
        closed
    );
    beam!("fixed_point", FixedPoint, [0, 1, 2], closed);
    beam!("fixed_uniform", FixedUniform, [0, 1], closed);
    beam!("propped_point", ProppedPoint, [0, 1, 2], None);
    beam!("propped_uniform", ProppedUniform, [0, 1], closed);
    beam!("overhang_point", OverhangPoint, [0, 1, 2], closed);
    beam!("overhang_uniform", OverhangUniform, [0, 1, 2], None);
    out.push(("loaded_beam", engine::<T>("loaded_beam", false)));
    out.push((
        "loaded_beam_supports",
        engine::<T>("loaded_beam_supports", true),
    ));
    macro_rules! value {
        ($name:literal, $f:expr) => {{
            let r = common::replay::<T, _>($name, "value", $f);
            let mut e = Entry::default();
            e.add(&r);
            out.push(($name, e));
        }};
    }
    value!("influence_reaction_a", |c, _| influence_reaction_a(
        c[0], c[1]
    )
    .map(|v| vec![v]));
    value!("influence_reaction_b", |c, _| influence_reaction_b(
        c[0], c[1]
    )
    .map(|v| vec![v]));
    value!("influence_shear", |c, _| influence_shear(c[0], c[1], c[2])
        .map(|v| vec![v]));
    value!("influence_moment", |c, _| influence_moment(
        c[0], c[1], c[2]
    )
    .map(|v| vec![v]));
    value!("moving_max_moment_at", |c, _| {
        let (ax, sp) = common::train(&c[2..]);
        moving_max_moment_at(c[0], c[1], &ax, &sp).map(|m| vec![m.value, m.section, m.front])
    });
    value!("moving_max_moment", |c, _| {
        let (ax, sp) = common::train(&c[1..]);
        moving_max_moment(c[0], &ax, &sp).map(|m| vec![m.value, m.section, m.front])
    });
    value!("continuous_span_ends", |c, _| continuous(c));
    value!("continuous_at", |c, _| continuous(c));
    out
}
// Given fixture rows, when replayed, then every row and error is counted exactly once.
fn check_coverage<T: Float>(entries: &[(&str, Entry)]) {
    let rows = common::read(common::fixture_file::<T>());
    assert_eq!(
        entries.iter().filter(|(_, e)| e.search.is_some()).count(),
        19
    );
    for (name, entry) in entries {
        let expected: Vec<_> = rows.iter().filter(|r| r.function == *name).collect();
        assert_eq!(entry.rows, expected.len(), "{name}: row coverage");
        assert_eq!(
            entry.errors,
            expected.iter().filter(|r| r.o.is_err()).count(),
            "{name}: error coverage"
        );
    }
    assert_eq!(
        entries.iter().map(|(_, e)| e.rows).sum::<usize>(),
        rows.len()
    );
}
fn main() {
    let Some(path) = std::env::args_os().nth(1) else {
        panic!("output path required");
    };
    let (f64s, f32s) = (entries::<f64>(), entries::<f32>());
    assert_eq!((f64s.len(), f32s.len()), (27, 27));
    check_coverage::<f64>(&f64s);
    check_coverage::<f32>(&f32s);
    let mut json = String::from("{\n");
    for (q, ((name, a), (other, b))) in f64s.iter().zip(&f32s).enumerate() {
        assert_eq!(name, other);
        if let Err(err) = writeln!(
            json,
            "  \"{name}\":{{\"f64\":{},\"f32\":{}}}{}",
            a.json(),
            b.json(),
            if q == 26 { "" } else { "," }
        ) {
            panic!("write report: {err}");
        }
    }
    json.push_str("}\n");
    if let Err(err) = std::fs::write(&path, json) {
        panic!("write report: {err}");
    }
}
