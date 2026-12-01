//! C ABI for checked beam types; results use the core crate's sign and unit conventions.
use core::{cell::Cell, ffi::c_char, panic::AssertUnwindSafe};
use ricemath_beams::{
    Beam, CantileverEndCouple, CantileverPartialUniform, CantileverPoint, CantileverTriangular,
    CantileverUniform, ClosedFormExtremes, Error, Extremes, FixedPoint, FixedUniform, Float,
    OverhangPoint, OverhangUniform, ProppedPoint, ProppedUniform, Reactions, Response,
    SimpleCouple, SimpleEndMoments, SimplePartialUniform, SimplePoint, SimpleTriangular,
    SimpleUniform, search_extremes,
};
use std::panic::catch_unwind;
macro_rules! constants {
    (statuses; $($name:ident = $value:literal, $text:literal;)*) => {
        constants!(i32; $($name = $value;)*);
        /// Return the static status name, including an unknown fallback.
        #[unsafe(no_mangle)]
        pub extern "C" fn rm_beams_status_name(status: i32) -> *const c_char {
            match status { $($value => $text,)* _ => c"unknown" }.as_ptr()
        }
    };
    ($t:ty; $($name:ident = $value:expr;)*) => {$(
        #[doc = stringify!($name)]
        pub const $name: $t = $value;
    )*};
}
constants!(statuses;
    RM_BEAMS_OK = 0, c"ok"; RM_BEAMS_INVALID_INPUT = 1, c"invalid_input";
    RM_BEAMS_LENGTH_MISMATCH = 2, c"length_mismatch"; RM_BEAMS_NO_VALUE = 3, c"no_value";
    RM_BEAMS_NULL_POINTER = 4, c"null_pointer"; RM_BEAMS_PANIC = 5, c"panic"; RM_BEAMS_UNKNOWN_ERROR = 6, c"unknown_error";
);
constants!(u32; RM_BEAMS_SIMPLE_COUPLE = 4;);
/// Required constructor argument counts, indexed by beam kind.
pub const KIND_ARGS: [usize; 17] = [3, 2, 4, 2, 3, 3, 3, 2, 2, 4, 2, 3, 2, 3, 2, 3, 3];
macro_rules! record {
    ([$($derive:ident),*] $name:ident $(<$t:ident>)? { $($field:ident: $ty:ty),* }) => {
        #[doc = stringify!($name)]
        #[repr(C)]
        #[derive(Clone, Copy, Debug, PartialEq, $($derive),*)]
        pub struct $name $(<$t>)? { $(#[doc = stringify!($field)] pub $field: $ty),* }
    };
}
record!([Default] RmBeamsBeam<T> { kind: u32, args: [T; 4] });
record!([Default] RmBeamsReactions<T> { force_a: T, force_b: T, moment_a: T, moment_b: T });
record!([Default] RmBeamsResponse<T> { shear: T, moment: T, slope: T, deflection: T });
record!([Default] RmBeamsExtremes<T> { moment_value: T, moment_x: T, deflection_value: T, deflection_x: T });
record!([] RmBeamsError { expected: u64, found: u64, status: i32, name: [c_char; 28], reason: [c_char; 80] });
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
    for (dst, src) in out.iter_mut().take(N - 1).zip(s.bytes()) {
        *dst = c_char::from_ne_bytes([src]);
    }
}
fn named(status: i32, name: &str) -> RmBeamsError {
    let mut r = blank(status);
    copy_text(&mut r.name, name);
    r
}
/// Convert a core error into a stable C status.
#[must_use]
pub fn error_status(e: &Error) -> i32 {
    match e {
        Error::InvalidInput { .. } => 1,
        Error::LengthMismatch { .. } => 2,
        Error::NoValue { .. } => 3,
        _ => 6,
    }
}
/// Convert a core error into the C error record.
#[must_use]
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
    ($($constant:ident = $k:literal: $v:ident [$($a:literal),*] $mode:ident, $name:literal;)*) => {
        constants!(u32; $($constant = $k;)*);
        /// A checked beam of one of the supported C kinds.
        #[derive(Debug)]
        pub enum AnyBeam<T> {
            /// Simple span with an applied couple and its position.
            SimpleCouple(SimpleCouple<T>, T),
            $(#[doc = stringify!($v)] $v($v<T>)),*
        }
        impl<T: Float> AnyBeam<T> {
            /// Check the kind and arguments, then call the core constructor.
            ///
            /// # Errors
            /// An unknown kind, too few arguments, or an error of the core constructor.
            pub fn new(kind: u32, args: &[T]) -> Result<Self, Error> {
                let unknown = Error::InvalidInput { name: "kind", reason: "is not a beam kind (0 to 16)" };
                let count = *KIND_ARGS.get(kind as usize).ok_or(unknown)?;
                let short = Error::LengthMismatch { name: "args", expected: count, found: args.len() };
                if args.len() < count { return Err(short); }
                let arg = |k: usize| args.get(k).copied().ok_or(short);
                match kind { 4 => Ok(Self::SimpleCouple(SimpleCouple::new(arg(0)?, arg(1)?, arg(2)?)?, arg(1)?)),
                    $($k => Ok(Self::$v($v::new($(arg($a)?),*)?)),)* _ => Err(unknown) }
            }
            /// Use the core closed form or the specified bounded search.
            ///
            /// # Errors
            /// An error of the core closed form or of the search.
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
            match kind { 4 => c"simple_couple".as_ptr(), $($k => $name.as_ptr(),)* _ => core::ptr::null() }
        }
    };
}
beams! {
    RM_BEAMS_SIMPLE_POINT = 0: SimplePoint [0, 1, 2] closed, c"simple_point";
    RM_BEAMS_SIMPLE_UNIFORM = 1: SimpleUniform [0, 1] closed, c"simple_uniform";
    RM_BEAMS_SIMPLE_PARTIAL_UNIFORM = 2: SimplePartialUniform [0, 1, 2, 3] search, c"simple_partial_uniform";
    RM_BEAMS_SIMPLE_TRIANGULAR = 3: SimpleTriangular [0, 1] closed, c"simple_triangular";
    RM_BEAMS_SIMPLE_END_MOMENTS = 5: SimpleEndMoments [0, 1, 2] search, c"simple_end_moments";
    RM_BEAMS_CANTILEVER_POINT = 6: CantileverPoint [0, 1, 2] closed, c"cantilever_point";
    RM_BEAMS_CANTILEVER_UNIFORM = 7: CantileverUniform [0, 1] closed, c"cantilever_uniform";
    RM_BEAMS_CANTILEVER_END_COUPLE = 8: CantileverEndCouple [0, 1] closed, c"cantilever_end_couple";
    RM_BEAMS_CANTILEVER_PARTIAL_UNIFORM = 9: CantileverPartialUniform [0, 1, 2, 3] closed, c"cantilever_partial_uniform";
    RM_BEAMS_CANTILEVER_TRIANGULAR = 10: CantileverTriangular [0, 1] closed, c"cantilever_triangular";
    RM_BEAMS_FIXED_POINT = 11: FixedPoint [0, 1, 2] closed, c"fixed_point";
    RM_BEAMS_FIXED_UNIFORM = 12: FixedUniform [0, 1] closed, c"fixed_uniform";
    RM_BEAMS_PROPPED_POINT = 13: ProppedPoint [0, 1, 2] search, c"propped_point";
    RM_BEAMS_PROPPED_UNIFORM = 14: ProppedUniform [0, 1] closed, c"propped_uniform";
    RM_BEAMS_OVERHANG_POINT = 15: OverhangPoint [0, 1, 2] closed, c"overhang_point";
    RM_BEAMS_OVERHANG_UNIFORM = 16: OverhangUniform [0, 1, 2] search, c"overhang_uniform";
}
enum BoundaryError {
    Core(Error),
    Null(&'static str),
    Panic,
}
macro_rules! exports {
    (@helpers) => {
        // All pointer access stays inside these C boundary helpers.
        unsafe fn invoke<T: Float, R>( beam: *const RmBeamsBeam<T>, out: *mut R, f: impl FnOnce(&RmBeamsBeam<T>) -> Result<R, BoundaryError>,
        ) -> i32 { let result = if beam.is_null() { Err(BoundaryError::Null("beam")) } else if out.is_null() { Err(BoundaryError::Null("out")) } else {
        // SAFETY: the export contract requires a readable beam; null was checked above.
        catch_unwind(AssertUnwindSafe(|| f(unsafe { &*beam }))).unwrap_or(Err(BoundaryError::Panic)) }; let record = match result { Ok(value) => {
        // SAFETY: the export contract requires writable out; it is nonnull here.
        unsafe { out.write(value); } blank(0) } Err(BoundaryError::Core(e)) => error_record(&e), Err(BoundaryError::Null(n)) => named(4, n), Err(BoundaryError::Panic) => blank(5), }; LAST.set(record); record.status }
        unsafe fn couple_slice<'a, T>(p: *const T, n: usize) -> Result<&'a [T], BoundaryError> { if p.is_null() && n > 0 {
        return Err(BoundaryError::Null("couples")); } if n > isize::MAX.unsigned_abs() / size_of::<T>() { return Err(BoundaryError::Core(Error::InvalidInput {
        name: "couples", reason: "is too long", })); } if n == 0 { return Ok(&[]); }
        // SAFETY: the export contract requires n readable elements in one allocation.
        Ok(unsafe { core::slice::from_raw_parts(p, n) }) }
    };
    ($($name:ident, $t:ty, $out:ident, ($($arg:ident: $ty:ty),*), $input:ident, $body:expr);* $(;)?) => {$(
        /// Evaluate a checked beam and record the status on the calling thread.
        /// # Safety
        /// Nonnull pointers must be aligned and valid for their indicated type and count.
        /// Output must be writable and must not overlap any input; inputs must not be mutated during the call.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(beam: *const RmBeamsBeam<$t>, $($arg: $ty,)* out: *mut $out<$t>) -> i32 {
            let call = |$input: &RmBeamsBeam<$t>| -> Result<$out<$t>, BoundaryError> { $body };
            // SAFETY: caller guarantees validity and separation of nonnull pointers.
            unsafe { invoke(beam, out, call) }
        }
    )*};
}
exports!(@helpers);
macro_rules! pairs {
    ($t:ty; $r:ident, $at:ident, $ex:ident, $search:ident) => {
        exports! {
            $r, $t, RmBeamsReactions, (), input, {
                let r = AnyBeam::new(input.kind, &input.args).and_then(|b| b.reactions()).map_err(BoundaryError::Core)?;
                Ok(RmBeamsReactions { force_a: r.force_a, force_b: r.force_b, moment_a: r.moment_a, moment_b: r.moment_b })
            };
            $at, $t, RmBeamsResponse, (x: $t, e: $t, i: $t), input, {
                let r = AnyBeam::new(input.kind, &input.args).and_then(|b| b.at(x, e, i)).map_err(BoundaryError::Core)?;
                Ok(RmBeamsResponse { shear: r.shear, moment: r.moment, slope: r.slope, deflection: r.deflection })
            };
            $ex, $t, RmBeamsExtremes, (e: $t, i: $t), input, {
                AnyBeam::new(input.kind, &input.args).and_then(|b| b.extremes(e, i)).map(convert_extremes).map_err(BoundaryError::Core)
            };
            $search, $t, RmBeamsExtremes, (e: $t, i: $t, couples: *const $t, count: usize), input, {
                // SAFETY: caller guarantees the readable couple array; helper checks null and size first.
                let couples = unsafe { couple_slice(couples, count) }?;
                AnyBeam::new(input.kind, &input.args).and_then(|b| search_extremes(&b, e, i, couples)).map(convert_extremes).map_err(BoundaryError::Core)
            }
        }
    };
}
pairs!(f64; rm_beams_reactions, rm_beams_at, rm_beams_extremes, rm_beams_search_extremes);
pairs!(f32; rm_beams_reactions_f32, rm_beams_at_f32, rm_beams_extremes_f32, rm_beams_search_extremes_f32);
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
/// Return the core version as a static zero-terminated string.
#[unsafe(no_mangle)]
pub extern "C" fn rm_beams_version() -> *const c_char {
    static VERSION: [u8; ricemath_beams::VERSION.len() + 1] = {
        let mut out = [0; ricemath_beams::VERSION.len() + 1];
        let mut source = ricemath_beams::VERSION.as_bytes();
        let mut rest: &mut [u8] = &mut out;
        while let ([from, next @ ..], [to, tail @ ..]) = (source, rest) {
            *to = *from;
            source = next;
            rest = tail;
        }
        out
    };
    VERSION.as_ptr().cast()
}
#[cfg(test)]
mod tests {
    use super::*;
    use core::{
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
            // SAFETY: input and r are live, aligned, separate objects.
            assert_eq!(unsafe { $r(&input, &mut r) }, 0);
            // SAFETY: input and a are live, aligned, separate objects.
            assert_eq!(unsafe { $at(&input, 1.5, 2.0, 3.0, &mut a) }, 0);
            // SAFETY: input and ex are live, aligned, separate objects.
            assert_eq!(unsafe { $ext(&input, 2.0, 3.0, &mut ex) }, 0);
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
    macro_rules! scenarios { ($($name:ident $body:block)*) => {$(#[test] fn $name() $body)*}; }
    scenarios! {
        // Given boundary errors, when recorded, then fields are bounded and outputs survive a panic.
        error_record_edges { let e = Error::LengthMismatch { name: "args", expected: 4, found: 1 };
        let r = error_record(&e); assert_eq!((r.status, r.expected, r.found), (2, 4, 1)); assert_eq!(r.reason, [0; 80]); assert_eq!(AnyBeam::<f64>::new(2, &[4.0]).err(), Some(e));
        let r = error_record(&Error::InvalidInput { name: "abcdefghijklmnopqrstuvwxyz012345", reason: "xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx" });
        assert_eq!(r.name[27], 0); assert_eq!(r.name[..27], b"abcdefghijklmnopqrstuvwxyz0".map(|v| c_char::from_ne_bytes([v])));
        assert_eq!(r.reason[..79], [c_char::from_ne_bytes([b'x']); 79]); assert_eq!(r.reason[79], 0); let beam = RmBeamsBeam { kind: 1, args: [4.0, 1.0, 0.0, 0.0] }; let mut out = 42;
        // SAFETY: beam and out are live, aligned, separate objects.
        unsafe { assert_eq!(invoke(&beam, &mut out, |_| panic!("boundary test")), 5); }
        assert_eq!(out, 42); assert_eq!(last(), blank(5));
        // SAFETY: a null pointer is accepted and rejected without dereferencing it.
        assert_eq!(unsafe { rm_beams_last_error(ptr::null_mut()) }, 4); assert_eq!(last(), named(4, "out")); }
        // Given every beam kind, when called in both precisions, then the core bits are preserved.
        all_core_bits { macro_rules! precision { ($t:ty, $r:ident, $a:ident, $e:ident) => { check!($t, $r, $a, $e;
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
        16 => OverhangUniform::<$t>::new(4.0, 1.0, 3.0), |b: &OverhangUniform<$t>| search_extremes(b, 2.0, 3.0, &[]); ); }; }
        precision!(f64, rm_beams_reactions, rm_beams_at, rm_beams_extremes); precision!( f32, rm_beams_reactions_f32, rm_beams_at_f32, rm_beams_extremes_f32
        ); }
        // Given invalid inputs, when called, then errors are recorded and outputs are untouched.
        errors_and_search { let mut b = RmBeamsBeam { kind: 17, args: [4.0, 1.0, 3.0, 2.0], }; let marker = RmBeamsReactions { force_a: 9.0, force_b: 8.0,
        moment_a: 7.0, moment_b: 6.0, }; let mut out = marker;
        // SAFETY: b and out are live, aligned, separate objects.
        assert_eq!(unsafe { rm_beams_reactions(&b, &mut out) }, 1);
        assert_eq!(last().name, error_record(&Error::InvalidInput { name: "kind", reason: "" }).name);
        b.kind = 0; b.args[0] = 0.0;
        // SAFETY: b and out are live, aligned, separate objects.
        assert_eq!(unsafe { rm_beams_reactions(&b, &mut out) }, 1);
        assert_eq!(last(), error_record(&SimplePoint::new(0.0, 1.0, 3.0).unwrap_err()));
        // SAFETY: a null beam is rejected without dereferencing it; out is live.
        assert_eq!(unsafe { rm_beams_reactions(ptr::null(), &mut out) }, 4);
        assert_eq!(last().name, named(4, "beam").name);
        // SAFETY: b is live; a null out is rejected without dereferencing it.
        assert_eq!(unsafe { rm_beams_reactions(&b, ptr::null_mut()) }, 4);
        assert_eq!(last().name, named(4, "out").name);
        assert_eq!(out, marker); let huge = RmBeamsBeam { kind: 1, args: [1e30_f32, 1e30, 0.0, 0.0], }; let mut r = RmBeamsReactions { force_a: 9.0_f32, force_b: 8.0, moment_a: 7.0, moment_b: 6.0 }; let saved_r = r;
        // SAFETY: huge and r are live, aligned, separate objects.
        assert_eq!(unsafe { rm_beams_reactions_f32(&huge, &mut r) }, 3);
        assert_eq!(last().status, 3); assert_eq!(r, saved_r); let uniform = RmBeamsBeam { kind: 1, args: [6.0, 10.0, 0.0, 0.0],
        }; let mut ex = RmBeamsExtremes::default();
        // SAFETY: uniform and ex are live; a null couple array of count 0 is accepted.
        assert_eq!(unsafe { rm_beams_search_extremes(&uniform, 2.0, 3.0, ptr::null(), 0, &mut ex) }, 0);
        let want =
        search_extremes(&SimpleUniform::new(6.0, 10.0).unwrap(), 2.0, 3.0, &[]).unwrap(); assert_eq!( [ ex.moment_value, ex.moment_x, ex.deflection_value,
        ex.deflection_x ] .map(f64::to_bits), [ want.moment.value, want.moment.x, want.deflection.value, want.deflection.x ] .map(f64::to_bits) );
        let saved = ex;
        // SAFETY: a null couple array of nonzero count is rejected without dereferencing it.
        assert_eq!(unsafe { rm_beams_search_extremes(&uniform, 2.0, 3.0, ptr::null(), 1, &mut ex) }, 4);
        assert_eq!(last().name, named(4, "couples").name);
        // SAFETY: an oversized count is rejected before the couple array is read.
        assert_eq!(unsafe { rm_beams_search_extremes(&uniform, 2.0, 3.0, &1.0, usize::MAX, &mut ex) }, 1);
        assert_eq!(ex, saved); }
        // Given metadata and ABI records, when inspected, then names, sizes and offsets match.
        metadata_and_layout { for (status, name) in (0..).zip([ "ok", "invalid_input", "length_mismatch", "no_value", "null_pointer", "panic", "unknown_error", ])
        { assert_eq!(text(rm_beams_status_name(status)), name); } assert_eq!(text(rm_beams_status_name(99)), "unknown");
        let source = include_str!("../../tests/fixtures.rs"); for (k, name) in source .split("const FUNCTIONS") .nth(1) .unwrap() .split('"') .skip(1)
        .step_by(2) .take(17) .enumerate() { assert_eq!(text(rm_beams_kind_name(k as u32)), name); } assert!(rm_beams_kind_name(17).is_null());
        assert_eq!(text(rm_beams_version()), ricemath_beams::VERSION); assert_eq!(size_of::<RmBeamsError>(), 128); assert_eq!( [
        offset_of!(RmBeamsError, expected), offset_of!(RmBeamsError, found), offset_of!(RmBeamsError, status), offset_of!(RmBeamsError, name),
        offset_of!(RmBeamsError, reason) ], [0, 8, 16, 20, 48] ); assert_eq!( ( size_of::<RmBeamsBeam<f64>>(), offset_of!(RmBeamsBeam<f64>, args) ), (40, 8)
        ); assert_eq!( ( size_of::<RmBeamsBeam<f32>>(), offset_of!(RmBeamsBeam<f32>, args) ), (20, 4) ); }
    }
}
