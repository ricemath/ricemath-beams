//! C ABI for checked beam types; results use the core crate's sign and unit conventions.
use ricemath_beams::*;
use std::{
    cell::Cell,
    ffi::c_char,
    panic::{AssertUnwindSafe, catch_unwind},
};
macro_rules! constants {
    ($t:ty; $($name:ident = $value:expr;)*) => {$(
        #[doc = stringify!($name)]
        pub const $name: $t = $value;
    )*};
}
constants!(i32;
    RM_BEAMS_OK = 0; RM_BEAMS_INVALID_INPUT = 1; RM_BEAMS_LENGTH_MISMATCH = 2;
    RM_BEAMS_NO_VALUE = 3; RM_BEAMS_NULL_POINTER = 4; RM_BEAMS_PANIC = 5; RM_BEAMS_UNKNOWN_ERROR = 6;
);
constants!(u32;
    RM_BEAMS_SIMPLE_POINT = 0;
    RM_BEAMS_SIMPLE_UNIFORM = 1;
    RM_BEAMS_SIMPLE_PARTIAL_UNIFORM = 2;
    RM_BEAMS_SIMPLE_TRIANGULAR = 3;
    RM_BEAMS_SIMPLE_COUPLE = 4;
    RM_BEAMS_SIMPLE_END_MOMENTS = 5;
    RM_BEAMS_CANTILEVER_POINT = 6;
    RM_BEAMS_CANTILEVER_UNIFORM = 7;
    RM_BEAMS_CANTILEVER_END_COUPLE = 8;
    RM_BEAMS_CANTILEVER_PARTIAL_UNIFORM = 9;
    RM_BEAMS_CANTILEVER_TRIANGULAR = 10;
    RM_BEAMS_FIXED_POINT = 11;
    RM_BEAMS_FIXED_UNIFORM = 12;
    RM_BEAMS_PROPPED_POINT = 13;
    RM_BEAMS_PROPPED_UNIFORM = 14;
    RM_BEAMS_OVERHANG_POINT = 15;
    RM_BEAMS_OVERHANG_UNIFORM = 16;
);
/// Required constructor argument counts, indexed by beam kind.
pub const KIND_ARGS: [usize; 17] = [3, 2, 4, 2, 3, 3, 3, 2, 2, 4, 2, 3, 2, 3, 2, 3, 3];
macro_rules! record {
    ($name:ident $(<$t:ident>)? { $($field:ident: $ty:ty),* }) => {
        #[doc = stringify!($name)]
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Default, PartialEq)]
        pub struct $name $(<$t>)? { $(#[doc = stringify!($field)] pub $field: $ty),* }
    };
}
record!(RmBeamsBeam<T> { kind: u32, args: [T; 4] });
record!(RmBeamsReactions<T> { force_a: T, force_b: T, moment_a: T, moment_b: T });
record!(RmBeamsResponse<T> { shear: T, moment: T, slope: T, deflection: T });
record!(RmBeamsExtremes<T> { moment_value: T, moment_x: T, deflection_value: T, deflection_x: T });
/// Error record for the calling thread, with zero-terminated byte strings.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmBeamsError {
    /// Required slice length.
    pub expected: u64,
    /// Supplied slice length.
    pub found: u64,
    /// Status code.
    pub status: i32,
    /// Argument name.
    pub name: [c_char; 28],
    /// Failure reason.
    pub reason: [c_char; 80],
}
const fn blank(status: i32) -> RmBeamsError {
    RmBeamsError {
        expected: 0,
        found: 0,
        status,
        name: [0; 28],
        reason: [0; 80],
    }
}
fn copy_text<const N: usize>(out: &mut [c_char; N], s: &str) {
    for (dst, src) in out[..N - 1].iter_mut().zip(s.bytes()) {
        *dst = src as c_char;
    }
}
fn named(status: i32, name: &str) -> RmBeamsError {
    let mut r = blank(status);
    copy_text(&mut r.name, name);
    r
}
/// Convert a core error into a stable C status.
pub fn error_status(e: &Error) -> i32 {
    match e {
        Error::InvalidInput { .. } => 1,
        Error::LengthMismatch { .. } => 2,
        Error::NoValue { .. } => 3,
        _ => 6,
    }
}
/// Convert a core error into the C error record.
pub fn error_record(e: &Error) -> RmBeamsError {
    let mut r = blank(error_status(e));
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
std::thread_local! { static LAST: Cell<RmBeamsError> = const { Cell::new(blank(0)) }; }
macro_rules! dispatch {
    ($s:expr, $b:ident, $call:expr; $($v:ident),*) => {
        match $s { AnyBeam::SimpleCouple($b, _) => $call, $(AnyBeam::$v($b) => $call),* }
    };
}
macro_rules! peak {
    ($b:expr, $e:expr, $i:expr, closed) => {
        $b.extremes($e, $i)
    };
    ($b:expr, $e:expr, $i:expr, search) => {
        search_extremes($b, $e, $i, &[])
    };
}
macro_rules! beams {
    ($($k:literal: $v:ident [$($a:literal),*] $mode:ident, $name:literal;)*) => {
        /// A checked beam of one of the supported C kinds.
        pub enum AnyBeam<T> {
            /// Simple span with an applied couple and its position.
            SimpleCouple(SimpleCouple<T>, T),
            $(#[doc = stringify!($v)] $v($v<T>)),*
        }
        impl<T: Float> AnyBeam<T> {
            /// Check the kind and arguments, then call the core constructor.
            pub fn new(kind: u32, args: &[T]) -> Result<Self, Error> {
                let count = *KIND_ARGS.get(kind as usize).ok_or(Error::InvalidInput { name: "kind", reason: "is not a beam kind (0 to 16)" })?;
                if args.len() < count { return Err(Error::LengthMismatch { name: "args", expected: count, found: args.len() }); }
                match kind { 4 => Ok(Self::SimpleCouple(SimpleCouple::new(args[0], args[1], args[2])?, args[1])),
                    $($k => Ok(Self::$v($v::new($(args[$a]),*)?)),)* _ => unreachable!() }
            }
            /// Use the core closed form or the specified bounded search.
            pub fn extremes(&self, e: T, i: T) -> Result<Extremes<T>, Error> {
                match self { Self::SimpleCouple(b, a) => search_extremes(b, e, i, &[*a]),
                    $(Self::$v(b) => peak!(b, e, i, $mode)),* }
            }
        }
        impl<T: Float> Beam<T> for AnyBeam<T> {
            fn length(&self) -> T { dispatch!(self, b, b.length(); $($v),*) }
            fn reactions(&self) -> Result<Reactions<T>, Error> { dispatch!(self, b, b.reactions(); $($v),*) }
            fn at(&self, x: T, e: T, i: T) -> Result<Response<T>, Error> { dispatch!(self, b, b.at(x, e, i); $($v),*) }
        }
        /// Return the static kind name, or null for an unknown kind.
        #[unsafe(no_mangle)]
        pub extern "C" fn rm_beams_kind_name(kind: u32) -> *const c_char {
            match kind { 4 => c"simple_couple".as_ptr(), $($k => $name.as_ptr(),)* _ => std::ptr::null() }
        }
    };
}
beams! {
    0: SimplePoint [0, 1, 2] closed, c"simple_point";
    1: SimpleUniform [0, 1] closed, c"simple_uniform";
    2: SimplePartialUniform [0, 1, 2, 3] search, c"simple_partial_uniform";
    3: SimpleTriangular [0, 1] closed, c"simple_triangular";
    5: SimpleEndMoments [0, 1, 2] search, c"simple_end_moments";
    6: CantileverPoint [0, 1, 2] closed, c"cantilever_point";
    7: CantileverUniform [0, 1] closed, c"cantilever_uniform";
    8: CantileverEndCouple [0, 1] closed, c"cantilever_end_couple";
    9: CantileverPartialUniform [0, 1, 2, 3] closed, c"cantilever_partial_uniform";
    10: CantileverTriangular [0, 1] closed, c"cantilever_triangular";
    11: FixedPoint [0, 1, 2] closed, c"fixed_point";
    12: FixedUniform [0, 1] closed, c"fixed_uniform";
    13: ProppedPoint [0, 1, 2] search, c"propped_point";
    14: ProppedUniform [0, 1] closed, c"propped_uniform";
    15: OverhangPoint [0, 1, 2] closed, c"overhang_point";
    16: OverhangUniform [0, 1, 2] search, c"overhang_uniform";
}
// All pointer access stays inside these C boundary helpers.
unsafe fn invoke<T: Float, R>(
    beam: *const RmBeamsBeam<T>,
    out: *mut R,
    f: impl FnOnce(&RmBeamsBeam<T>) -> Result<R, RmBeamsError>,
) -> i32 {
    let result = if beam.is_null() {
        Err(named(4, "beam"))
    } else if out.is_null() {
        Err(named(4, "out"))
    } else {
        // SAFETY: the export contract requires a readable beam; null was checked above.
        catch_unwind(AssertUnwindSafe(|| f(unsafe { &*beam }))).unwrap_or_else(|_| Err(blank(5)))
    };
    let record = match result {
        Ok(value) => {
            // SAFETY: the export contract requires writable out; it is nonnull here.
            unsafe {
                out.write(value);
            }
            blank(0)
        }
        Err(r) => r,
    };
    LAST.set(record);
    record.status
}
unsafe fn couple_slice<'a, T>(p: *const T, n: usize) -> Result<&'a [T], RmBeamsError> {
    if p.is_null() && n > 0 {
        return Err(named(4, "couples"));
    }
    if n > isize::MAX as usize / size_of::<T>() {
        return Err(error_record(&Error::InvalidInput {
            name: "couples",
            reason: "is too long",
        }));
    }
    if n == 0 {
        return Ok(&[]);
    }
    // SAFETY: the export contract requires n readable elements in one allocation.
    Ok(unsafe { std::slice::from_raw_parts(p, n) })
}
macro_rules! exports {
    ($($name:ident, $t:ty, $out:ident, ($($arg:ident: $ty:ty),*), $input:ident, $body:expr);* $(;)?) => {$(
        /// Evaluate a checked beam and record the status on the calling thread.
        /// # Safety
        /// Nonnull pointers must be aligned and valid for their indicated type and count.
        /// Output must be writable and must not overlap any input; inputs must not be mutated during the call.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(beam: *const RmBeamsBeam<$t>, $($arg: $ty,)* out: *mut $out<$t>) -> i32 {
            // SAFETY: caller guarantees validity and separation of nonnull pointers.
            unsafe { invoke(beam, out, |$input| $body) }
        }
    )*};
}
macro_rules! pairs {
    ($t:ty, $r:ident, $at:ident, $ex:ident, $search:ident) => {
        exports! {
            $r, $t, RmBeamsReactions, (), input, {
                let r = AnyBeam::new(input.kind, &input.args).and_then(|b| b.reactions()).map_err(|e| error_record(&e))?;
                Ok(RmBeamsReactions { force_a: r.force_a, force_b: r.force_b, moment_a: r.moment_a, moment_b: r.moment_b })
            };
            $at, $t, RmBeamsResponse, (x: $t, e: $t, i: $t), input, {
                let r = AnyBeam::new(input.kind, &input.args).and_then(|b| b.at(x, e, i)).map_err(|e| error_record(&e))?;
                Ok(RmBeamsResponse { shear: r.shear, moment: r.moment, slope: r.slope, deflection: r.deflection })
            };
            $ex, $t, RmBeamsExtremes, (e: $t, i: $t), input, {
                AnyBeam::new(input.kind, &input.args).and_then(|b| b.extremes(e, i)).map(convert_extremes).map_err(|e| error_record(&e))
            };
            $search, $t, RmBeamsExtremes, (e: $t, i: $t, couples: *const $t, count: usize), input, {
                // SAFETY: caller guarantees the readable couple array; helper checks null and size first.
                let couples = couple_slice(couples, count)?;
                AnyBeam::new(input.kind, &input.args).and_then(|b| search_extremes(&b, e, i, couples)).map(convert_extremes).map_err(|e| error_record(&e))
            }
        }
    };
}
pairs!(
    f64,
    rm_beams_reactions,
    rm_beams_at,
    rm_beams_extremes,
    rm_beams_search_extremes
);
pairs!(
    f32,
    rm_beams_reactions_f32,
    rm_beams_at_f32,
    rm_beams_extremes_f32,
    rm_beams_search_extremes_f32
);
fn convert_extremes<T>(r: Extremes<T>) -> RmBeamsExtremes<T> {
    RmBeamsExtremes {
        moment_value: r.moment.value,
        moment_x: r.moment.x,
        deflection_value: r.deflection.value,
        deflection_x: r.deflection.x,
    }
}
/// Copy the calling thread's error record without clearing it.
/// # Safety
/// Nonnull out must be aligned and writable for one error record.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rm_beams_last_error(out: *mut RmBeamsError) -> i32 {
    if out.is_null() {
        LAST.set(named(4, "out"));
        return 4;
    }
    // SAFETY: caller guarantees writable out, and null was checked.
    unsafe {
        out.write(LAST.get());
    }
    0
}
/// Return the static status name, including an unknown fallback.
#[unsafe(no_mangle)]
pub extern "C" fn rm_beams_status_name(status: i32) -> *const c_char {
    match status {
        0 => c"ok",
        1 => c"invalid_input",
        2 => c"length_mismatch",
        3 => c"no_value",
        4 => c"null_pointer",
        5 => c"panic",
        6 => c"unknown_error",
        _ => c"unknown",
    }
    .as_ptr()
}
/// Return the core version as a static zero-terminated string.
#[unsafe(no_mangle)]
pub extern "C" fn rm_beams_version() -> *const c_char {
    static VERSION: [u8; ricemath_beams::VERSION.len() + 1] = {
        let source = ricemath_beams::VERSION.as_bytes();
        let mut out = [0; ricemath_beams::VERSION.len() + 1];
        let mut k = 0;
        while k < source.len() {
            out[k] = source[k];
            k += 1;
        }
        out
    };
    VERSION.as_ptr().cast()
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        ffi::CStr,
        mem::{offset_of, size_of},
        ptr,
    };
    fn text(p: *const c_char) -> String {
        // SAFETY: callers supply the static strings exported by this module.
        unsafe { CStr::from_ptr(p).to_str().unwrap().into() }
    }
    fn last() -> RmBeamsError {
        let mut r = blank(0);
        // SAFETY: r is writable for one record.
        assert_eq!(unsafe { rm_beams_last_error(&mut r) }, 0);
        r
    }
    macro_rules! check {
        ($t:ty, $r:ident, $at:ident, $ext:ident; $($kind:literal => $b:expr, $ex:expr);* $(;)?) => {{
            $(let b = $b.unwrap();
            let input = RmBeamsBeam::<$t> { kind: $kind, args: [4.0, 1.0, 3.0, 2.0] };
            let mut r = RmBeamsReactions::default(); let mut a = RmBeamsResponse::default();
            let mut ex = RmBeamsExtremes::default();
            // SAFETY: inputs and outputs are live, aligned, separate objects.
            unsafe { assert_eq!($r(&input, &mut r), 0); assert_eq!($at(&input, 1.5, 2.0, 3.0, &mut a), 0);
                assert_eq!($ext(&input, 2.0, 3.0, &mut ex), 0); }
            let want = b.reactions().unwrap(); let at = b.at(1.5, 2.0, 3.0).unwrap(); let ext = ($ex)(&b).unwrap();
            assert_eq!([r.force_a, r.force_b, r.moment_a, r.moment_b].map(<$t>::to_bits),
                [want.force_a, want.force_b, want.moment_a, want.moment_b].map(<$t>::to_bits));
            assert_eq!([a.shear, a.moment, a.slope, a.deflection].map(<$t>::to_bits),
                [at.shear, at.moment, at.slope, at.deflection].map(<$t>::to_bits));
            assert_eq!([ex.moment_value, ex.moment_x, ex.deflection_value, ex.deflection_x].map(<$t>::to_bits),
                [ext.moment.value, ext.moment.x, ext.deflection.value, ext.deflection.x].map(<$t>::to_bits));
            assert_eq!(last(), blank(0));)*
        }};
    }
    // Given every beam kind, when called in both precisions, then the core bits are preserved.
    #[test]
    fn all_core_bits() {
        macro_rules! precision {
            ($t:ty, $r:ident, $a:ident, $e:ident) => {
                check!($t, $r, $a, $e;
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
                );
            };
        }
        precision!(f64, rm_beams_reactions, rm_beams_at, rm_beams_extremes);
        precision!(
            f32,
            rm_beams_reactions_f32,
            rm_beams_at_f32,
            rm_beams_extremes_f32
        );
    }
    // Given invalid inputs, when called, then errors are recorded and outputs are untouched.
    #[test]
    fn errors_and_search() {
        let mut b = RmBeamsBeam {
            kind: 17,
            args: [4.0, 1.0, 3.0, 2.0],
        };
        let marker = RmBeamsReactions {
            force_a: 9.0,
            force_b: 8.0,
            moment_a: 7.0,
            moment_b: 6.0,
        };
        let mut out = marker;
        // SAFETY: objects are live; null pointers deliberately exercise rejection paths.
        unsafe {
            assert_eq!(rm_beams_reactions(&b, &mut out), 1);
            assert_eq!(
                last().name,
                error_record(&Error::InvalidInput {
                    name: "kind",
                    reason: ""
                })
                .name
            );
            b.kind = 0;
            b.args[0] = 0.0;
            assert_eq!(rm_beams_reactions(&b, &mut out), 1);
            assert_eq!(
                last(),
                error_record(&SimplePoint::new(0.0, 1.0, 3.0).unwrap_err())
            );
            assert_eq!(rm_beams_reactions(ptr::null(), &mut out), 4);
            assert_eq!(last().name, named(4, "beam").name);
            assert_eq!(rm_beams_reactions(&b, ptr::null_mut()), 4);
            assert_eq!(last().name, named(4, "out").name);
            assert_eq!(out, marker);
            let huge = RmBeamsBeam {
                kind: 1,
                args: [1e30_f32, 1e30, 0.0, 0.0],
            };
            let mut r = RmBeamsReactions::default();
            assert_eq!(rm_beams_reactions_f32(&huge, &mut r), 3);
            assert_eq!(last().status, 3);
            let uniform = RmBeamsBeam {
                kind: 1,
                args: [6.0, 10.0, 0.0, 0.0],
            };
            let mut ex = RmBeamsExtremes::default();
            assert_eq!(
                rm_beams_search_extremes(&uniform, 2.0, 3.0, ptr::null(), 0, &mut ex),
                0
            );
            let want =
                search_extremes(&SimpleUniform::new(6.0, 10.0).unwrap(), 2.0, 3.0, &[]).unwrap();
            assert_eq!(
                [
                    ex.moment_value,
                    ex.moment_x,
                    ex.deflection_value,
                    ex.deflection_x
                ]
                .map(f64::to_bits),
                [
                    want.moment.value,
                    want.moment.x,
                    want.deflection.value,
                    want.deflection.x
                ]
                .map(f64::to_bits)
            );
            let saved = ex;
            assert_eq!(
                rm_beams_search_extremes(&uniform, 2.0, 3.0, ptr::null(), 1, &mut ex),
                4
            );
            assert_eq!(last().name, named(4, "couples").name);
            assert_eq!(
                rm_beams_search_extremes(&uniform, 2.0, 3.0, &1.0, usize::MAX, &mut ex),
                1
            );
            assert_eq!(ex, saved);
        }
    }
    // Given metadata and ABI records, when inspected, then names, sizes and offsets match.
    #[test]
    fn metadata_and_layout() {
        for (k, name) in [
            "ok",
            "invalid_input",
            "length_mismatch",
            "no_value",
            "null_pointer",
            "panic",
            "unknown_error",
        ]
        .iter()
        .enumerate()
        {
            assert_eq!(text(rm_beams_status_name(k as i32)), *name);
        }
        assert_eq!(text(rm_beams_status_name(99)), "unknown");
        let source = include_str!("../../tests/fixtures.rs");
        for (k, name) in source
            .split("const FUNCTIONS")
            .nth(1)
            .unwrap()
            .split('"')
            .skip(1)
            .step_by(2)
            .take(17)
            .enumerate()
        {
            assert_eq!(text(rm_beams_kind_name(k as u32)), name);
        }
        assert!(rm_beams_kind_name(17).is_null());
        assert_eq!(text(rm_beams_version()), ricemath_beams::VERSION);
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
        assert_eq!(
            (
                size_of::<RmBeamsBeam<f64>>(),
                offset_of!(RmBeamsBeam<f64>, args)
            ),
            (40, 8)
        );
        assert_eq!(
            (
                size_of::<RmBeamsBeam<f32>>(),
                offset_of!(RmBeamsBeam<f32>, args)
            ),
            (20, 4)
        );
    }
}
