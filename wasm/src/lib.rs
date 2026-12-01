//! Plain C ABI WebAssembly module: one instance is for one thread.
//! A Rust panic is a trap (`WebAssembly.RuntimeError`); the module allocates its lists.
use core::{cell::RefCell, ffi::CStr};
use ricemath_beams::{Beam, Error, Float};
use ricemath_beams_capi::{
    AnyBeam, KIND_ARGS, RmBeamsError, error_record, error_status, rm_beams_status_name,
    rm_beams_version,
};

/// Fixture function names, indexed by their stable function number.
pub const FUNCTION_NAMES: [&CStr; 27] = [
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
    /// Checked core error.
    Core(Error),
}
impl From<Error> for Fault {
    fn from(e: Error) -> Self {
        Self::Core(e)
    }
}
/// Dispatch fixture arguments through the existing checked beam types.
/// # Errors
/// Returns a protocol fault or the error reported by the core calculation.
pub fn call<T: Float>(
    function: u32,
    what: u32,
    args: &[f64],
    out: &mut Vec<f64>,
) -> Result<(), Fault> {
    out.clear();
    let count = *KIND_ARGS
        .get(function as usize)
        .ok_or(Fault::BadCall("unsupported function"))?;
    let extra = match what {
        WHAT_NEW | WHAT_REACTIONS => 0,
        WHAT_AT => 3,
        WHAT_EXTREMES => 2,
        _ => return Err(Fault::BadCall("unsupported operation")),
    };
    if args.len() != count + extra {
        return Err(Fault::BadCall("wrong argument count"));
    }
    let values: Vec<T> = args.iter().copied().map(T::from_f64).collect();
    let (ctor, rest) = values.split_at(count);
    let beam = AnyBeam::new(function, ctor)?;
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
            let r = beam.extremes(e, i)?;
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
                    *dst = core::ffi::c_char::from_ne_bytes([src]);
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
    fn rm_beams_wasm_result_len() -> u32 { STATE.with(|s| if s.borrow().out.is_empty() { 0 } else { 4 }) }
    /// Address of the calling thread's last error record.
    fn rm_beams_wasm_error_ptr() -> u32 { STATE.with(|s| address(&raw const s.borrow().error)) }
    /// Number of named functions, including reserved functions.
    fn rm_beams_wasm_function_count() -> u32 { 27 }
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
            RmBeamsError { expected: e.expected, found: e.found, status: e.status, name: e.name, reason: e.reason }
        });
        (status, rm_beams_wasm_result_len(), record)
    }
    fn name(record: &RmBeamsError) -> Vec<u8> {
        record.name.iter().map(|c| c.to_ne_bytes()[0]).take_while(|c| *c != 0).collect()
    }
    macro_rules! part2 {
        ($t:ty, $run:ident, $bits:ident, $errors:ident) => {
            // Given the numbers 17 to 26, when called, then the bits are those of the core.
            #[test]
            fn $bits() {
                let check = |function: u32, what: u32, args: &[f64], want: &[$t]| {
                    let mut out = vec![99.0];
                    call::<$t>(function, what, args, &mut out).unwrap();
                    let want: Vec<f64> = want.iter().copied().map(f64::from).collect();
                    same(&bits(&out), &bits(&want));
                    let (status, len, _) = exported($run, function, what, args);
                    same(&status, &0);
                    same(&usize::try_from(len).unwrap(), &want.len());
                };
                let loads: [Load<$t>; 3] = [
                    Load::Point { a: 2.0, p: 10.0 },
                    Load::Couple { a: 3.0, m: 4.0 },
                    Load::Distributed { a1: 1.0, a2: 5.0, w1: 2.0, w2: 3.0 },
                ];
                let engine = |function: u32, head: &[f64], b: LoadedBeam<'_, $t>| {
                    let args = |extra: &[f64]| [head, &LOADS, extra].concat();
                    check(function, WHAT_NEW, &args(&[]), &[]);
                    let r = b.reactions().unwrap();
                    check(function, WHAT_REACTIONS, &args(&[]), &[r.force_a, r.force_b, r.moment_a, r.moment_b]);
                    let a = b.at(2.5, 2.0, 3.0).unwrap();
                    check(function, WHAT_AT, &args(&[2.5, 2.0, 3.0]), &[a.shear, a.moment, a.slope, a.deflection]);
                    let e = search_extremes(&b, 2.0, 3.0, &[3.0]).unwrap();
                    check(function, WHAT_EXTREMES, &args(&[2.0, 3.0]), &[e.moment.value, e.moment.x, e.deflection.value, e.deflection.x]);
                };
                engine(17, &[], LoadedBeam::simple(6.0, &loads).unwrap());
                engine(18, &[2.0], LoadedBeam::new(6.0, Supports::FixedFixed, &loads).unwrap());
                check(19, WHAT_VALUE, &[10.0, 2.5], &[influence_reaction_a(10.0, 2.5).unwrap()]);
                check(20, WHAT_VALUE, &[10.0, 2.5], &[influence_reaction_b(10.0, 2.5).unwrap()]);
                check(21, WHAT_VALUE, &[10.0, 2.5, 4.0], &[influence_shear(10.0, 2.5, 4.0).unwrap()]);
                check(22, WHAT_VALUE, &[10.0, 2.5, 4.0], &[influence_moment(10.0, 2.5, 4.0).unwrap()]);
                let (axles, spacings): ([$t; 3], [$t; 2]) = ([8.0, 32.0, 32.0], [14.0, 14.0]);
                let m = moving_max_moment_at(10.0, 2.5, &axles, &spacings).unwrap();
                check(23, WHAT_VALUE, &[10.0, 2.5, 3.0, 2.0, 8.0, 32.0, 32.0, 14.0, 14.0], &[m.value, m.section, m.front]);
                let m = moving_max_moment(10.0, &axles, &spacings).unwrap();
                check(24, WHAT_VALUE, &[10.0, 3.0, 2.0, 8.0, 32.0, 32.0, 14.0, 14.0], &[m.value, m.section, m.front]);
                let spans: [SpanLoad<$t>; 2] = [
                    SpanLoad { length: 4.0, w: 3.0, p: 0.0, a: 0.0 },
                    SpanLoad { length: 4.0, w: 3.0, p: 2.0, a: 1.0 },
                ];
                let ends: Vec<$t> = continuous_span_ends(&spans)
                    .unwrap()
                    .iter()
                    .flat_map(|v| [v.moment_left, v.moment_right, v.shear_left, v.shear_right])
                    .collect();
                same(&ends.len(), &8);
                check(25, WHAT_VALUE, &SPANS, &ends);
                let r = continuous_at(&spans, 1, 1.5, 2.0, 3.0).unwrap();
                check(26, WHAT_VALUE, &[&SPANS[..], &[1.0, 1.5, 2.0, 3.0]].concat(), &[r.shear, r.moment, r.slope, r.deflection]);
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
                    assert!(matches!(call::<$t>(function, what, args, &mut out), Err(Fault::BadCall(_))));
                    let (status, len, _) = exported($run, function, what, args);
                    same(&(status, len, out.len()), &(100, 0, 0));
                }
            }
        };
    }
    part2!(f64, rm_beams_wasm_call, engine_bits_f64, engine_errors_f64);
    part2!(f32, rm_beams_wasm_call_f32, engine_bits_f32, engine_errors_f32);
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
            same(&FUNCTION_NAMES.map(|s| s.to_str().unwrap()).as_slice(), &names.as_slice());
            same(&rm_beams_wasm_function_count(), &27); same(&rm_beams_wasm_function_name(27), &0);
            for (k, name) in (0..27).zip(FUNCTION_NAMES) { same(&rm_beams_wasm_function_name(k), &address(name.as_ptr())); }
            same(&rm_beams_wasm_status_name(100), &address(c"bad_call".as_ptr()));
            same(&rm_beams_wasm_status_name(0), &address(rm_beams_status_name(0)));
            same(&rm_beams_wasm_version(), &address(rm_beams_version())); same(VERSION, env!("CARGO_PKG_VERSION"));
            let p = args_ptr(6); assert!(!p.is_null());
            STATE.with(|s| { same(&s.borrow().args, &vec![0.0; 6]); same(&s.borrow().args.as_ptr(), &p.cast_const()); });
            assert!(args_ptr(16_777_217).is_null()); same(&size_of::<RmBeamsError>(), &128);
        }
    }
}
