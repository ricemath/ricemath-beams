//! Replay the beam fixtures through the exported C boundary against the Rust core.
use ricemath_beams::{Beam, ClosedFormExtremes, Error, Extremes, Float, search_extremes};
use ricemath_beams_capi::*;

const FUNCTIONS: [&str; 17] = [
    "simple_point", "simple_uniform", "simple_partial_uniform", "simple_triangular",
    "simple_couple", "simple_end_moments", "cantilever_point", "cantilever_uniform",
    "cantilever_end_couple", "cantilever_partial_uniform", "cantilever_triangular",
    "fixed_point", "fixed_uniform", "propped_point", "propped_uniform",
    "overhang_point", "overhang_uniform",
];
const WHAT: [&str; 4] = ["new", "reactions", "at", "extremes"];

struct Row<T> {
    label: String,
    what: usize,
    raw: RmBeamsBeam<T>,
    call: Vec<T>,
}

fn numbers<T: Float>(s: &str) -> Vec<T> {
    if s == "-" { return Vec::new(); }
    s.split(,).map(|v| T::from_f64(v.parse::<f64>().unwrap())).collect()
}

fn extreme_fields<T>(v: Extremes<T>) -> [T; 4] {
    [v.moment.value, v.moment.x, v.deflection.value, v.deflection.x]
}

fn last_error() -> RmBeamsError {
    let mut record = error_record(&Error::NoValue { reason: "marker" });
    // SAFETY: record is aligned, writable and valid for the entire C call.
    assert_eq!(unsafe { rm_beams_last_error(&raw mut record) }, 0);
    record
}

macro_rules! precision {
    ($module:ident, $t:ty, $file:literal, $rows:literal, $reactions:ident, $at:ident, $extremes:ident, $search:ident) => {
        mod $module {
            use super::*;

            fn compare(
                want: Result<[$t; 4], Error>, status: i32, got: [$t; 4],
                row: &Row<$t>, operation: &str, failures: &mut Vec<String>,
            ) -> bool {
                let bits = got.map(<$t>::to_bits);
                let (ok, error) = match want {
                    Ok(v) => (status == 0 && bits == v.map(<$t>::to_bits), false),
                    Err(e) => (
                        status == error_status(&e)
                            && bits == [1.0 as $t, 2.0, 3.0, 4.0].map(<$t>::to_bits)
                            && last_error() == error_record(&e),
                        true,
                    ),
                };
                if !ok { failures.push(format!("{} {operation}: status {status}, bits {bits:?}", row.label)); }
                error
            }

            fn replay<B: Beam<$t>>(
                row: &Row<$t>, core: Result<B, Error>,
                peak: impl FnOnce(&B, $t, $t) -> Result<Extremes<$t>, Error>,
                failures: &mut Vec<String>,
            ) -> bool {
                let raw = &row.raw;
                let call = &row.call;
                match row.what {
                    0 | 1 => {
                        if row.what == 0 && core.is_ok() {
                            failures.push(format!("{}: constructor unexpectedly succeeded", row.label));
                        }
                        let want = core.and_then(|b| b.reactions())
                            .map(|v| [v.force_a, v.force_b, v.moment_a, v.moment_b]);
                        let mut out = RmBeamsReactions { force_a: 1.0, force_b: 2.0, moment_a: 3.0, moment_b: 4.0 };
                        // SAFETY: raw and out are separate, aligned live records of the correct precision.
                        let status = unsafe { $reactions(raw, &raw mut out) };
                        compare(want, status, [out.force_a, out.force_b, out.moment_a, out.moment_b], row, "reactions", failures)
                    }
                    2 => {
                        let want = core.and_then(|b| b.at(call[0], call[1], call[2]))
                            .map(|v| [v.shear, v.moment, v.slope, v.deflection]);
                        let mut out = RmBeamsResponse { shear: 1.0, moment: 2.0, slope: 3.0, deflection: 4.0 };
                        // SAFETY: raw and out are separate, aligned live records of the correct precision.
                        let status = unsafe { $at(raw, call[0], call[1], call[2], &raw mut out) };
                        compare(want, status, [out.shear, out.moment, out.slope, out.deflection], row, "at", failures)
                    }
                    3 => {
                        let positions = [raw.args[1]];
                        let couples = if raw.kind == 4 { &positions[..] } else { &[] };
                        let want_search = core.as_ref().map_err(|e| *e)
                            .and_then(|b| search_extremes(b, call[0], call[1], couples))
                            .map(extreme_fields);
                        let want = core.and_then(|b| peak(&b, call[0], call[1])).map(extreme_fields);
                        let mut out = RmBeamsExtremes { moment_value: 1.0, moment_x: 2.0, deflection_value: 3.0, deflection_x: 4.0 };
                        // SAFETY: raw and out are separate, aligned live records of the correct precision.
                        let status = unsafe { $extremes(raw, call[0], call[1], &raw mut out) };
                        let error = compare(want, status, [out.moment_value, out.moment_x, out.deflection_value, out.deflection_x], row, "extremes", failures);
                        out = RmBeamsExtremes { moment_value: 1.0, moment_x: 2.0, deflection_value: 3.0, deflection_x: 4.0 };
                        // SAFETY: couples is live for its length; raw and out are valid and separate.
                        let status = unsafe { $search(raw, call[0], call[1], couples.as_ptr(), couples.len(), &raw mut out) };
                        compare(want_search, status, [out.moment_value, out.moment_x, out.deflection_value, out.deflection_x], row, "search_extremes", failures);
                        error
                    }
                    _ => unreachable!(),
                }
            }

            #[test]
            fn every_beam_fixture_matches_core_bits_and_errors() {
                let started = std::time::Instant::now();
                let mut failures = Vec::new();
                let mut coverage = [[0; 4]; 17];
                let (mut rows, mut errors) = (0, 0);
                for line in include_str!(concat!("../../tests/fixtures/", $file)).lines() {
                    if line.starts_with(#) || line.starts_with("function\t") { continue; }
                    let fields: Vec<_> = line.split(t).take(4).collect();
                    let Some(kind) = FUNCTIONS.iter().position(|f| *f == fields[0]) else { continue; };
                    let what = WHAT.iter().position(|w| *w == fields[1]).unwrap();
                    let (ctor, call) = fields[3].split_once(
