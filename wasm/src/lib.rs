//! Plain C ABI WebAssembly module: one instance is for one thread.
//! A Rust panic is a trap (`WebAssembly.RuntimeError`); the module allocates its lists.
mod uncertain;

use core::{
    cell::RefCell,
    ffi::{CStr, c_char},
};
use ricemath_beams::influence::{influence_deflection, influence_slope};
use ricemath_beams::stiffness::StiffnessSpan;
use ricemath_beams::whole_task::{BeamCase, beam_check};
use ricemath_beams::{
    Beam, Error, Extremes, Float, LoadedBeam, SpanEnds, SpanLoad, influence_moment,
    influence_reaction_a, influence_reaction_b, influence_shear, moving_max_moment,
    moving_max_moment_at, search_extremes,
};
use ricemath_beams_capi::{
    AnyBeam, KIND_ARGS, RmBeamsLoad, continuous_at_dyn, couple_positions, error_status,
    load_from_c, node_support_from_code, rm_beams_status_name, rm_beams_version, span_ends_dyn,
    stiffness_at_dyn, stiffness_solve_dyn, supports_from_code,
};

/// `RmBeamsError`
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmBeamsError {
    /// `expected`
    pub expected: u64,
    /// `found`
    pub found: u64,
    /// `status`
    pub status: i32,
    /// `name`
    pub name: [c_char; 28],
    /// `reason`
    pub reason: [c_char; 80],
}
fn copy_text<const N: usize>(out: &mut [c_char; N], s: &str) {
    for (dst, src) in out.iter_mut().take(N - 1).zip(s.bytes()) {
        *dst = c_char::from_ne_bytes([src]);
    }
}
/// Convert a core error into the WebAssembly error record.
#[must_use]
pub fn error_record(e: &Error) -> RmBeamsError {
    let mut r = blank_error(error_status(e));
    match e {
        Error::InvalidInput { name, reason } => {
            copy_text(&mut r.name, name);
            copy_text(&mut r.reason, reason);
        }
        Error::LengthMismatch {
            name,
            expected,
            found,
        } => {
            copy_text(&mut r.name, name);
            r.expected = *expected as u64;
            r.found = *found as u64;
        }
        Error::NoValue { reason } => copy_text(&mut r.reason, reason),
        _ => {}
    }
    r
}

/// Fixture function names, indexed by their stable function number.
pub const FUNCTION_NAMES: [&CStr; 34] = [
    c"simple_point",
    c"simple_uniform",
    c"simple_partial_uniform",
    c"simple_triangular",
    c"simple_couple",
    c"simple_end_moments",
    c"cantilever_point",
    c"cantilever_uniform",
    c"cantilever_end_couple",
    c"cantilever_partial_uniform",
    c"cantilever_triangular",
    c"fixed_point",
    c"fixed_uniform",
    c"propped_point",
    c"propped_uniform",
    c"overhang_point",
    c"overhang_uniform",
    c"loaded_beam",
    c"loaded_beam_supports",
    c"influence_reaction_a",
    c"influence_reaction_b",
    c"influence_shear",
    c"influence_moment",
    c"moving_max_moment_at",
    c"moving_max_moment",
    c"continuous_span_ends",
    c"continuous_at",
    c"influence_deflection",
    c"influence_slope",
    c"search_extremes",
    c"continuous_extremes",
    c"stiffness_solve",
    c"stiffness_at",
    c"beam_check",
];
/// Construct and validate a beam, returning no values.
pub const WHAT_NEW: u32 = 0;
/// Return the four support reactions.
pub const WHAT_REACTIONS: u32 = 1;
/// Return the response at a position.
pub const WHAT_AT: u32 = 2;
/// Return moment and deflection extremes and their positions.
pub const WHAT_EXTREMES: u32 = 3;
/// Reserved plain function operation.
pub const WHAT_VALUE: u32 = 4;
/// An unsupported function, operation or argument count.
pub const RM_BEAMS_WASM_BAD_CALL: i32 = 100;

/// Failure of the call protocol or of the core calculation.
#[derive(Debug)]
pub enum Fault {
    /// Unsupported function, operation or argument count.
    BadCall(&'static str),
    /// Error from uncertainty propagation.
    Uncertain(Box<RmBeamsError>),
    /// Checked core error.
    Core(Error),
}
impl From<Error> for Fault {
    fn from(e: Error) -> Self {
        Self::Core(e)
    }
}
/// Dispatch fixture arguments to the checked core functions.
/// # Errors
/// Returns a protocol fault or the error reported by the core calculation.
pub fn call<T: Float>(
    function: u32,
    what: u32,
    args: &[f64],
    out: &mut Vec<f64>,
) -> Result<(), Fault> {
    out.clear();
    if what >= 10 {
        return if size_of::<T>() == 4 {
            uncertain::call_f32(function, what - 10, args, out)
        } else {
            uncertain::call_f64(function, what - 10, args, out)
        };
    }
    match function {
        17 | 18 => loaded::<T>(function == 18, what, args, out),
        19..=33 if what == WHAT_VALUE => value::<T>(function, args, out),
        19..=30 | 33 => Err(Fault::BadCall("unsupported operation")),
        _ => beam_type::<T>(function, what, args, out),
    }
}
const WRONG_COUNT: Fault = Fault::BadCall("wrong argument count");
/// Number of values that follow the beam for a beam operation.
fn extra_count(what: u32) -> Result<usize, Fault> {
    match what {
        WHAT_NEW | WHAT_REACTIONS => Ok(0),
        WHAT_AT => Ok(3),
        WHAT_EXTREMES => Ok(2),
        _ => Err(Fault::BadCall("unsupported operation")),
    }
}
/// Remove the first `n` values of the list.
fn take<'a>(args: &mut &'a [f64], n: usize) -> Result<&'a [f64], Fault> {
    let head = args.get(..n).ok_or(WRONG_COUNT)?;
    *args = args.get(n..).ok_or(WRONG_COUNT)?;
    Ok(head)
}
/// Remove the first `n` values of the list and convert them.
fn floats<T: Float>(args: &mut &[f64], n: usize) -> Result<Vec<T>, Fault> {
    Ok(take(args, n)?.iter().copied().map(T::from_f64).collect())
}
fn float<T: Float>(args: &mut &[f64]) -> Result<T, Fault> {
    let &[v] = take(args, 1)? else {
        return Err(WRONG_COUNT);
    };
    Ok(T::from_f64(v))
}
/// Remove a count or a code: a whole number from 0 to 4294967295.
fn whole(args: &mut &[f64]) -> Result<u32, Fault> {
    let &[v] = take(args, 1)? else {
        return Err(WRONG_COUNT);
    };
    // Adding zero turns -0 into 0; the parse refuses fractions, signs and large values.
    (v + 0.0)
        .to_string()
        .parse()
        .map_err(|_| Fault::BadCall("not a whole number"))
}
fn size(args: &mut &[f64]) -> Result<usize, Fault> {
    usize::try_from(whole(args)?).map_err(|_| WRONG_COUNT)
}
fn end(args: &[f64]) -> Result<(), Fault> {
    if args.is_empty() {
        Ok(())
    } else {
        Err(WRONG_COUNT)
    }
}
fn loaded<T: Float>(
    with_supports: bool,
    what: u32,
    mut args: &[f64],
    out: &mut Vec<f64>,
) -> Result<(), Fault> {
    let extra = extra_count(what)?;
    let code = if with_supports {
        Some(whole(&mut args)?)
    } else {
        None
    };
    let length = float::<T>(&mut args)?;
    let mut raw = Vec::new();
    for _ in 0..size(&mut args)? {
        let kind = whole(&mut args)?;
        let values = floats::<T>(&mut args, 4)?;
        let values = values.try_into().map_err(|_| WRONG_COUNT)?;
        raw.push(RmBeamsLoad { kind, args: values });
    }
    let rest = floats::<T>(&mut args, extra)?;
    end(args)?;
    let supports = code.map(supports_from_code).transpose()?;
    let loads = raw.iter().map(load_from_c).collect::<Result<Vec<_>, _>>()?;
    let beam = match supports {
        Some(supports) => LoadedBeam::new(length, supports, &loads)?,
        None => LoadedBeam::simple(length, &loads)?,
    };
    respond(&beam, what, &rest, out, |e, i| {
        search_extremes(&beam, e, i, &couple_positions(&loads))
    })
}
fn value<T: Float>(function: u32, mut args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    let args = &mut args;
    let result: Vec<T> = match function {
        19..=22 => {
            let span = float(args)?;
            let section = if function > 20 {
                Some(float(args)?)
            } else {
                None
            };
            let load_x = float(args)?;
            end(args)?;
            vec![match (function, section) {
                (19, _) => influence_reaction_a(span, load_x)?,
                (20, _) => influence_reaction_b(span, load_x)?,
                (21, Some(section)) => influence_shear(span, section, load_x)?,
                (_, Some(section)) => influence_moment(span, section, load_x)?,
                (_, None) => return Err(WRONG_COUNT),
            }]
        }
        23 | 24 => {
            let span = float(args)?;
            let section = if function == 23 {
                Some(float(args)?)
            } else {
                None
            };
            let (n, ns) = (size(args)?, size(args)?);
            let axles = floats::<T>(args, n)?;
            let spacings = floats::<T>(args, ns)?;
            end(args)?;
            let m = match section {
                Some(section) => moving_max_moment_at(span, section, &axles, &spacings)?,
                None => moving_max_moment(span, &axles, &spacings)?,
            };
            vec![m.value, m.section, m.front]
        }
        27 | 28 => {
            let [span, section, load_x, e, i] = [(); 5].map(|()| float::<T>(args));
            let (span, section, load_x, e, i) = (span?, section?, load_x?, e?, i?);
            end(args)?;
            vec![if function == 27 {
                influence_deflection(span, section, load_x, e, i)?
            } else {
                influence_slope(span, section, load_x, e, i)?
            }]
        }
        29 => searched::<T>(args)?,
        31 | 32 => stiffness::<T>(function, args)?,
        33 => whole_beam::<T>(args)?,
        _ => continuous::<T>(function, args)?,
    };
    out.extend(result.into_iter().map(T::to_f64));
    Ok(())
}
/// `beam_check`: length, case code (0 to 7), a, load (`p` or `w`), e, i, extreme fibre. The result has
/// the four reactions, the largest shear, the moment and its x, the deflection and its x, the stress
/// and the span ratio (NaN when absent).
fn whole_beam<T: Float>(args: &mut &[f64]) -> Result<Vec<T>, Fault> {
    let length = float::<T>(args)?;
    let case = whole(args)?;
    let [a, load, e, i, fibre] = [(); 5].map(|()| float::<T>(args));
    let (a, load, e, i, fibre) = (a?, load?, e?, i?, fibre?);
    end(args)?;
    let case = match case {
        0 => BeamCase::SimplePoint { a, p: load },
        1 => BeamCase::SimpleUniform { w: load },
        2 => BeamCase::CantileverPoint { a, p: load },
        3 => BeamCase::CantileverUniform { w: load },
        4 => BeamCase::FixedPoint { a, p: load },
        5 => BeamCase::FixedUniform { w: load },
        6 => BeamCase::ProppedPoint { a, p: load },
        7 => BeamCase::ProppedUniform { w: load },
        _ => {
            return Err(Error::InvalidInput {
                name: "case",
                reason: "is not one of the cases 0 to 7",
            }
            .into());
        }
    };
    let c = beam_check(length, case, e, i, fibre)?;
    let (r, x) = (c.reactions, c.extremes);
    Ok(vec![
        r.force_a,
        r.force_b,
        r.moment_a,
        r.moment_b,
        c.largest_shear,
        x.moment.value,
        x.moment.x,
        x.deflection.value,
        x.deflection.x,
        c.stress,
        c.span_ratio.unwrap_or_else(|| T::from_f64(f64::NAN)),
    ])
}
/// `search_extremes` on a beam type: the type number, its values, `e`, `i`, the couple count and the couples.
fn searched<T: Float>(args: &mut &[f64]) -> Result<Vec<T>, Fault> {
    let kind = size(args)?;
    let count = *KIND_ARGS
        .get(kind)
        .ok_or(Fault::BadCall("unsupported beam type"))?;
    let ctor = floats::<T>(args, count)?;
    let (e, i) = (float::<T>(args)?, float::<T>(args)?);
    let n = size(args)?;
    let couples = floats::<T>(args, n)?;
    end(args)?;
    let beam = AnyBeam::new(u32::try_from(kind).map_err(|_| WRONG_COUNT)?, &ctor)?;
    let r = search_extremes(&beam, e, i, &couples)?;
    Ok(vec![
        r.moment.value,
        r.moment.x,
        r.deflection.value,
        r.deflection.x,
    ])
}
/// `continuous_extremes` for 0 to 16 spans.
fn extremes_of<T: Float>(spans: &[SpanLoad<T>], e: T, i: T) -> Result<Vec<Extremes<T>>, Error> {
    macro_rules! by_count {
        ($($n:literal)*) => {
            match spans.len() {
                $($n => {
                    let a: &[SpanLoad<T>; $n] = spans.try_into().map_err(|_| Error::NoValue { reason: "span count" })?;
                    Ok(ricemath_beams::continuous::continuous_extremes(a, e, i)?.to_vec())
                })*
                _ => Err(Error::NoValue { reason: "more than 16 spans" }),
            }
        };
    }
    by_count!(0 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16)
}
/// `stiffness_solve` (31) and `stiffness_at` (32). The arguments are the span count; per span
/// `length`, `e`, `i`, the load count and five numbers per load; the node count and the node codes;
/// then, for 32, `span` and `x`.
fn stiffness<T: Float>(function: u32, args: &mut &[f64]) -> Result<Vec<T>, Fault> {
    let mut raw = Vec::new();
    for _ in 0..size(args)? {
        let [length, e, i]: [T; 3] = floats::<T>(args, 3)?.try_into().map_err(|_| WRONG_COUNT)?;
        let mut loads = Vec::new();
        for _ in 0..size(args)? {
            let kind = whole(args)?;
            let values = floats::<T>(args, 4)?.try_into().map_err(|_| WRONG_COUNT)?;
            loads.push(load_from_c(&RmBeamsLoad { kind, args: values })?);
        }
        raw.push((length, e, i, loads));
    }
    let mut supports = Vec::new();
    for _ in 0..size(args)? {
        supports.push(node_support_from_code(whole(args)?)?);
    }
    let spans: Vec<_> = raw
        .iter()
        .map(|&(length, e, i, ref loads)| StiffnessSpan {
            length,
            e,
            i,
            loads,
        })
        .collect();
    if function == 32 {
        let (span, x) = (size(args)?, float::<T>(args)?);
        end(args)?;
        let r = stiffness_at_dyn(&spans, &supports, span, x)?;
        return Ok(vec![r.shear, r.moment, r.slope, r.deflection]);
    }
    end(args)?;
    Ok(stiffness_solve_dyn(&spans, &supports)?
        .iter()
        .flat_map(|v| {
            [
                v.ends.force_a,
                v.ends.force_b,
                v.ends.moment_a,
                v.ends.moment_b,
                v.deflection_a,
                v.slope_a,
                v.deflection_b,
                v.slope_b,
            ]
        })
        .collect())
}
fn continuous<T: Float>(function: u32, args: &mut &[f64]) -> Result<Vec<T>, Fault> {
    let mut spans = Vec::new();
    for _ in 0..size(args)? {
        spans.push(SpanLoad {
            length: float::<T>(args)?,
            w: float(args)?,
            p: float(args)?,
            a: float(args)?,
        });
    }
    if function == 25 {
        end(args)?;
        let zero = T::from_f64(0.0);
        let blank = SpanEnds {
            moment_left: zero,
            moment_right: zero,
            shear_left: zero,
            shear_right: zero,
        };
        let mut ends = vec![blank; spans.len()];
        span_ends_dyn(&spans, &mut ends)?;
        return Ok(ends
            .iter()
            .flat_map(|v| [v.moment_left, v.moment_right, v.shear_left, v.shear_right])
            .collect());
    }
    if function == 30 {
        let (e, i) = (float::<T>(args)?, float::<T>(args)?);
        end(args)?;
        return Ok(extremes_of(&spans, e, i)?
            .iter()
            .flat_map(|v| {
                [
                    v.moment.value,
                    v.moment.x,
                    v.deflection.value,
                    v.deflection.x,
                ]
            })
            .collect());
    }
    let span = size(args)?;
    let (x, e, i) = (float(args)?, float(args)?, float(args)?);
    end(args)?;
    let r = continuous_at_dyn(&spans, span, x, e, i)?;
    Ok(vec![r.shear, r.moment, r.slope, r.deflection])
}
fn beam_type<T: Float>(
    function: u32,
    what: u32,
    args: &[f64],
    out: &mut Vec<f64>,
) -> Result<(), Fault> {
    let count = *KIND_ARGS
        .get(function as usize)
        .ok_or(Fault::BadCall("unsupported function"))?;
    if args.len() != count + extra_count(what)? {
        return Err(WRONG_COUNT);
    }
    let values: Vec<T> = args.iter().copied().map(T::from_f64).collect();
    let (ctor, rest) = values.split_at(count);
    let beam = AnyBeam::new(function, ctor)?;
    respond(&beam, what, rest, out, |e, i| beam.extremes(e, i))
}
/// Evaluate a beam operation on a constructed beam.
fn respond<T: Float>(
    beam: &impl Beam<T>,
    what: u32,
    rest: &[T],
    out: &mut Vec<f64>,
    extremes: impl FnOnce(T, T) -> Result<Extremes<T>, Error>,
) -> Result<(), Fault> {
    let result = match (what, rest) {
        (WHAT_NEW, []) => return Ok(()),
        (WHAT_REACTIONS, []) => {
            let r = beam.reactions()?;
            [r.force_a, r.force_b, r.moment_a, r.moment_b]
        }
        (WHAT_AT, &[x, e, i]) => {
            let r = beam.at(x, e, i)?;
            [r.shear, r.moment, r.slope, r.deflection]
        }
        (WHAT_EXTREMES, &[e, i]) => {
            let r = extremes(e, i)?;
            [
                r.moment.value,
                r.moment.x,
                r.deflection.value,
                r.deflection.x,
            ]
        }
        _ => return Err(Fault::BadCall("unsupported operation")),
    };
    out.extend(result.map(T::to_f64));
    Ok(())
}
const fn blank_error(status: i32) -> RmBeamsError {
    RmBeamsError {
        expected: 0,
        found: 0,
        status,
        name: [0; 28],
        reason: [0; 80],
    }
}
struct State {
    args: Vec<f64>,
    out: Vec<f64>,
    error: RmBeamsError,
}
std::thread_local! {
    static STATE: RefCell<State> = const { RefCell::new(State { args: Vec::new(), out: Vec::new(), error: blank_error(0) }) };
}
fn args_ptr(count: u32) -> *mut f64 {
    if count > 16_777_216 {
        return core::ptr::null_mut();
    }
    STATE.with(|s| {
        let mut s = s.borrow_mut();
        s.args.clear();
        s.args.resize(count as usize, 0.0);
        s.args.as_mut_ptr()
    })
}
fn run<T: Float>(function: u32, what: u32) -> i32 {
    STATE.with(|s| {
        let State { args, out, error } = &mut *s.borrow_mut();
        *error = match call::<T>(function, what, args, out) {
            Ok(()) => blank_error(0),
            Err(Fault::Uncertain(record)) => {
                out.clear();
                *record
            }
            Err(Fault::Core(e)) => {
                out.clear();
                let record = error_record(&e);
                debug_assert_eq!(record.status, error_status(&e));
                record
            }
            Err(Fault::BadCall(reason)) => {
                out.clear();
                let mut record = blank_error(RM_BEAMS_WASM_BAD_CALL);
                for (dst, src) in record.reason.iter_mut().take(79).zip(reason.bytes()) {
                    *dst = c_char::from_ne_bytes([src]);
                }
                record
            }
        };
        error.status
    })
}
// Keep the low 32 address bits, matching WASM32 offsets and native pointer comparisons.
fn address<T>(ptr: *const T) -> u32 {
    u32::try_from(ptr as usize & 0xffff_ffff).unwrap_or_default()
}
macro_rules! exports {
    ($($(#[$doc:meta])* fn $name:ident($($arg:ident: $ty:ty),*) -> $ret:ty $body:block)*) => {$(
        $(#[$doc])*
        // SAFETY: names are unique; exports accept only scalar values and expose module-owned storage.
        #[unsafe(no_mangle)]
        pub extern "C" fn $name($($arg: $ty),*) -> $ret $body
    )*};
}
exports! {
    /// Allocate and zero the argument list; return zero if count exceeds 16777216.
    fn rm_beams_wasm_args(count: u32) -> u32 { address(args_ptr(count)) }
    /// Run a call using f64 arithmetic; return the status.
    fn rm_beams_wasm_call(function: u32, what: u32) -> i32 { run::<f64>(function, what) }
    /// Round every input to f32 and run using f32 arithmetic; return the status.
    fn rm_beams_wasm_call_f32(function: u32, what: u32) -> i32 { run::<f32>(function, what) }
    /// Address of the last call's f64 result list.
    fn rm_beams_wasm_result_ptr() -> u32 { STATE.with(|s| address(s.borrow().out.as_ptr())) }
    /// Number of f64 values in the last call's result list.
    fn rm_beams_wasm_result_len() -> u32 { STATE.with(|s| u32::try_from(s.borrow().out.len()).unwrap_or_default()) }
    /// Address of the calling thread's last error record.
    fn rm_beams_wasm_error_ptr() -> u32 { STATE.with(|s| address(&raw const s.borrow().error)) }
    /// Number of named functions, including reserved functions.
    fn rm_beams_wasm_function_count() -> u32 { 34 }
    /// Address of a nul-terminated function name, or zero for an unknown number.
    fn rm_beams_wasm_function_name(function: u32) -> u32 { FUNCTION_NAMES.get(function as usize).map_or(0, |s| address(s.as_ptr())) }
    /// Address of the nul-terminated status name.
    fn rm_beams_wasm_status_name(status: i32) -> u32 { if status == RM_BEAMS_WASM_BAD_CALL { address(c"bad_call".as_ptr()) } else { address(rm_beams_status_name(status)) } }
    /// Address of the nul-terminated core version string.
    fn rm_beams_wasm_version() -> u32 { address(rm_beams_version()) }
}
#[cfg(test)]
mod tests {
    use super::*;
    use ricemath_beams::*;
    // A name in both glob imports must be explicit.
    use ricemath_beams::{continuous_at, continuous_span_ends};
    fn same<A: core::fmt::Debug + PartialEq + ?Sized>(got: &A, want: &A) {
        assert_eq!(got, want);
    }
    fn bits(values: &[f64]) -> Vec<u64> {
        values.iter().map(|v| v.to_bits()).collect()
    }
    macro_rules! check {
        ($t:ty; $($k:literal => $b:expr, $ext:expr;)*) => {$(
            let b = $b.unwrap();
            let mut args = vec![4.0, 1.0, 3.0, 2.0]; args.truncate(KIND_ARGS[$k]);
            let mut out = vec![99.0];
            call::<$t>($k, WHAT_NEW, &args, &mut out).unwrap(); same(&out.len(), &0);
            let r = b.reactions().unwrap(); let a = b.at(1.5, 2.0, 3.0).unwrap(); let e = ($ext)(&b).unwrap();
            for (what, extra, want) in [
                (WHAT_REACTIONS, vec![], [r.force_a, r.force_b, r.moment_a, r.moment_b]),
                (WHAT_AT, vec![1.5, 2.0, 3.0], [a.shear, a.moment, a.slope, a.deflection]),
                (WHAT_EXTREMES, vec![2.0, 3.0], [e.moment.value, e.moment.x, e.deflection.value, e.deflection.x]),
            ] {
                let mut input = args.clone(); input.extend(extra);
                call::<$t>($k, what, &input, &mut out).unwrap();
                same(&bits(&out), &bits(&want.map(f64::from)));
            }
        )*};
    }
    // Given the moved record, when built from core errors, then its layout, bytes and cuts stay fixed.
    #[test]
    fn error_record_layout_and_cuts() {
        use core::mem::{offset_of, size_of};
        assert_eq!(size_of::<RmBeamsError>(), 128);
        assert_eq!(
            [
                offset_of!(RmBeamsError, expected),
                offset_of!(RmBeamsError, found),
                offset_of!(RmBeamsError, status),
                offset_of!(RmBeamsError, name),
                offset_of!(RmBeamsError, reason)
            ],
            [0, 8, 16, 20, 48]
        );
        let r = error_record(&Error::LengthMismatch {
            name: "args",
            expected: 4,
            found: 1,
        });
        assert_eq!((r.status, r.expected, r.found), (2, 4, 1));
        assert_eq!(r.reason, [0; 80]);
        let r = error_record(&Error::InvalidInput {
            name: "abcdefghijklmnopqrstuvwxyz012345",
            reason: "xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx",
        });
        assert_eq!(r.name[27], 0);
        assert_eq!(
            r.name[..27],
            b"abcdefghijklmnopqrstuvwxyz0".map(|v| c_char::from_ne_bytes([v]))
        );
        assert_eq!(r.reason[..79], [c_char::from_ne_bytes(*b"x"); 79]);
        assert_eq!(r.reason[79], 0);
    }
    macro_rules! precision {
        ($t:ty) => { check!($t;
            0 => SimplePoint::<$t>::new(4.0, 1.0, 3.0), |b: &SimplePoint<$t>| b.extremes(2.0, 3.0);
            1 => SimpleUniform::<$t>::new(4.0, 1.0), |b: &SimpleUniform<$t>| b.extremes(2.0, 3.0);
            2 => SimplePartialUniform::<$t>::new(4.0, 1.0, 3.0, 2.0), |b: &SimplePartialUniform<$t>| search_extremes(b, 2.0, 3.0, &[]);
            3 => SimpleTriangular::<$t>::new(4.0, 1.0), |b: &SimpleTriangular<$t>| b.extremes(2.0, 3.0);
            4 => SimpleCouple::<$t>::new(4.0, 1.0, 3.0), |b: &SimpleCouple<$t>| search_extremes(b, 2.0, 3.0, &[1.0]);
            5 => SimpleEndMoments::<$t>::new(4.0, 1.0, 3.0), |b: &SimpleEndMoments<$t>| search_extremes(b, 2.0, 3.0, &[]);
            6 => CantileverPoint::<$t>::new(4.0, 1.0, 3.0), |b: &CantileverPoint<$t>| b.extremes(2.0, 3.0);
            7 => CantileverUniform::<$t>::new(4.0, 1.0), |b: &CantileverUniform<$t>| b.extremes(2.0, 3.0);
            8 => CantileverEndCouple::<$t>::new(4.0, 1.0), |b: &CantileverEndCouple<$t>| b.extremes(2.0, 3.0);
            9 => CantileverPartialUniform::<$t>::new(4.0, 1.0, 3.0, 2.0), |b: &CantileverPartialUniform<$t>| b.extremes(2.0, 3.0);
            10 => CantileverTriangular::<$t>::new(4.0, 1.0), |b: &CantileverTriangular<$t>| b.extremes(2.0, 3.0);
            11 => FixedPoint::<$t>::new(4.0, 1.0, 3.0), |b: &FixedPoint<$t>| b.extremes(2.0, 3.0);
            12 => FixedUniform::<$t>::new(4.0, 1.0), |b: &FixedUniform<$t>| b.extremes(2.0, 3.0);
            13 => ProppedPoint::<$t>::new(4.0, 1.0, 3.0), |b: &ProppedPoint<$t>| search_extremes(b, 2.0, 3.0, &[]);
            14 => ProppedUniform::<$t>::new(4.0, 1.0), |b: &ProppedUniform<$t>| b.extremes(2.0, 3.0);
            15 => OverhangPoint::<$t>::new(4.0, 1.0, 3.0), |b: &OverhangPoint<$t>| b.extremes(2.0, 3.0);
            16 => OverhangUniform::<$t>::new(4.0, 1.0, 3.0), |b: &OverhangUniform<$t>| search_extremes(b, 2.0, 3.0, &[]);
        ); };
    }
    const LOADS: [f64; 17] = [
        6.0, 3.0, 0.0, 2.0, 10.0, 0.0, 0.0, 1.0, 3.0, 4.0, 0.0, 0.0, 2.0, 1.0, 5.0, 2.0, 3.0,
    ];
    const SPANS: [f64; 9] = [2.0, 4.0, 3.0, 0.0, 0.0, 4.0, 3.0, 2.0, 1.0];
    // Run through the export; return the status, the result count and the record.
    fn exported(
        run: extern "C" fn(u32, u32) -> i32,
        function: u32,
        what: u32,
        args: &[f64],
    ) -> (i32, u32, RmBeamsError) {
        STATE.with(|s| s.borrow_mut().args = args.to_vec());
        let status = run(function, what);
        let record = STATE.with(|s| {
            let e = &s.borrow().error;
            RmBeamsError {
                expected: e.expected,
                found: e.found,
                status: e.status,
                name: e.name,
                reason: e.reason,
            }
        });
        (status, rm_beams_wasm_result_len(), record)
    }
    fn name(record: &RmBeamsError) -> Vec<u8> {
        record
            .name
            .iter()
            .map(|c| c.to_ne_bytes()[0])
            .take_while(|c| *c != 0)
            .collect()
    }
    // Compare a direct call and the export with the core values.
    fn check_bits<T: Float>(
        run: extern "C" fn(u32, u32) -> i32,
        function: u32,
        what: u32,
        args: &[f64],
        want: &[T],
    ) {
        let mut out = vec![99.0];
        call::<T>(function, what, args, &mut out).unwrap();
        let want: Vec<f64> = want.iter().copied().map(T::to_f64).collect();
        same(&bits(&out), &bits(&want));
        let (status, len, _) = exported(run, function, what, args);
        same(&status, &0);
        same(&usize::try_from(len).unwrap(), &want.len());
    }
    #[rustfmt::skip]
    macro_rules! part2 {
        ($t:ty, $run:ident, $engine:ident, $lines:ident, $continuous:ident, $errors:ident) => {
            // Given the numbers 17 and 18, when called, then the bits are those of the core.
            #[test]
            fn $engine() {
                let loads: [Load<$t>; 3] = [Load::Point { a: 2.0, p: 10.0 }, Load::Couple { a: 3.0, m: 4.0 },
                    Load::Distributed { a1: 1.0, a2: 5.0, w1: 2.0, w2: 3.0 }];
                let engine = |function: u32, head: &[f64], b: LoadedBeam<'_, $t>| {
                    let check = |what: u32, extra: &[f64], want: &[$t]| {
                        check_bits($run, function, what, &[head, &LOADS, extra].concat(), want);
                    };
                    check(WHAT_NEW, &[], &[]);
                    let r = b.reactions().unwrap();
                    check(WHAT_REACTIONS, &[], &[r.force_a, r.force_b, r.moment_a, r.moment_b]);
                    let a = b.at(2.5, 2.0, 3.0).unwrap();
                    check(WHAT_AT, &[2.5, 2.0, 3.0], &[a.shear, a.moment, a.slope, a.deflection]);
                    let e = search_extremes(&b, 2.0, 3.0, &[3.0]).unwrap();
                    check(WHAT_EXTREMES, &[2.0, 3.0], &[e.moment.value, e.moment.x, e.deflection.value, e.deflection.x]);
                };
                engine(17, &[], LoadedBeam::simple(6.0, &loads).unwrap());
                engine(18, &[2.0], LoadedBeam::new(6.0, Supports::FixedFixed, &loads).unwrap());
            }
            // Given the numbers 19 to 24, when called, then the bits are those of the core.
            #[test]
            fn $lines() {
                let check = |function: u32, args: &[f64], want: &[$t]| check_bits($run, function, WHAT_VALUE, args, want);
                check(19, &[10.0, 2.5], &[influence_reaction_a(10.0, 2.5).unwrap()]);
                check(20, &[10.0, 2.5], &[influence_reaction_b(10.0, 2.5).unwrap()]);
                check(21, &[10.0, 2.5, 4.0], &[influence_shear(10.0, 2.5, 4.0).unwrap()]);
                check(22, &[10.0, 2.5, 4.0], &[influence_moment(10.0, 2.5, 4.0).unwrap()]);
                let (axles, spacings): ([$t; 3], [$t; 2]) = ([8.0, 32.0, 32.0], [14.0, 14.0]);
                let m = moving_max_moment_at(10.0, 2.5, &axles, &spacings).unwrap();
                check(23, &[10.0, 2.5, 3.0, 2.0, 8.0, 32.0, 32.0, 14.0, 14.0], &[m.value, m.section, m.front]);
                let m = moving_max_moment(10.0, &axles, &spacings).unwrap();
                check(24, &[10.0, 3.0, 2.0, 8.0, 32.0, 32.0, 14.0, 14.0], &[m.value, m.section, m.front]);
            }
            // Given the numbers 25 and 26, when called, then the bits are those of the core.
            #[test]
            fn $continuous() {
                let spans: [SpanLoad<$t>; 2] = [SpanLoad { length: 4.0, w: 3.0, p: 0.0, a: 0.0 },
                    SpanLoad { length: 4.0, w: 3.0, p: 2.0, a: 1.0 }];
                let ends: Vec<$t> = continuous_span_ends(&spans).unwrap().iter()
                    .flat_map(|v| [v.moment_left, v.moment_right, v.shear_left, v.shear_right]).collect();
                same(&ends.len(), &8);
                check_bits($run, 25, WHAT_VALUE, &SPANS, &ends);
                let r = continuous_at(&spans, 1, 1.5, 2.0, 3.0).unwrap();
                let args = [&SPANS[..], &[1.0, 1.5, 2.0, 3.0]].concat();
                check_bits($run, 26, WHAT_VALUE, &args, &[r.shear, r.moment, r.slope, r.deflection]);
            }
            // Given a bad input, when called, then the status and the record say why.
            #[test]
            fn $errors() {
                let (status, len, record) = exported($run, 24, WHAT_VALUE, &[10.0, 3.0, 1.0, 8.0, 32.0, 32.0, 14.0]);
                same(&(status, len, record.expected, record.found), &(2, 0, 2, 1));
                same(name(&record).as_slice(), b"spacings".as_slice());
                let mut code = [&[4.0][..], &LOADS].concat();
                let mut kind = LOADS.to_vec();
                kind[2] = 3.0;
                let mut many = vec![17.0];
                many.resize(69, 1.0);
                let at = [&many[..], &[0.0, 0.5, 2.0, 3.0]].concat();
                for (function, what, args, want) in [
                    (18, WHAT_NEW, &code, "supports"),
                    (17, WHAT_NEW, &kind, "loads"),
                    (25, WHAT_VALUE, &many, "spans"),
                    (26, WHAT_VALUE, &at, "spans"),
                ] {
                    let (status, len, record) = exported($run, function, what, args);
                    same(&(status, len), &(1, 0));
                    same(name(&record).as_slice(), want.as_bytes());
                }
                code[0] = 1.5;
                let short = [6.0, 2.0, 0.0, 2.0, 10.0, 0.0, 0.0];
                let long = [&LOADS[..], &[1.0]].concat();
                let huge = [4_294_967_295.0, 1.0, 1.0, 1.0, 1.0];
                for (function, what, args) in [
                    (17, WHAT_NEW, &short[..]),
                    (17, WHAT_NEW, &long),
                    (17, WHAT_VALUE, &LOADS),
                    (18, WHAT_NEW, &code),
                    (19, WHAT_NEW, &[10.0, 2.5]),
                    (19, WHAT_VALUE, &[10.0, 2.5, 4.0]),
                    (23, WHAT_VALUE, &[10.0, 2.5, 1.5, 0.0, 8.0]),
                    (24, WHAT_VALUE, &[10.0, -1.0, 0.0]),
                    (25, WHAT_VALUE, &[2.0, 4.0, 3.0]),
                    (25, WHAT_VALUE, &huge),
                    (25, WHAT_VALUE, &[4_294_967_296.0]),
                    (26, WHAT_VALUE, &SPANS),
                ] {
                    let mut out = vec![99.0];
                    assert!(matches!(
                        call::<$t>(function, what, args, &mut out),
                        Err(Fault::BadCall(_))
                    ));
                    let (status, len, _) = exported($run, function, what, args);
                    same(&(status, len, out.len()), &(100, 0, 0));
                }
            }
        };
    }
    part2!(
        f64,
        rm_beams_wasm_call,
        engine_bits_f64,
        line_bits_f64,
        continuous_bits_f64,
        engine_errors_f64
    );
    part2!(
        f32,
        rm_beams_wasm_call_f32,
        engine_bits_f32,
        line_bits_f32,
        continuous_bits_f32,
        engine_errors_f32
    );
    macro_rules! scenarios { ($($name:ident $body:block)*) => {$(#[test] fn $name() $body)*}; }
    scenarios! {
        // Given every supported beam, when dispatched in both precisions, then direct core bits match.
        core_bits_f64 { precision!(f64); }
        core_bits_f32 { precision!(f32); }
        // Given a core error or bad call after success, when run, then results clear and the record updates.
        errors_and_recovery {
            let core = SimplePoint::new(0.0, 1.0, 3.0).unwrap_err();
            for (function, what, args, status) in [
                (0, WHAT_NEW, vec![0.0, 1.0, 3.0], 1), (27, 0, vec![], 100), (17, 0, vec![], 100),
                (0, WHAT_AT, vec![4.0; 5], 100), (0, WHAT_VALUE, vec![4.0, 1.0, 3.0], 100),
                (0, 5, vec![4.0, 1.0, 3.0], 100), (0, WHAT_NEW, vec![4.0; 4], 100),
            ] {
                STATE.with(|s| s.borrow_mut().args = vec![4.0, 1.0, 3.0]); same(&rm_beams_wasm_call(0, WHAT_REACTIONS), &0);
                STATE.with(|s| s.borrow_mut().args = args); same(&rm_beams_wasm_call(function, what), &status);
                STATE.with(|s| { let s = s.borrow(); same(&s.out.len(), &0); same(&s.error.status, &status);
                    if status == 1 { same(&s.error, &error_record(&core)); } else { assert_ne!(s.error.reason.first(), Some(&0)); }
                });
            }
            STATE.with(|s| s.borrow_mut().args = vec![4.0, 1.0, 3.0]); same(&rm_beams_wasm_call_f32(0, WHAT_NEW), &0);
            STATE.with(|s| same(&s.borrow().error, &blank_error(0)));
        }
        // Given metadata, when inspected natively, then fixture order and ABI addresses agree.
        metadata_and_buffers {
            let source = include_str!("../../tests/fixtures.rs");
            let names: Vec<_> = source.split("const FUNCTIONS").nth(1).unwrap().split('"').skip(1).step_by(2).take(27).collect();
            same(&FUNCTION_NAMES.map(|s| s.to_str().unwrap())[..27], names.as_slice());
            same(&rm_beams_wasm_function_count(), &34); same(&rm_beams_wasm_function_name(34), &0);
            for (k, name) in (0..34).zip(FUNCTION_NAMES) { same(&rm_beams_wasm_function_name(k), &address(name.as_ptr())); }
            same(&rm_beams_wasm_status_name(100), &address(c"bad_call".as_ptr()));
            same(&rm_beams_wasm_status_name(0), &address(rm_beams_status_name(0)));
            same(&rm_beams_wasm_version(), &address(rm_beams_version())); same(VERSION, env!("CARGO_PKG_VERSION"));
            let p = args_ptr(6); assert!(!p.is_null());
            STATE.with(|s| { same(&s.borrow().args, &vec![0.0; 6]); same(&s.borrow().args.as_ptr(), &p.cast_const()); });
            assert!(args_ptr(16_777_217).is_null()); same(&size_of::<RmBeamsError>(), &128);
        }
    }

    // Given the worked cases and bad inputs, when the module calls function 33, then the numbers
    // have the bits of the Rust function and the errors name the argument.
    macro_rules! whole_beam_bits {
        ($name:ident, $t:ty) => {
            #[test]
            fn $name() {
                let cases = [
                    (0.0, BeamCase::SimplePoint { a: 1.5, p: 7.0 }),
                    (1.0, BeamCase::SimpleUniform { w: 7.0 }),
                    (2.0, BeamCase::CantileverPoint { a: 1.5, p: 7.0 }),
                    (3.0, BeamCase::CantileverUniform { w: 7.0 }),
                    (4.0, BeamCase::FixedPoint { a: 1.5, p: 7.0 }),
                    (5.0, BeamCase::FixedUniform { w: 7.0 }),
                    (6.0, BeamCase::ProppedPoint { a: 1.5, p: 7.0 }),
                    (7.0, BeamCase::ProppedUniform { w: 7.0 }),
                ];
                for (code, case) in cases {
                    let want = beam_check::<$t>(4.0, case, 2.0, 3.0, 0.5).unwrap();
                    let mut out = Vec::new();
                    call::<$t>(
                        33,
                        WHAT_VALUE,
                        &[4.0, code, 1.5, 7.0, 2.0, 3.0, 0.5],
                        &mut out,
                    )
                    .unwrap();
                    let (r, x) = (want.reactions, want.extremes);
                    let expect = [
                        r.force_a,
                        r.force_b,
                        r.moment_a,
                        r.moment_b,
                        want.largest_shear,
                        x.moment.value,
                        x.moment.x,
                        x.deflection.value,
                        x.deflection.x,
                        want.stress,
                        want.span_ratio.unwrap(),
                    ];
                    assert_eq!(out.len(), 11);
                    for (g, w) in out.iter().zip(expect) {
                        assert_eq!(g.to_bits(), w.to_f64().to_bits());
                    }
                }
                let mut out = Vec::new();
                let bad = call::<$t>(
                    33,
                    WHAT_VALUE,
                    &[4.0, 99.0, 1.5, 7.0, 2.0, 3.0, 0.5],
                    &mut out,
                );
                assert!(matches!(
                    bad,
                    Err(Fault::Core(Error::InvalidInput { name: "case", .. }))
                ));
                let bad = call::<$t>(
                    33,
                    WHAT_VALUE,
                    &[f64::NAN, 1.0, 0.0, 7.0, 2.0, 3.0, 0.5],
                    &mut out,
                );
                assert!(matches!(
                    bad,
                    Err(Fault::Core(Error::InvalidInput { name: "length", .. }))
                ));
                assert!(call::<$t>(33, WHAT_VALUE, &[4.0, 1.0], &mut out).is_err());
            }
        };
    }
    whole_beam_bits!(whole_beam_bits_f64, f64);
    whole_beam_bits!(whole_beam_bits_f32, f32);
}
