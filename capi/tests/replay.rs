//! Replay the beam fixtures through the exported C boundary against the Rust core.
use ricemath_beams::{Beam, ClosedFormExtremes, Error, Extremes, Float, search_extremes};
use ricemath_beams_capi::*;

const FUNCTIONS: [&str; 17] = [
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
];
const WHAT: [&str; 4] = ["new", "reactions", "at", "extremes"];

struct Row<T> {
    label: String,
    what: usize,
    raw: RmBeamsBeam<T>,
    call: [T; 3],
}

fn numbers<T: Float>(s: &str) -> Result<Vec<T>, core::num::ParseFloatError> {
    if s == "-" {
        return Ok(Vec::new());
    }
    s.split(',')
        .map(|v| v.parse::<f64>().map(T::from_f64))
        .collect()
}

fn extreme_fields<T>(v: Extremes<T>) -> [T; 4] {
    [
        v.moment.value,
        v.moment.x,
        v.deflection.value,
        v.deflection.x,
    ]
}

fn dirty_detail() -> RmBeamsErrorDetail {
    RmBeamsErrorDetail {
        code: -1,
        set: 31,
        expected: 99,
        found: 98,
        index: 97,
        expected_value: 96.0,
        found_value: 95.0,
        field: [1; 32],
        reason: [1; 128],
    }
}
fn check_detail(error: Option<&Error>, arguments: &[&str], detail: &RmBeamsErrorDetail) {
    let zero = RmBeamsErrorDetail {
        code: 0,
        set: 0,
        expected: 0,
        found: 0,
        index: 0,
        expected_value: 0.0,
        found_value: 0.0,
        field: [0; 32],
        reason: [0; 128],
    };
    assert_eq!(
        *detail,
        error.map_or(zero, |e| fault_of(e, arguments).detail())
    );
}
fn detail_pointer(d: &mut RmBeamsErrorDetail, enabled: bool) -> *mut RmBeamsErrorDetail {
    if enabled { d } else { core::ptr::null_mut() }
}

// Independent oracle: each argument list below follows the public C signature.
fn expected_code(e: &Error, args: &[&str]) -> i32 {
    let (kind, name) = match e {
        Error::InvalidInput { name, .. } => (1, Some(*name)),
        Error::LengthMismatch { name, .. } => (2, Some(*name)),
        Error::NoValue { .. } => (3, None),
        _ => (6, None),
    };
    let argument = name.and_then(|n| {
        args.iter()
            .zip(1..)
            .find_map(|(a, p)| (*a == n).then_some(p))
            .or_else(|| args.first().filter(|a| **a == "beam").map(|_| 1))
    });
    kind + 256 * argument.unwrap_or(0)
}
fn beam_args(operation: &str) -> &'static [&'static str] {
    match operation {
        "reactions" => &["beam", "out"],
        "at" => &["beam", "x", "e", "i", "out"],
        "extremes" => &["beam", "e", "i", "out"],
        _ => &["beam", "e", "i", "couples", "count", "out"],
    }
}
fn engine_args(kind: usize, what: &str) -> &'static [&'static str] {
    match kind {
        0 | 1 => beam_args(what),
        2 | 3 => &["span", "load_x", "out"],
        4 | 5 => &["span", "section", "load_x", "out"],
        6 => &[
            "span",
            "section",
            "axles",
            "axle_count",
            "spacings",
            "spacing_count",
            "out",
        ],
        7 => &[
            "span",
            "axles",
            "axle_count",
            "spacings",
            "spacing_count",
            "out",
        ],
        8 => &["spans", "n", "out"],
        _ => &["spans", "n", "span", "x", "e", "i", "out"],
    }
}

macro_rules! peak {
    ($b:ident, $e:ident, $i:ident, $args:ident, closed) => {
        $b.extremes($e, $i)
    };
    ($b:ident, $e:ident, $i:ident, $args:ident, search) => {
        search_extremes($b, $e, $i, &[])
    };
    ($b:ident, $e:ident, $i:ident, $args:ident, couple) => {
        search_extremes($b, $e, $i, &[$args[1]])
    };
}
macro_rules! beam {
    ($row:ident, $failures:ident, $args:ident, $kind:ident, $path:path, $k:literal, [$($arg:literal),+], $mode:ident) => {{
        assert_eq!($kind, $k);
        let mut error = false;
        for enabled in [true, false] {
            let core = <$path>::new($($args[$arg]),+);
            let fresh = Row { label: $row.label.clone(), what: $row.what, raw: $row.raw, call: $row.call };
            error = replay(&fresh, core, |b, e, i| peak!(b, e, i, $args, $mode), &mut $failures, enabled);
        }
        error
    }};
}

macro_rules! dispatch {
    ($row:ident, $failures:ident, $args:ident, $kind:ident, $t:ty;
     $($k:literal: $name:ident [$($arg:literal),+] $mode:ident;)*) => {
        match $kind {
            $($k => beam!($row, $failures, $args, $kind, ricemath_beams::$name<$t>, $k, [$($arg),+], $mode),)*
            _ => unreachable!(),
        }
    };
}

macro_rules! precision {
    ($module:ident, $t:ty, $file:literal, $rows:literal, $reactions:ident, $at:ident, $extremes:ident, $search:ident) => {
        mod $module {
            use super::*;

            fn compare(
                want: Result<[$t; 4], Error>,
                status: i32,
                got: [$t; 4],
                row: &Row<$t>,
                operation: &str,
                failures: &mut Vec<String>,
                enabled: bool,
                detail: &RmBeamsErrorDetail,
            ) -> bool {
                if enabled { check_detail(want.as_ref().err(), beam_args(operation), detail); }
                let bits = got.map(<$t>::to_bits);
                let (ok, error) = match want {
                    Ok(v) => (status == 0 && bits == v.map(<$t>::to_bits), false),
                    Err(e) => (
                        status == expected_code(&e, beam_args(operation))
                            && bits == [1.0, 2.0, 3.0, 4.0].map(<$t>::to_bits),
                        true,
                    ),
                };
                if !ok {
                    failures.push(format!(
                        "{} {operation}: status {status}, bits {bits:?}",
                        row.label
                    ));
                }
                error
            }

            fn replay<B: Beam<$t>>(
                row: &Row<$t>,
                core: Result<B, Error>,
                peak: impl FnOnce(&B, $t, $t) -> Result<Extremes<$t>, Error>,
                failures: &mut Vec<String>,
                enabled: bool,
            ) -> bool {
                let mut detail = dirty_detail();
                let raw = &row.raw;
                let call = &row.call;
                match row.what {
                    0 | 1 => {
                        if row.what == 0 && core.is_ok() {
                            failures
                                .push(format!("{}: constructor unexpectedly succeeded", row.label));
                        }
                        let want = core
                            .and_then(|b| b.reactions())
                            .map(|v| [v.force_a, v.force_b, v.moment_a, v.moment_b]);
                        let mut out = RmBeamsReactions {
                            force_a: 1.0,
                            force_b: 2.0,
                            moment_a: 3.0,
                            moment_b: 4.0,
                        };
                        // SAFETY: raw and out are separate, aligned live records of the correct precision.
                        let status = unsafe { $reactions(raw, &raw mut out, detail_pointer(&mut detail, enabled)) };
                        compare(
                            want,
                            status,
                            [out.force_a, out.force_b, out.moment_a, out.moment_b],
                            row,
                            "reactions",
                            failures,
                            enabled, &detail,
                        )
                    }
                    2 => {
                        let want = core
                            .and_then(|b| b.at(call[0], call[1], call[2]))
                            .map(|v| [v.shear, v.moment, v.slope, v.deflection]);
                        let mut out = RmBeamsResponse {
                            shear: 1.0,
                            moment: 2.0,
                            slope: 3.0,
                            deflection: 4.0,
                        };
                        // SAFETY: raw and out are separate, aligned live records of the correct precision.
                        let status = unsafe { $at(raw, call[0], call[1], call[2], &raw mut out, detail_pointer(&mut detail, enabled)) };
                        compare(
                            want,
                            status,
                            [out.shear, out.moment, out.slope, out.deflection],
                            row,
                            "at",
                            failures,
                            enabled, &detail,
                        )
                    }
                    3 => replay_extremes(row, core, peak, failures, enabled),
                    _ => unreachable!(),
                }
            }

            fn replay_extremes<B: Beam<$t>>(
                row: &Row<$t>,
                core: Result<B, Error>,
                peak: impl FnOnce(&B, $t, $t) -> Result<Extremes<$t>, Error>,
                failures: &mut Vec<String>,
                enabled: bool,
            ) -> bool {
                let mut detail = dirty_detail();
                let raw = &row.raw;
                let call = row.call;

                let positions = [raw.args[1]];
                let couples = if raw.kind == 4 { &positions[..] } else { &[] };
                let want_search = core
                    .as_ref()
                    .map_err(|e| *e)
                    .and_then(|b| search_extremes(b, call[0], call[1], couples))
                    .map(extreme_fields);
                let want = core
                    .and_then(|b| peak(&b, call[0], call[1]))
                    .map(extreme_fields);
                let mut out = RmBeamsExtremes {
                    moment_value: 1.0,
                    moment_x: 2.0,
                    deflection_value: 3.0,
                    deflection_x: 4.0,
                };
                // SAFETY: raw and out are separate, aligned live records of the correct precision.
                let status = unsafe { $extremes(raw, call[0], call[1], &raw mut out, detail_pointer(&mut detail, enabled)) };
                let error = compare(
                    want,
                    status,
                    [
                        out.moment_value,
                        out.moment_x,
                        out.deflection_value,
                        out.deflection_x,
                    ],
                    row,
                    "extremes",
                    failures,
                    enabled, &detail,
                );
                out = RmBeamsExtremes {
                    moment_value: 1.0,
                    moment_x: 2.0,
                    deflection_value: 3.0,
                    deflection_x: 4.0,
                };
                detail = dirty_detail();
                // SAFETY: couples is live for its length; raw and out are valid and separate.
                let status = unsafe {
                    $search(
                        raw,
                        call[0],
                        call[1],
                        couples.as_ptr(),
                        couples.len(),
                        &raw mut out, detail_pointer(&mut detail, enabled)
                    )
                };
                compare(
                    want_search,
                    status,
                    [
                        out.moment_value,
                        out.moment_x,
                        out.deflection_value,
                        out.deflection_x,
                    ],
                    row,
                    "search_extremes",
                    failures,
                    enabled, &detail,
                );
                error
            }

            #[test]
            fn every_beam_fixture_matches_core_bits_and_errors() {
                let started = std::time::Instant::now();
                let mut failures = Vec::new();
                let mut coverage = [[0; 4]; 17];
                let (mut rows, mut errors) = (0, 0);
                for line in include_str!(concat!("../../tests/fixtures/", $file)).lines() {
                    if line.starts_with('#') || line.starts_with("function\t") {
                        continue;
                    }
                    let fields: Vec<_> = line.split('\t').take(4).collect();
                    let Some(kind) = FUNCTIONS.iter().position(|f| *f == fields[0]) else {
                        continue;
                    };
                    let what = WHAT.iter().position(|w| *w == fields[1]).unwrap();
                    let (ctor, call) = fields[3].split_once(';').unwrap();
                    let ctor = numbers::<$t>(ctor).unwrap();
                    let mut args = [0.0; 4];
                    args[..ctor.len()].copy_from_slice(&ctor);
                    let row = Row {
                        label: format!("{} {} {} case {}", $file, fields[0], fields[1], fields[2]),
                        what,
                        raw: RmBeamsBeam {
                            kind: u32::try_from(kind).unwrap(),
                            args,
                        },
                        call: {
                            let values = numbers(call).unwrap();
                            let mut call = [0.0; 3];
                            assert!(values.len() <= call.len());
                            for (dst, v) in call.iter_mut().zip(values) {
                                *dst = v;
                            }
                            call
                        },
                    };
                    let error = dispatch!(row, failures, args, kind, $t;
                        0: SimplePoint [0, 1, 2] closed;
                        1: SimpleUniform [0, 1] closed;
                        2: SimplePartialUniform [0, 1, 2, 3] search;
                        3: SimpleTriangular [0, 1] closed;
                        4: SimpleCouple [0, 1, 2] couple;
                        5: SimpleEndMoments [0, 1, 2] search;
                        6: CantileverPoint [0, 1, 2] closed;
                        7: CantileverUniform [0, 1] closed;
                        8: CantileverEndCouple [0, 1] closed;
                        9: CantileverPartialUniform [0, 1, 2, 3] closed;
                        10: CantileverTriangular [0, 1] closed;
                        11: FixedPoint [0, 1, 2] closed;
                        12: FixedUniform [0, 1] closed;
                        13: ProppedPoint [0, 1, 2] search;
                        14: ProppedUniform [0, 1] closed;
                        15: OverhangPoint [0, 1, 2] closed;
                        16: OverhangUniform [0, 1, 2] search;
                    );
                    rows += 1;
                    errors += usize::from(error);
                    coverage[kind][what] += 1;
                }
                println!(
                    "{}: {rows} replayed rows, {errors} error rows, {:.3} seconds",
                    $file,
                    started.elapsed().as_secs_f64()
                );
                for (kind, counts) in coverage.iter().enumerate() {
                    for (what, count) in counts.iter().enumerate() {
                        assert!(
                            *count > 0,
                            "{} {} {} missing",
                            $file,
                            FUNCTIONS[kind],
                            WHAT[what]
                        );
                    }
                }
                assert_eq!((rows, errors), ($rows, 326), "{}", $file);
                assert!(failures.is_empty(), "{}", failures.join("\n"));
            }
        }
    };
}
precision!(
    double,
    f64,
    "beams.tsv",
    4591,
    rm_beams_reactions,
    rm_beams_at,
    rm_beams_extremes,
    rm_beams_search_extremes
);
precision!(
    single,
    f32,
    "beams_f32.tsv",
    4498,
    rm_beams_reactions_f32,
    rm_beams_at_f32,
    rm_beams_extremes_f32,
    rm_beams_search_extremes_f32
);

const ENGINE_FUNCTIONS: [&str; 10] = [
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

macro_rules! continuous_core {
    ($spans:ident, $rest:ident, $ends:ident, $t:ty; $($n:literal),*) => {
        match $spans.len() { $($n => {
            let a: [ricemath_beams::SpanLoad<$t>; $n] = $spans.try_into().unwrap();
            if $ends {
                ricemath_beams::continuous_span_ends(&a).map(|v| v.iter().flat_map(|v|
                    [v.moment_left, v.moment_right, v.shear_left, v.shear_right]).collect())
            } else {
                ricemath_beams::continuous_at(&a, count($rest[0]), $rest[1], $rest[2], $rest[3])
                    .map(|v| vec![v.shear, v.moment, v.slope, v.deflection])
            }
        },)* _ => unreachable!() }
    };
}

macro_rules! influence {
    ($out:ident, $core:ident, $ffi:ident, $detail:ident; $($arg:expr),*) => {{
        let want = ricemath_beams::$core($($arg),*).map(|v| vec![v]);
        // SAFETY: out is aligned and writable for one scalar.
        let status = unsafe { $ffi($($arg,)* &raw mut $out, $detail) };
        (want, status, vec![$out])
    }};
}

macro_rules! engine_helpers {
    ($t:ty, $r:ident, $at:ident, $ex:ident, $ia:ident, $ib:ident, $is:ident, $im:ident, $ma:ident, $mm:ident, $ce:ident, $ca:ident) => {
        fn count(v: $t) -> usize { v.to_string().parse().unwrap() }
            fn loaded(kind: usize, what: &str, c: &[$t], call: &[$t], detail: *mut RmBeamsErrorDetail)
                -> (Result<Vec<$t>, Error>, i32, Vec<$t>) {
                let offset = usize::from(kind == 1);
                let support = if offset == 0 { 0 } else { count(c[0]) };
                let supports = [Supports::SimpleSimple, Supports::FixedFree, Supports::FixedFixed, Supports::FixedSimple][support];
                let raw: Vec<_> = c[offset + 2..].chunks_exact(5).map(|v| RmBeamsLoad {
                    kind: u32::try_from(count(v[0])).unwrap(), args: [v[1], v[2], v[3], v[4]],
                }).collect();
                assert_eq!(raw.len(), count(c[offset + 1]));
                let loads: Vec<_> = raw.iter().map(|v| match v.kind {
                    0 => Load::Point { a: v.args[0], p: v.args[1] },
                    1 => Load::Couple { a: v.args[0], m: v.args[1] },
                    2 => Load::Distributed { a1: v.args[0], a2: v.args[1], w1: v.args[2], w2: v.args[3] },
                    _ => unreachable!(),
                }).collect();
                let core = if offset == 0 { LoadedBeam::simple(c[0], &loads) }
                    else { LoadedBeam::new(c[1], supports, &loads) };
                let raw = RmBeamsLoadedBeam { length: c[offset], supports: u32::try_from(support).unwrap(), loads: raw.as_ptr(), count: raw.len() };
                match what {
                    "new" | "reactions" => {
                        if what == "new" { assert!(core.is_err()); }
                        let want = core.and_then(|b| b.reactions()).map(|v| vec![v.force_a, v.force_b, v.moment_a, v.moment_b]);
                        let mut out = RmBeamsReactions { force_a: 1.0, force_b: 2.0, moment_a: 3.0, moment_b: 4.0 };
                        // SAFETY: raw borrows live load storage; out is separate and writable.
                        let status = unsafe { $r(&raw const raw, &raw mut out, detail) };
                        (want, status, vec![out.force_a, out.force_b, out.moment_a, out.moment_b])
                    }
                    "at" => {
                        let want = core.and_then(|b| b.at(call[0], call[1], call[2])).map(|v| vec![v.shear, v.moment, v.slope, v.deflection]);
                        let mut out = RmBeamsResponse { shear: 1.0, moment: 2.0, slope: 3.0, deflection: 4.0 };
                        // SAFETY: raw borrows live load storage; out is separate and writable.
                        let status = unsafe { $at(&raw const raw, call[0], call[1], call[2], &raw mut out, detail) };
                        (want, status, vec![out.shear, out.moment, out.slope, out.deflection])
                    }
                    "extremes" => {
                        let couples: Vec<_> = loads.iter().filter_map(|v| match v { Load::Couple { a, .. } => Some(*a), _ => None }).collect();
                        let want = core.and_then(|b| search_extremes(&b, call[0], call[1], &couples)).map(|v| extreme_fields(v).to_vec());
                        let mut out = RmBeamsExtremes { moment_value: 1.0, moment_x: 2.0, deflection_value: 3.0, deflection_x: 4.0 };
                        // SAFETY: raw borrows live load storage; out is separate and writable.
                        let status = unsafe { $ex(&raw const raw, call[0], call[1], &raw mut out, detail) };
                        (want, status, vec![out.moment_value, out.moment_x, out.deflection_value, out.deflection_x])
                    }
                    _ => unreachable!(),
                }
            }

            fn plain(kind: usize, c: &[$t], detail: *mut RmBeamsErrorDetail) -> (Result<Vec<$t>, Error>, i32, Vec<$t>) {
                if kind <= 5 {
                    let mut out = 1.0;
                    return match kind {
                        2 => influence!(out, influence_reaction_a, $ia, detail; c[0], c[1]),
                        3 => influence!(out, influence_reaction_b, $ib, detail; c[0], c[1]),
                        4 => influence!(out, influence_shear, $is, detail; c[0], c[1], c[2]),
                        5 => influence!(out, influence_moment, $im, detail; c[0], c[1], c[2]),
                        _ => unreachable!(),
                    };
                }
                if kind <= 7 {
                    let offset = if kind == 6 { 2 } else { 1 };
                    let (n, ns) = (count(c[offset]), count(c[offset + 1]));
                    assert_eq!(c.len(), offset + 2 + n + ns);
                    let (axles, spacings) = c[offset + 2..].split_at(n);
                    let mut out = RmBeamsMovingMoment { value: 1.0, section: 2.0, front: 3.0 };
                    let (want, status) = if kind == 6 {
                        let want = ricemath_beams::moving_max_moment_at(c[0], c[1], axles, spacings);
                        // SAFETY: slices are live for their given counts; out is separate and writable.
                        (want, unsafe { $ma(c[0], c[1], axles.as_ptr(), n, spacings.as_ptr(), ns, &raw mut out, detail) })
                    } else {
                        let want = ricemath_beams::moving_max_moment(c[0], axles, spacings);
                        // SAFETY: slices are live for their given counts; out is separate and writable.
                        (want, unsafe { $mm(c[0], axles.as_ptr(), n, spacings.as_ptr(), ns, &raw mut out, detail) })
                    };
                    return (want.map(|v| vec![v.value, v.section, v.front]), status, vec![out.value, out.section, out.front]);
                }
                continuous(kind == 8, c, detail)
            }

            fn continuous(ends: bool, c: &[$t], detail: *mut RmBeamsErrorDetail) -> (Result<Vec<$t>, Error>, i32, Vec<$t>) {
                let n = count(c[0]);
                let spans: Vec<_> = c[1..1 + 4 * n].chunks_exact(4).map(|v| SpanLoad { length: v[0], w: v[1], p: v[2], a: v[3] }).collect();
                let raw: Vec<_> = spans.iter().map(|v| RmBeamsSpanLoad { length: v.length, w: v.w, p: v.p, a: v.a }).collect();
                let rest = &c[1 + 4 * n..];
                let want = continuous_core!(spans, rest, ends, $t; 0, 1, 2, 3, 4, 5);
                if ends {
                    let mut out = vec![RmBeamsSpanEnds { moment_left: 1.0, moment_right: 2.0, shear_left: 3.0, shear_right: 4.0 }; n.max(1)];
                    // SAFETY: raw has n readable spans; out has at least n separate writable items.
                    let status = unsafe { $ce(raw.as_ptr(), n, out.as_mut_ptr(), detail) };
                    (want, status, out.iter().flat_map(|v| [v.moment_left, v.moment_right, v.shear_left, v.shear_right]).collect())
                } else {
                    let mut out = RmBeamsResponse { shear: 1.0, moment: 2.0, slope: 3.0, deflection: 4.0 };
                    // SAFETY: raw has n readable spans; out is separate and writable.
                    let status = unsafe { $ca(raw.as_ptr(), n, count(rest[0]), rest[1], rest[2], rest[3], &raw mut out, detail) };
                    (want, status, vec![out.shear, out.moment, out.slope, out.deflection])
                }
            }

    };
}

macro_rules! engine_precision {
    ($module:ident, $t:ty, $file:literal, $total:literal, $engine:literal,
     $r:ident, $at:ident, $ex:ident, $ia:ident, $ib:ident, $is:ident, $im:ident,
     $ma:ident, $mm:ident, $ce:ident, $ca:ident) => {
        mod $module {
            use super::*;
            use ricemath_beams::{Load, LoadedBeam, SpanLoad, Supports};
            // Given both fixtures, when all ten functions run, then bits, markers and errors match core.
            #[test]
            fn every_engine_and_function_fixture_matches_core_bits_and_errors() {

                engine_helpers!($t, $r, $at, $ex, $ia, $ib, $is, $im, $ma, $mm, $ce, $ca);
                let started = std::time::Instant::now();
                let mut failures = Vec::new();
                let mut coverage = [0; 10];
                let (mut rows, mut errors, mut engine_rows, mut mismatch_rows) = (0, 0, 0, 0);
                for line in include_str!(concat!("../../tests/fixtures/", $file)).lines() {
                    if line.starts_with('#') || line.starts_with("function\t") { continue; }
                    let fields: Vec<_> = line.split('\t').collect();
                    let Some(kind) = ENGINE_FUNCTIONS.iter().position(|f| *f == fields[0]) else { continue; };
                    let (ctor, call) = fields[3].split_once(';').unwrap();
                    let (ctor, call) = (numbers::<$t>(ctor).unwrap(), numbers::<$t>(call).unwrap());
                    let mut detail = dirty_detail();
                    let (want, status, got) = if kind < 2 { loaded(kind, fields[1], &ctor, &call, &raw mut detail) } else { plain(kind, &ctor, &raw mut detail) };
                    check_detail(want.as_ref().err(), engine_args(kind, fields[1]), &detail);
                    let (fresh_ctor, fresh_call) = (ctor.clone(), call.clone());
                    let (_, null_status, null_got) = if kind < 2 {
                        loaded(kind, fields[1], &fresh_ctor, &fresh_call, core::ptr::null_mut())
                    } else { plain(kind, &fresh_ctor, core::ptr::null_mut()) };
                    assert_eq!(null_status, status);
                    assert_eq!(null_got.iter().map(|v| v.to_bits()).collect::<Vec<_>>(),
                        got.iter().map(|v| v.to_bits()).collect::<Vec<_>>());
                    let bits: Vec<_> = got.iter().map(|v| v.to_bits()).collect();
                    let ok = match want {
                        Ok(v) => status == 0 && bits == v.iter().map(|v| v.to_bits()).collect::<Vec<_>>(),
                        Err(e) => {
                            errors += 1;
                            mismatch_rows += usize::from(matches!(e, Error::LengthMismatch { name: "spacings", .. }));
                            let marker: Vec<$t> = (0..got.len()).map(|q| [1.0, 2.0, 3.0, 4.0][q % 4]).collect();
                            status == expected_code(&e, engine_args(kind, fields[1])) && bits == marker.iter().map(|v| v.to_bits()).collect::<Vec<_>>()
                        }
                    };
                    if !ok { failures.push(format!("{} {} {} case {}: status {status}, bits {bits:?}", $file, fields[0], fields[1], fields[2])); }
                    coverage[kind] += 1;
                    engine_rows += usize::from(kind < 2);
                    rows += 1;
                }
                println!("{}: {rows} replayed rows ({engine_rows} engine, {} plain), {errors} error rows, {:.3} seconds", $file, rows - engine_rows, started.elapsed().as_secs_f64());
                assert_eq!((rows, engine_rows, rows - engine_rows, errors), ($total, $engine, 395, 70));
                assert!(coverage.iter().all(|n| *n > 0));
                assert!(mismatch_rows > 0);
                assert!(failures.is_empty(), "{}", failures.join("\n"));
            }
        }
    };
}
engine_precision! { engine_double, f64, "beams.tsv", 898, 503,
rm_beams_loaded_reactions, rm_beams_loaded_at, rm_beams_loaded_extremes,
rm_beams_influence_reaction_a, rm_beams_influence_reaction_b, rm_beams_influence_shear, rm_beams_influence_moment,
rm_beams_moving_max_moment_at, rm_beams_moving_max_moment, rm_beams_continuous_span_ends, rm_beams_continuous_at }
engine_precision! { engine_single, f32, "beams_f32.tsv", 876, 481,
rm_beams_loaded_reactions_f32, rm_beams_loaded_at_f32, rm_beams_loaded_extremes_f32,
rm_beams_influence_reaction_a_f32, rm_beams_influence_reaction_b_f32, rm_beams_influence_shear_f32, rm_beams_influence_moment_f32,
rm_beams_moving_max_moment_at_f32, rm_beams_moving_max_moment_f32, rm_beams_continuous_span_ends_f32, rm_beams_continuous_at_f32 }
