//! C ABI for checked beam types; results use the core crate's sign and unit conventions.
use core::{ffi::c_char, panic::AssertUnwindSafe};
use ricemath_beams::stiffness::{
    NodeSupport, SpanSolution, StiffnessSpan, stiffness_at, stiffness_solve,
};
use ricemath_beams::whole_task::BeamCase;
use ricemath_beams::{
    Beam, CantileverEndCouple, CantileverPartialUniform, CantileverPoint, CantileverTriangular,
    CantileverUniform, ClosedFormExtremes, Error, Extremes, FixedPoint, FixedUniform, Float,
    OverhangPoint, OverhangUniform, ProppedPoint, ProppedUniform, Reactions, Response,
    SimpleCouple, SimpleEndMoments, SimplePartialUniform, SimplePoint, SimpleTriangular,
    SimpleUniform, search_extremes,
};
use ricemath_beams::{
    Load, LoadedBeam, MovingMoment, SpanEnds, SpanLoad, Supports, continuous_at,
    continuous_span_ends, influence_moment, influence_reaction_a, influence_reaction_b,
    influence_shear, moving_max_moment, moving_max_moment_at,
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
        #[doc = concat!("`", stringify!($name), "`")]
        pub const $name: $t = $value;
    )*};
}
constants!(statuses;
    RM_BEAMS_OK = 0, c"ok"; RM_BEAMS_INVALID_INPUT = 1, c"invalid_input";
    RM_BEAMS_LENGTH_MISMATCH = 2, c"length_mismatch"; RM_BEAMS_NO_VALUE = 3, c"no_value";
    RM_BEAMS_NULL_POINTER = 4, c"null_pointer"; RM_BEAMS_PANIC = 5, c"panic"; RM_BEAMS_UNKNOWN_ERROR = 6, c"unknown_error";
    RM_BEAMS_UNAVAILABLE = 7, c"unavailable"; RM_BEAMS_NON_FINITE = 8, c"non_finite";
);
constants!(u32; RM_BEAMS_SIMPLE_COUPLE = 4;);
/// Required constructor argument counts, indexed by beam kind.
pub const KIND_ARGS: [usize; 17] = [3, 2, 4, 2, 3, 3, 3, 2, 2, 4, 2, 3, 2, 3, 2, 3, 3];
macro_rules! record {
    ([$($derive:ident),*] $name:ident $(<$t:ident>)? { $($field:ident: $ty:ty),* }) => {
        #[doc = concat!("`", stringify!($name), "`")]
        #[repr(C)]
        #[derive(Clone, Copy, Debug, PartialEq, $($derive),*)]
        pub struct $name $(<$t>)? { $(#[doc = concat!("`", stringify!($field), "`")] pub $field: $ty),* }
    };
}
record!([Default] RmBeamsBeam<T> { kind: u32, args: [T; 4] });
record!([Default] RmBeamsReactions<T> { force_a: T, force_b: T, moment_a: T, moment_b: T });
record!([Default] RmBeamsResponse<T> { shear: T, moment: T, slope: T, deflection: T });
record!([Default] RmBeamsExtremes<T> { moment_value: T, moment_x: T, deflection_value: T, deflection_x: T });
constants!(u32;
    RM_BEAMS_DETAIL_EXPECTED = 1; RM_BEAMS_DETAIL_FOUND = 2; RM_BEAMS_DETAIL_INDEX = 4;
    RM_BEAMS_DETAIL_EXPECTED_VALUE = 8; RM_BEAMS_DETAIL_FOUND_VALUE = 16;
);
/// Caller-owned error detail, shared by both floating-point precisions.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmBeamsErrorDetail {
    /// Complete return code; zero on success.
    pub code: i32,
    /// Valid numeric fields, selected by `RM_BEAMS_DETAIL_*` bits.
    pub set: u32,
    /// Expected count, valid when its bit is set; otherwise zero.
    pub expected: u64,
    /// Found count, valid when its bit is set; otherwise zero.
    pub found: u64,
    /// Element index, valid when its bit is set; otherwise zero.
    pub index: u64,
    /// Expected numeric value, valid when its bit is set; otherwise zero.
    pub expected_value: f64,
    /// Found numeric value, valid when its bit is set; otherwise zero.
    pub found_value: f64,
    /// Core field name as zero-terminated UTF-8, before argument aliasing.
    pub field: [c_char; 32],
    /// Reason as zero-terminated UTF-8.
    pub reason: [c_char; 128],
}
/// Small boundary error; detail is materialized only when finishing a call.
#[derive(Clone, Copy, Debug)]
pub struct Fault {
    code: i32,
    field: &'static str,
    reason: &'static str,
    expected: Option<u64>,
    found: Option<u64>,
}
/// Preserve the core field and reason while encoding its C argument position.
#[must_use]
pub fn fault_of(e: &Error, inputs: &[&str]) -> Fault {
    let mut fault = Fault {
        code: error_status(e),
        field: "",
        reason: "",
        expected: None,
        found: None,
    };
    match e {
        Error::InvalidInput { name, reason } => {
            fault.field = name;
            fault.reason = reason;
        }
        Error::LengthMismatch {
            name,
            expected,
            found,
        } => {
            fault.field = name;
            fault.expected = u64::try_from(*expected).ok();
            fault.found = u64::try_from(*found).ok();
        }
        Error::NoValue { reason } => fault.reason = reason,
        _ => {}
    }
    let name = match e {
        Error::InvalidInput { name, .. } | Error::LengthMismatch { name, .. } => Some(*name),
        _ => None,
    };
    fault.code = error_code(fault.code, name, inputs);
    fault
}
impl Fault {
    /// Materialize zero-filled detail with bounded, zero-terminated UTF-8 texts.
    #[must_use]
    pub fn detail(&self) -> RmBeamsErrorDetail {
        let mut d = RmBeamsErrorDetail {
            code: self.code,
            set: 0,
            expected: 0,
            found: 0,
            index: 0,
            expected_value: 0.0,
            found_value: 0.0,
            field: [0; 32],
            reason: [0; 128],
        };
        if let Some(v) = self.expected {
            d.expected = v;
            d.set |= RM_BEAMS_DETAIL_EXPECTED;
        }
        if let Some(v) = self.found {
            d.found = v;
            d.set |= RM_BEAMS_DETAIL_FOUND;
        }
        copy_text(self.field, &mut d.field);
        copy_text(self.reason, &mut d.reason);
        d
    }
}
fn copy_text(text: &str, out: &mut [c_char]) {
    let mut end = text.len().min(out.len().saturating_sub(1));
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    for (dst, src) in out.iter_mut().zip(text.bytes().take(end)) {
        *dst = c_char::from_ne_bytes([src]);
    }
}
// C boundary: each export guarantees detail is null or one separate writable record.
fn finish(result: Result<(), Fault>, detail: *mut RmBeamsErrorDetail) -> i32 {
    let fault = result.err().unwrap_or(Fault {
        code: 0,
        field: "",
        reason: "",
        expected: None,
        found: None,
    });
    if !detail.is_null() {
        // SAFETY: the export contract guarantees aligned, writable detail separate from all arguments.
        unsafe {
            detail.write(fault.detail());
        }
    }
    fault.code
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
/// Decode the error kind from a complete C return code.
#[unsafe(no_mangle)]
pub extern "C" fn rm_beams_error_kind(code: i32) -> i32 {
    code & 255
}
/// Return the static name of the error kind in a complete C return code.
#[unsafe(no_mangle)]
pub extern "C" fn rm_beams_error_kind_name(code: i32) -> *const c_char {
    rm_beams_status_name(rm_beams_error_kind(code))
}
fn error_code(kind: i32, name: Option<&str>, args: &[&str]) -> i32 {
    let position = name.and_then(|name| {
        args.iter()
            .position(|arg| *arg == name)
            .or_else(|| args.iter().position(|arg| *arg == "beam"))
    });
    kind + position
        .and_then(|p| i32::try_from(p).ok())
        .map_or(0, |p| 256 * (p + 1))
}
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
            $(#[doc = concat!("`", stringify!($v), "`")] $v($v<T>)),*
        }
        impl<T: Float> AnyBeam<T> {
            /// Check the kind and arguments, then call the core constructor.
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
constants!(u32; RM_BEAMS_LOAD_POINT = 0; RM_BEAMS_LOAD_COUPLE = 1; RM_BEAMS_LOAD_DISTRIBUTED = 2;
    RM_BEAMS_SIMPLE_SIMPLE = 0; RM_BEAMS_FIXED_FREE = 1; RM_BEAMS_FIXED_FIXED = 2; RM_BEAMS_FIXED_SIMPLE = 3;);
record!([Default] RmBeamsLoad<T> { kind: u32, args: [T; 4] });
record!([] RmBeamsLoadedBeam<T> { length: T, supports: u32, loads: *const RmBeamsLoad<T>, count: usize });
record!([Default] RmBeamsMovingMoment<T> { value: T, section: T, front: T });
record!([Default] RmBeamsSpanLoad<T> { length: T, w: T, p: T, a: T });
record!([Default] RmBeamsSpanEnds<T> { moment_left: T, moment_right: T, shear_left: T, shear_right: T });
/// Largest continuous beam supported by the C boundary.
pub const MAX_SPANS: usize = 16;
/// Decode the C support code.
/// # Errors
/// Returns `InvalidInput` named `supports` for an unknown code.
pub fn supports_from_code(code: u32) -> Result<Supports, Error> {
    match code {
        0 => Ok(Supports::SimpleSimple),
        1 => Ok(Supports::FixedFree),
        2 => Ok(Supports::FixedFixed),
        3 => Ok(Supports::FixedSimple),
        _ => Err(Error::InvalidInput {
            name: "supports",
            reason: "is not a support code (0 to 3)",
        }),
    }
}
/// Decode a C load. The core constructor checks its numeric values.
/// # Errors
/// Returns `InvalidInput` named `loads` for an unknown kind.
pub fn load_from_c<T: Float>(l: &RmBeamsLoad<T>) -> Result<Load<T>, Error> {
    let [a, b, c, d] = l.args;
    match l.kind {
        0 => Ok(Load::Point { a, p: b }),
        1 => Ok(Load::Couple { a, m: b }),
        2 => Ok(Load::Distributed {
            a1: a,
            a2: b,
            w1: c,
            w2: d,
        }),
        _ => Err(Error::InvalidInput {
            name: "loads",
            reason: "has a load kind that is not 0, 1 or 2",
        }),
    }
}
/// Collect applied couple positions in load order for the core search.
pub fn couple_positions<T: Float>(loads: &[Load<T>]) -> Vec<T> {
    loads
        .iter()
        .filter_map(|l| match l {
            Load::Couple { a, .. } => Some(*a),
            _ => None,
        })
        .collect()
}
fn span_limit() -> Error {
    Error::InvalidInput {
        name: "spans",
        reason: "has more than 16 spans (C library limit)",
    }
}
macro_rules! span_dispatch {
    ($spans:ident, $array:ident, $call:expr; $($n:literal),*) => {
        match $spans.len() { $($n => { let $array = <&[_; $n]>::try_from($spans).map_err(|_| span_limit())?; $call }),*, _ => Err(span_limit()) }
    };
}
/// Dispatch continuous span ends to the const generic core.
/// # Errors
/// Returns core validation errors, a span limit error, or an output length mismatch.
pub fn span_ends_dyn<T: Float>(
    spans: &[SpanLoad<T>],
    out: &mut [SpanEnds<T>],
) -> Result<(), Error> {
    if spans.len() > MAX_SPANS {
        return Err(span_limit());
    }
    if out.len() != spans.len() {
        return Err(Error::LengthMismatch {
            name: "out",
            expected: spans.len(),
            found: out.len(),
        });
    }
    span_dispatch!(spans, a, { let ends = continuous_span_ends(a)?; out.copy_from_slice(&ends); Ok(()) }; 0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16)
}
/// Dispatch a continuous response to the const generic core.
/// # Errors
/// Returns the core validation error or an error for more than 16 spans.
pub fn continuous_at_dyn<T: Float>(
    spans: &[SpanLoad<T>],
    span: usize,
    x: T,
    e: T,
    i: T,
) -> Result<Response<T>, Error> {
    span_dispatch!(spans, a, continuous_at(a, span, x, e, i); 0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16)
}
constants!(u32; RM_BEAMS_NODE_FREE = 0; RM_BEAMS_NODE_PINNED = 1; RM_BEAMS_NODE_FIXED = 2;);
record!([] RmBeamsStiffnessSpan<T> { length: T, e: T, i: T, loads: *const RmBeamsLoad<T>, count: usize });
record!([Default] RmBeamsSpanSolution<T> {
    force_a: T, force_b: T, moment_a: T, moment_b: T,
    deflection_a: T, slope_a: T, deflection_b: T, slope_b: T
});
/// Decode a C node support code.
/// # Errors
/// Returns `InvalidInput` named `supports` for an unknown code.
pub fn node_support_from_code(code: u32) -> Result<NodeSupport, Error> {
    let nodes = [NodeSupport::Free, NodeSupport::Pinned, NodeSupport::Fixed];
    nodes
        .get(code as usize)
        .copied()
        .ok_or(Error::InvalidInput {
            name: "supports",
            reason: "is not a node support code (0 to 2)",
        })
}
/// Dispatch the general stiffness method to the const generic core.
/// # Errors
/// Returns core validation errors or an error for more than 16 spans.
pub fn stiffness_solve_dyn<T: Float>(
    spans: &[StiffnessSpan<'_, T>],
    supports: &[NodeSupport],
) -> Result<Vec<SpanSolution<T>>, Error> {
    span_dispatch!(spans, a, Ok(stiffness_solve(a, supports)?.to_vec()); 0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16)
}
/// Dispatch a response of the general stiffness method to the const generic core.
/// # Errors
/// Returns core validation errors or an error for more than 16 spans.
pub fn stiffness_at_dyn<T: Float>(
    spans: &[StiffnessSpan<'_, T>],
    supports: &[NodeSupport],
    span: usize,
    x: T,
) -> Result<Response<T>, Error> {
    span_dispatch!(spans, a, stiffness_at(a, supports, span, x); 0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16)
}
impl From<Error> for BoundaryError {
    fn from(e: Error) -> Self {
        Self::Core(e)
    }
}
// C boundary array access: null and byte limits are checked before making a slice.
unsafe fn array_slice<'a, T>(
    p: *const T,
    n: usize,
    name: &'static str,
) -> Result<&'a [T], BoundaryError> {
    if p.is_null() && n > 0 {
        return Err(BoundaryError::Null(name));
    }
    if n > isize::MAX.unsigned_abs() / size_of::<T>() {
        return Err(Error::InvalidInput {
            name,
            reason: "is too long",
        }
        .into());
    }
    if n == 0 {
        return Ok(&[]);
    }
    // SAFETY: the C caller supplies n aligned readable items in one allocation, checked for null and size.
    Ok(unsafe { core::slice::from_raw_parts(p, n) })
}
fn convert_response<T>(r: Response<T>) -> RmBeamsResponse<T> {
    RmBeamsResponse {
        shear: r.shear,
        moment: r.moment,
        slope: r.slope,
        deflection: r.deflection,
    }
}
fn convert_moving<T>(m: MovingMoment<T>) -> RmBeamsMovingMoment<T> {
    RmBeamsMovingMoment {
        value: m.value,
        section: m.section,
        front: m.front,
    }
}
macro_rules! boundary {
    ($name:ident, ($($arg:ident: $ty:ty),*), $out:ty, $doc:literal, $output:ident, $body:expr) => {
        /// Evaluate the core function and return its error code.
        /// # Safety
        #[doc = $doc]
        /// All nonnull pointers must be aligned and valid; inputs must remain unchanged during the call.
        /// `out` must be writable and must not overlap an input.
        /// `detail` is null or aligned and valid for one struct write, without overlap with another argument.
        /// Use one detail struct per call in progress; overlap is not checked.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($arg: $ty,)* $output: *mut $out, detail: *mut RmBeamsErrorDetail) -> i32 {
            let call = |_: &()| $body;
            // SAFETY: the caller supplies valid separate inputs and output; invoke checks output for null.
            finish(unsafe { invoke(&(), $output, &[$(stringify!($arg),)* stringify!($output)], call) }, detail)
        }
    };
}
macro_rules! engine_exports {
    ($t:ty, $r:ident, $at:ident, $ex:ident, $ia:ident, $ib:ident, $is:ident, $im:ident, $ma:ident, $mm:ident, $ce:ident, $ca:ident) => {
        engine_exports!(@loaded $r, $t, (), RmBeamsReactions<$t>, b, loads, { let r = b.reactions()?; Ok(RmBeamsReactions { force_a: r.force_a, force_b: r.force_b, moment_a: r.moment_a, moment_b: r.moment_b }) });
        engine_exports!(@loaded $at, $t, (x: $t, e: $t, i: $t), RmBeamsResponse<$t>, b, loads, { Ok(convert_response(b.at(x, e, i)?)) });
        engine_exports!(@loaded $ex, $t, (e: $t, i: $t), RmBeamsExtremes<$t>, b, loads, { Ok(convert_extremes(search_extremes(&b, e, i, &couple_positions(&loads))?)) });
        boundary!($ia, (span: $t, load_x: $t), $t, "`out` points to one item.", out, { Ok(influence_reaction_a(span, load_x)?) });
        boundary!($ib, (span: $t, load_x: $t), $t, "`out` points to one item.", out, { Ok(influence_reaction_b(span, load_x)?) });
        boundary!($is, (span: $t, section: $t, load_x: $t), $t, "`out` points to one item.", out, { Ok(influence_shear(span, section, load_x)?) });
        boundary!($im, (span: $t, section: $t, load_x: $t), $t, "`out` points to one item.", out, { Ok(influence_moment(span, section, load_x)?) });
        engine_exports!(@moving $ma, $t, (section: $t), span, axles, spacings, moving_max_moment_at(span, section, axles, spacings));
        engine_exports!(@moving $mm, $t, (), span, axles, spacings, moving_max_moment(span, axles, spacings));
        boundary!($ce, (spans: *const RmBeamsSpanLoad<$t>, n: usize), RmBeamsSpanEnds<$t>, "`spans` and `out` each point to n items; a null spans pointer is allowed for n = 0.", out, {
            // SAFETY: the caller supplies n readable span records; the helper checks null and size.
            let spans = unsafe { array_slice(spans, n, "spans") }?;
            let spans = engine_exports!(@spans spans);
            let zero = SpanEnds { moment_left: 0.0, moment_right: 0.0, shear_left: 0.0, shear_right: 0.0 };
            let mut ends = vec![zero; spans.len()]; span_ends_dyn(&spans, &mut ends)?;
            let mut converted = ends.into_iter().map(|v| RmBeamsSpanEnds { moment_left: v.moment_left, moment_right: v.moment_right, shear_left: v.shear_left, shear_right: v.shear_right });
            let first = converted.next().ok_or_else(span_limit)?;
            for (k, item) in (1..).zip(converted) {
                // SAFETY: all validation succeeded and the caller supplies n writable items, separate from inputs.
                let dst = unsafe { out.add(k) };
                // SAFETY: dst is one of the validated output items; invoke checked out for null.
                unsafe { dst.write(item); }
            }
            Ok(first)
        });
        boundary!($ca, (spans: *const RmBeamsSpanLoad<$t>, n: usize, span: usize, x: $t, e: $t, i: $t), RmBeamsResponse<$t>, "`spans` points to n items, `out` to one; null spans is allowed for n = 0.", out, {
            // SAFETY: the caller supplies n readable span records; the helper checks null and size.
            let spans = unsafe { array_slice(spans, n, "spans") }?;
            let spans = engine_exports!(@spans spans); Ok(convert_response(continuous_at_dyn(&spans, span, x, e, i)?))
        });
    };
    (@spans $spans:ident) => {{
        if $spans.len() > MAX_SPANS { return Err(span_limit().into()); }
        $spans.iter().map(|s| SpanLoad { length: s.length, w: s.w, p: s.p, a: s.a }).collect::<Vec<_>>()
    }};
    (@loaded $name:ident, $t:ty, ($($arg:ident: $ty:ty),*), $out:ty, $b:ident, $loads:ident, $body:expr) => {
        /// Evaluate a loaded beam through the core superposition engine.
        /// # Safety
        /// `beam` points to one record, its loads pointer to count items (null allowed for zero), and `out` to one item.
        /// Nonnull pointers must be aligned and valid; inputs must remain unchanged and `out` must not overlap an input.
        /// `detail` is null or aligned and valid for one struct write, without overlap with another argument.
        /// Use one detail struct per call in progress; overlap is not checked.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(beam: *const RmBeamsLoadedBeam<$t>, $($arg: $ty,)* out: *mut $out, detail: *mut RmBeamsErrorDetail) -> i32 {
            let call = |input: &RmBeamsLoadedBeam<$t>| {
                let supports = supports_from_code(input.supports)?;
                // SAFETY: caller supplies count readable loads; helper checks null and size.
                let raw = unsafe { array_slice(input.loads, input.count, "loads") }?;
                let $loads = raw.iter().map(load_from_c).collect::<Result<Vec<_>, _>>()?;
                let $b = LoadedBeam::new(input.length, supports, &$loads)?; $body
            };
            // SAFETY: the caller supplies one beam and one separate output; invoke checks both for null.
            finish(unsafe { invoke(beam, out, &["beam", $(stringify!($arg),)* "out"], call) }, detail)
        }
    };
    (@moving $name:ident, $t:ty, ($($arg:ident: $ty:ty),*), $span:ident, $axles:ident, $spacings:ident, $call:expr) => {
        boundary!($name, ($span: $t, $($arg: $ty,)* axles: *const $t, axle_count: usize, spacings: *const $t, spacing_count: usize), RmBeamsMovingMoment<$t>, "`axles` points to `axle_count` items, `spacings` to `spacing_count`, `out` to one. Null arrays are allowed for zero counts.", out, {
            // SAFETY: the caller supplies axle_count readable items; helper checks null and size.
            let $axles = unsafe { array_slice(axles, axle_count, "axles") }?;
            // SAFETY: the caller supplies spacing_count readable items; helper checks null and size.
            let $spacings = unsafe { array_slice(spacings, spacing_count, "spacings") }?;
            Ok(convert_moving($call?))
        });
    };
}
engine_exports!(
    f64,
    rm_beams_loaded_reactions,
    rm_beams_loaded_at,
    rm_beams_loaded_extremes,
    rm_beams_influence_reaction_a,
    rm_beams_influence_reaction_b,
    rm_beams_influence_shear,
    rm_beams_influence_moment,
    rm_beams_moving_max_moment_at,
    rm_beams_moving_max_moment,
    rm_beams_continuous_span_ends,
    rm_beams_continuous_at
);
engine_exports!(
    f32,
    rm_beams_loaded_reactions_f32,
    rm_beams_loaded_at_f32,
    rm_beams_loaded_extremes_f32,
    rm_beams_influence_reaction_a_f32,
    rm_beams_influence_reaction_b_f32,
    rm_beams_influence_shear_f32,
    rm_beams_influence_moment_f32,
    rm_beams_moving_max_moment_at_f32,
    rm_beams_moving_max_moment_f32,
    rm_beams_continuous_span_ends_f32,
    rm_beams_continuous_at_f32
);
macro_rules! stiffness_exports {
    ($t:ty, $solve:ident, $at:ident) => {
        boundary!($solve, (spans: *const RmBeamsStiffnessSpan<$t>, n: usize, supports: *const u32, support_count: usize), RmBeamsSpanSolution<$t>, "`spans` and `out` each point to n items, `supports` to `support_count`; each span loads pointer to its count items. Null is allowed for zero counts.", out, {
            stiffness_exports!(@inputs $t, spans, n, supports, support_count);
            let mut converted = stiffness_solve_dyn(&spans, &supports)?.into_iter().map(|v| RmBeamsSpanSolution {
                force_a: v.ends.force_a, force_b: v.ends.force_b, moment_a: v.ends.moment_a, moment_b: v.ends.moment_b,
                deflection_a: v.deflection_a, slope_a: v.slope_a, deflection_b: v.deflection_b, slope_b: v.slope_b,
            });
            let first = converted.next().ok_or_else(span_limit)?;
            for (k, item) in (1..).zip(converted) {
                // SAFETY: validation succeeded, invoke checked out for null, and the caller supplies n writable items.
                unsafe { out.add(k).write(item) };
            }
            Ok(first)
        });
        boundary!($at, (spans: *const RmBeamsStiffnessSpan<$t>, n: usize, supports: *const u32, support_count: usize, span: usize, x: $t), RmBeamsResponse<$t>, "`spans` points to n items, `supports` to `support_count`, `out` to one; each span loads pointer to its count items. Null is allowed for zero counts.", out, {
            stiffness_exports!(@inputs $t, spans, n, supports, support_count);
            Ok(convert_response(stiffness_at_dyn(&spans, &supports, span, x)?))
        });
    };
    (@inputs $t:ty, $spans:ident, $n:ident, $supports:ident, $count:ident) => {
        // SAFETY: the caller supplies n readable span records; the helper checks null and size.
        let raw = unsafe { array_slice($spans, $n, "spans") }?;
        if raw.len() > MAX_SPANS { return Err(span_limit().into()); }
        // SAFETY: the caller supplies support_count readable codes; the helper checks null and size.
        let codes = unsafe { array_slice($supports, $count, "supports") }?;
        let mut loads = Vec::with_capacity(raw.len());
        for s in raw {
            // SAFETY: the caller supplies count readable loads; the helper checks null and size.
            let items = unsafe { array_slice(s.loads, s.count, "spans") }?;
            loads.push(items.iter().map(load_from_c::<$t>).collect::<Result<Vec<_>, _>>()?);
        }
        let $spans: Vec<_> = raw.iter().zip(&loads)
            .map(|(s, loads)| StiffnessSpan { length: s.length, e: s.e, i: s.i, loads })
            .collect();
        let $supports = codes.iter().map(|&c| node_support_from_code(c)).collect::<Result<Vec<_>, _>>()?;
    };
}
stiffness_exports!(f64, rm_beams_stiffness_solve, rm_beams_stiffness_at);
stiffness_exports!(f32, rm_beams_stiffness_solve_f32, rm_beams_stiffness_at_f32);
enum BoundaryError {
    Core(Error),
    Null(&'static str),
    Panic,
}
macro_rules! exports {
    (@helpers) => {
        // All pointer access stays inside these C boundary helpers.
        unsafe fn invoke<B, R>( beam: *const B, out: *mut R, args: &[&str], f: impl FnOnce(&B) -> Result<R, BoundaryError>,
        ) -> Result<(), Fault> { let result = if beam.is_null() { Err(BoundaryError::Null("beam")) } else if out.is_null() { Err(BoundaryError::Null("out")) } else {
        // SAFETY: the export contract requires a readable beam; null was checked above.
        catch_unwind(AssertUnwindSafe(|| f(unsafe { &*beam }))).unwrap_or(Err(BoundaryError::Panic)) }; match result { Ok(value) => {
        // SAFETY: the export contract requires writable out; it is nonnull here.
        unsafe { out.write(value); } Ok(()) } Err(BoundaryError::Core(e)) => Err(fault_of(&e, args)),
        Err(BoundaryError::Null(n)) => Err(Fault { code: error_code(4, Some(n), args), field: n,
            reason: "the pointer is null", expected: None, found: None }),
        Err(BoundaryError::Panic) => Err(Fault { code: 5, field: "", reason: "the library had an internal error", expected: None, found: None }), } }
        unsafe fn couple_slice<'a, T>(p: *const T, n: usize) -> Result<&'a [T], BoundaryError> { if p.is_null() && n > 0 {
        return Err(BoundaryError::Null("couples")); } if n > isize::MAX.unsigned_abs() / size_of::<T>() { return Err(BoundaryError::Core(Error::InvalidInput {
        name: "couples", reason: "is too long", })); } if n == 0 { return Ok(&[]); }
        // SAFETY: the export contract requires n readable elements in one allocation.
        Ok(unsafe { core::slice::from_raw_parts(p, n) }) }
    };
    ($($name:ident, $t:ty, $out:ident, ($($arg:ident: $ty:ty),*), $input:ident, $body:expr);* $(;)?) => {$(
        /// Evaluate a checked beam and return its error code.
        /// # Safety
        /// Nonnull pointers must be aligned and valid for their indicated type and count.
        /// Output must be writable and must not overlap any input; inputs must not be mutated during the call.
        /// `detail` is null or aligned and valid for one struct write, without overlap with another argument.
        /// Use one detail struct per call in progress; overlap is not checked.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(beam: *const RmBeamsBeam<$t>, $($arg: $ty,)* out: *mut $out<$t>, detail: *mut RmBeamsErrorDetail) -> i32 {
            let call = |$input: &RmBeamsBeam<$t>| -> Result<$out<$t>, BoundaryError> { $body };
            // SAFETY: caller guarantees validity and separation of nonnull pointers.
            finish(unsafe { invoke(beam, out, &["beam", $(stringify!($arg),)* "out"], call) }, detail)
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
// Additional core functions retain the existing export order.
macro_rules! additional_exports {
    ($t:ty, $def:ident, $slope:ident, $ext:ident) => {
        boundary!($def, (span: $t, section: $t, load_x: $t, e: $t, i: $t), $t, "`out` points to one item.", out, {
            Ok(ricemath_beams::influence::influence_deflection(span, section, load_x, e, i)?)
        });
        boundary!($slope, (span: $t, section: $t, load_x: $t, e: $t, i: $t), $t, "`out` points to one item.", out, {
            Ok(ricemath_beams::influence::influence_slope(span, section, load_x, e, i)?)
        });
        boundary!($ext, (spans: *const RmBeamsSpanLoad<$t>, n: usize, e: $t, i: $t), RmBeamsExtremes<$t>, "`spans` and `out` point to n items; null spans is allowed for n = 0.", out, {
            // SAFETY: caller supplies n readable records; helper checks null and size.
            let spans = unsafe { array_slice(spans, n, "spans") }?;
            let spans = engine_exports!(@spans spans);
            let converted = continuous_extremes_vec(&spans, e, i)?;
            let mut converted = converted.into_iter().map(convert_extremes);
            let first = converted.next().ok_or_else(span_limit)?;
            for (k, item) in (1..).zip(converted) {
                // SAFETY: validation succeeded; caller supplies n separate writable items.
                unsafe { out.add(k).write(item); }
            }
            Ok(first)
        });
    };
}
fn continuous_extremes_vec<T: Float>(
    spans: &[SpanLoad<T>],
    e: T,
    i: T,
) -> Result<Vec<Extremes<T>>, Error> {
    span_dispatch!(spans, a, Ok(ricemath_beams::continuous::continuous_extremes(a, e, i)?.to_vec()); 0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16)
}
additional_exports!(
    f64,
    rm_beams_influence_deflection,
    rm_beams_influence_slope,
    rm_beams_continuous_extremes
);
additional_exports!(
    f32,
    rm_beams_influence_deflection_f32,
    rm_beams_influence_slope_f32,
    rm_beams_continuous_extremes_f32
);
constants!(i32;
    RM_BEAMS_CASE_SIMPLE_POINT = 0; RM_BEAMS_CASE_SIMPLE_UNIFORM = 1;
    RM_BEAMS_CASE_CANTILEVER_POINT = 2; RM_BEAMS_CASE_CANTILEVER_UNIFORM = 3;
    RM_BEAMS_CASE_FIXED_POINT = 4; RM_BEAMS_CASE_FIXED_UNIFORM = 5;
    RM_BEAMS_CASE_PROPPED_POINT = 6; RM_BEAMS_CASE_PROPPED_UNIFORM = 7;
);
record!([Default] RmBeamsBeamCheck<T> {
    force_a: T, force_b: T, moment_a: T, moment_b: T, largest_shear: T,
    moment_value: T, moment_x: T, deflection_value: T, deflection_x: T,
    stress: T, span_ratio: T, has_span_ratio: i32
});
/// Make the case of the whole-beam check from its C code; `a` is the position of a point force and
/// `load` is the force `p` or the uniform load `w`.
fn beam_case_from_code<T: Float>(code: i32, a: T, load: T) -> Result<BeamCase<T>, Error> {
    Ok(match code {
        RM_BEAMS_CASE_SIMPLE_POINT => BeamCase::SimplePoint { a, p: load },
        RM_BEAMS_CASE_SIMPLE_UNIFORM => BeamCase::SimpleUniform { w: load },
        RM_BEAMS_CASE_CANTILEVER_POINT => BeamCase::CantileverPoint { a, p: load },
        RM_BEAMS_CASE_CANTILEVER_UNIFORM => BeamCase::CantileverUniform { w: load },
        RM_BEAMS_CASE_FIXED_POINT => BeamCase::FixedPoint { a, p: load },
        RM_BEAMS_CASE_FIXED_UNIFORM => BeamCase::FixedUniform { w: load },
        RM_BEAMS_CASE_PROPPED_POINT => BeamCase::ProppedPoint { a, p: load },
        RM_BEAMS_CASE_PROPPED_UNIFORM => BeamCase::ProppedUniform { w: load },
        _ => {
            return Err(Error::InvalidInput {
                name: "case_kind",
                reason: "is not a known case",
            });
        }
    })
}
fn beam_check_dyn<T: Float>(
    length: T,
    (case_kind, a, load): (i32, T, T),
    (e, i, extreme_fibre): (T, T, T),
) -> Result<RmBeamsBeamCheck<T>, Error> {
    let case = beam_case_from_code(case_kind, a, load)?;
    let c = ricemath_beams::whole_task::beam_check(length, case, e, i, extreme_fibre)?;
    Ok(RmBeamsBeamCheck {
        force_a: c.reactions.force_a,
        force_b: c.reactions.force_b,
        moment_a: c.reactions.moment_a,
        moment_b: c.reactions.moment_b,
        largest_shear: c.largest_shear,
        moment_value: c.extremes.moment.value,
        moment_x: c.extremes.moment.x,
        deflection_value: c.extremes.deflection.value,
        deflection_x: c.extremes.deflection.x,
        stress: c.stress,
        span_ratio: c.span_ratio.unwrap_or_else(|| T::from_f64(f64::NAN)),
        has_span_ratio: i32::from(c.span_ratio.is_some()),
    })
}
macro_rules! whole_task_exports {
    ($t:ty, $name:ident) => {
        /// Check one beam in one call: reactions, largest shear, extremes, stress and span ratio.
        /// # Safety
        /// `out` must be writable and must not overlap an input; it points to one record.
        /// `detail` is null or aligned and valid for one struct write, without overlap with another argument.
        /// Use one detail struct per call in progress; overlap is not checked.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            length: $t,
            case_kind: i32,
            a: $t,
            load: $t,
            e: $t,
            i: $t,
            extreme_fibre: $t,
            out: *mut RmBeamsBeamCheck<$t>,
            detail: *mut RmBeamsErrorDetail,
        ) -> i32 {
            let call = |_: &()| {
                Ok(beam_check_dyn(
                    length,
                    (case_kind, a, load),
                    (e, i, extreme_fibre),
                )?)
            };
            let names = [
                "length",
                "case_kind",
                "a",
                "load",
                "e",
                "i",
                "extreme_fibre",
                "out",
            ];
            // SAFETY: the caller supplies a valid separate output; invoke checks it for null.
            let mut result = unsafe { invoke(&(), out, &names, call) };
            if let Err(fault) = &mut result {
                // The core names `p` and `w` stay in the detail; the code names the C argument `load`.
                if matches!(fault.field, "p" | "w") {
                    fault.code = error_code(fault.code & 255, Some("load"), &names);
                }
            }
            finish(result, detail)
        }
    };
}
whole_task_exports!(f64, rm_beams_beam_check);
whole_task_exports!(f32, rm_beams_beam_check_f32);
#[cfg(test)]
mod tests {
    use super::*;
    use core::{
        ffi::CStr,
        fmt::Debug,
        mem::{align_of, offset_of, size_of},
        ptr,
    };
    // Assertions live in helpers to keep each test under the cognitive complexity limit.
    fn same<T: PartialEq + Debug + ?Sized>(got: &T, want: &T) {
        assert_eq!(got, want);
    }
    fn status_is(want: i32, got: i32) {
        assert_eq!(got, want);
    }
    fn text(p: *const c_char) -> String {
        // SAFETY: callers supply live, zero-terminated UTF-8 strings.
        unsafe { CStr::from_ptr(p).to_str().unwrap().into() }
    }
    macro_rules! ffi {
        ($status:expr, $call:expr) => {
            // SAFETY: pointers are live and separate, or null or oversized and rejected unread.
            status_is($status, unsafe { $call });
        };
    }
    macro_rules! scenarios { ($($name:ident $body:block)*) => {$(#[test] fn $name() $body)*}; }
    // Given the shared detail record, when laid out, then both precisions use this ABI.
    scenarios! { detail_layout {
        same(&size_of::<RmBeamsErrorDetail>(), &208); same( &[ offset_of!(RmBeamsErrorDetail, code), offset_of!(RmBeamsErrorDetail, set),
        offset_of!(RmBeamsErrorDetail, expected), offset_of!(RmBeamsErrorDetail, found), offset_of!(RmBeamsErrorDetail, index),
        offset_of!(RmBeamsErrorDetail, expected_value), offset_of!(RmBeamsErrorDetail, found_value), offset_of!(RmBeamsErrorDetail, field),
        offset_of!(RmBeamsErrorDetail, reason), ], &[0, 4, 8, 16, 24, 32, 40, 48, 80], );
    } }
    fn dirty_detail() -> RmBeamsErrorDetail {
        RmBeamsErrorDetail {
            code: -1,
            set: 31,
            expected: 99,
            found: 99,
            index: 99,
            expected_value: 99.0,
            found_value: 99.0,
            field: [1; 32],
            reason: [1; 128],
        }
    }
    fn detail_is(
        d: &RmBeamsErrorDetail,
        code: i32,
        field: &str,
        reason: &str,
        counts: Option<(u64, u64)>,
    ) {
        let mut want = RmBeamsErrorDetail {
            code,
            set: 0,
            expected: 0,
            found: 0,
            index: 0,
            expected_value: 0.0,
            found_value: 0.0,
            field: [0; 32],
            reason: [0; 128],
        };
        for (dst, src) in want.field.iter_mut().zip(field.bytes()) {
            *dst = c_char::from_ne_bytes([src]);
        }
        for (dst, src) in want.reason.iter_mut().zip(reason.bytes()) {
            *dst = c_char::from_ne_bytes([src]);
        }
        if let Some((expected, found)) = counts {
            want.set = 3;
            want.expected = expected;
            want.found = found;
        }
        same(d, &want);
    }
    // Given errors and reused detail, when called in either precision, then codes and outputs persist.
    scenarios! { caller_owned_details {
        macro_rules! precision { ($t:ty, $r:ident, $at:ident, $mm:ident, $lr:ident) => {{ let mut b = RmBeamsBeam::<$t> { kind: 99,
        args: [0.0, 2.0, 10.0, 0.0], }; let marker = RmBeamsReactions { force_a: 41.0, force_b: 42.0, moment_a: 43.0, moment_b: 44.0, };
        let mut out = marker; for (kind, field, reason) in [ (99, "kind", "is not a beam kind (0 to 16)"),
        (0, "span", "must be finite and greater than 0"), ] { b.kind = kind; let mut d = dirty_detail();
        ffi!(257, $r(&raw const b, &raw mut out, &raw mut d)); detail_is(&d, 257, field, reason, None); same(&out, &marker);
        ffi!(257, $r(&raw const b, &raw mut out, ptr::null_mut())); same(&out, &marker); } b.kind = 1; b.args = [4.0, 1.0, 3.0, 2.0];
        let marker = RmBeamsResponse { shear: 41.0, moment: 42.0, slope: 43.0, deflection: 44.0, }; let mut out = marker; let mut d = dirty_detail();
        ffi!( 513, $at(&raw const b, -1.0, 2.0, 3.0, &raw mut out, &raw mut d) ); detail_is(&d, 513, "x", "must be finite and inside the beam", None);
        same(&out, &marker); ffi!( 513, $at(&raw const b, -1.0, 2.0, 3.0, &raw mut out, ptr::null_mut()) ); same(&out, &marker);
        let axles: [$t; 3] = [8.0, 32.0, 32.0]; let spacings = [14.0]; let marker = RmBeamsMovingMoment { value: 41.0, section: 42.0, front: 43.0, };
        let mut out = marker; d = dirty_detail(); ffi!( 1026, $mm( 10.0, axles.as_ptr(), 3, spacings.as_ptr(), 1, &raw mut out, &raw mut d ) );
        detail_is(&d, 1026, "spacings", "", Some((2, 1))); same(&out, &marker); ffi!( 1026, $mm( 10.0, axles.as_ptr(), 3, spacings.as_ptr(), 1,
        &raw mut out, ptr::null_mut() ) ); same(&out, &marker); d = dirty_detail(); ffi!( 1540, $mm( 10.0, axles.as_ptr(), 3, spacings.as_ptr(), 1,
        ptr::null_mut(), &raw mut d ) ); detail_is(&d, 1540, "out", "the pointer is null", None); ffi!( 1540, $mm( 10.0, axles.as_ptr(), 3,
        spacings.as_ptr(), 1, ptr::null_mut(), ptr::null_mut() ) ); let loaded = RmBeamsLoadedBeam::<$t> { length: 4.0, supports: 0, loads: ptr::null(),
        count: 3, }; let mut out = RmBeamsReactions::default(); let marker = out; d = dirty_detail();
        ffi!(260, $lr(&raw const loaded, &raw mut out, &raw mut d)); detail_is(&d, 260, "loads", "the pointer is null", None); same(&out, &marker);
        ffi!(260, $lr(&raw const loaded, &raw mut out, ptr::null_mut())); same(&out, &marker); ffi!(0, $r(&raw const b, &raw mut out, &raw mut d));
        detail_is(&d, 0, "", "", None); }}; } precision!( f64, rm_beams_reactions, rm_beams_at, rm_beams_moving_max_moment, rm_beams_loaded_reactions );
        precision!( f32, rm_beams_reactions_f32, rm_beams_at_f32, rm_beams_moving_max_moment_f32, rm_beams_loaded_reactions_f32 );
    } }
    // Given core errors, when converted, then zero counts stay valid and no-value keeps its reason.
    scenarios! { core_fault_details {
        let inputs = [ "span", "axles", "axle_count", "spacings", "spacing_count", "out", ]; let e = Error::LengthMismatch { name: "spacings",
        expected: 2, found: 0, }; detail_is( &fault_of(&e, &inputs).detail(), 1026, "spacings", "", Some((2, 0)), ); let e = Error::NoValue {
        reason: "a result is not finite in the type", }; detail_is( &fault_of(&e, &inputs).detail(), 3, "", "a result is not finite in the type", None, );
    } }
    scenarios! {
        // Given long UTF-8 text, when converted, then truncation retains complete characters and zero tails.
        detail_utf8 { let field = "abcdefghijklmnopqrstuvwxyzabcdéé";
        let reason = "éééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééé";
        let fault = Fault { code: 1, field, reason, expected: None, found: None };
        let d = fault.detail(); detail_is(&d, 1, "abcdefghijklmnopqrstuvwxyzabcd", reason.get(..126).unwrap(), None);
        same(&[RM_BEAMS_DETAIL_EXPECTED, RM_BEAMS_DETAIL_FOUND, RM_BEAMS_DETAIL_INDEX,
        RM_BEAMS_DETAIL_EXPECTED_VALUE, RM_BEAMS_DETAIL_FOUND_VALUE], &[1, 2, 4, 8, 16]); }
    }
    // Given boundary-sized texts, when fault_of copies them, then UTF-8 and zero tails survive.
    #[test]
    fn detail_text_boundaries() {
        for field in [
            "abcdefghijklmnopqrstuvwxyzabcde",
            "abcdefghijklmnopqrstuvwxyzabcdef",
            "abcdefghijklmnopqrstuvwxyzabcdefghijklmn",
        ] {
            let e = Error::InvalidInput {
                name: field,
                reason: "",
            };
            let d = fault_of(&e, &[]).detail();
            detail_is(&d, 1, &field[..31], "", None);
            same(&text(d.field.as_ptr()).len(), &31);
        }
        let reason = concat!(
            "abcdefghijklmnopqrstuvwxyzabcdefghijklmnopqrstuvwxyz",
            "abcdefghijklmnopqrstuvwxyzabcdefghijklmnopqrstuvwxyzabcdefghijklmnopqrstuv",
            "é"
        );
        same(&reason.len(), &128);
        let e = Error::InvalidInput { name: "x", reason };
        let d = fault_of(&e, &["x"]).detail();
        detail_is(&d, 257, "x", &reason[..126], None);
        same(&text(d.reason.as_ptr()).len(), &126);
    }
    // Given a panic in invoke, when finish handles it, then detail reports the internal error.
    #[test]
    fn panic_detail() {
        let beam = 0;
        let mut out = 17;
        let mut d = dirty_detail();
        // SAFETY: beam and out are live, aligned, separate records.
        let result = unsafe {
            invoke(
                &raw const beam,
                &raw mut out,
                &["beam", "out"],
                |_| -> Result<i32, BoundaryError> { panic!("test panic") },
            )
        };
        status_is(5, finish(result, &raw mut d));
        detail_is(&d, 5, "", "the library had an internal error", None);
        same(&out, &17);
    }
    // Given four concurrent failures, when calls repeat, then each caller retains its own detail.
    #[test]
    fn four_thread_details() {
        std::thread::scope(|scope| {
            for worker in 0..4 {
                scope.spawn(move || {
                    let beam = RmBeamsBeam::<f64> {
                        kind: if worker == 0 { 99 } else { 0 },
                        args: [4.0, 1.0, 3.0, 0.0],
                    };
                    let axles = [8.0, 32.0, 32.0];
                    let spacings = [14.0];
                    let mut out = RmBeamsResponse::default();
                    let mut moving = RmBeamsMovingMoment::default();
                    let mut d = dirty_detail();
                    for _ in 0..20 {
                        match worker {
                            0 | 1 => {
                                ffi!(
                                    if worker == 0 { 257 } else { 513 },
                                    rm_beams_at(
                                        &raw const beam,
                                        -1.0,
                                        2.0,
                                        3.0,
                                        &raw mut out,
                                        &raw mut d
                                    )
                                );
                                if worker == 0 {
                                    detail_is(
                                        &d,
                                        257,
                                        "kind",
                                        "is not a beam kind (0 to 16)",
                                        None,
                                    );
                                } else {
                                    detail_is(
                                        &d,
                                        513,
                                        "x",
                                        "must be finite and inside the beam",
                                        None,
                                    );
                                }
                            }
                            2 => {
                                ffi!(
                                    1026,
                                    rm_beams_moving_max_moment(
                                        10.0,
                                        axles.as_ptr(),
                                        3,
                                        spacings.as_ptr(),
                                        1,
                                        &raw mut moving,
                                        &raw mut d
                                    )
                                );
                                detail_is(&d, 1026, "spacings", "", Some((2, 1)));
                            }
                            _ => {
                                ffi!(
                                    260,
                                    rm_beams_at(
                                        ptr::null(),
                                        1.0,
                                        2.0,
                                        3.0,
                                        &raw mut out,
                                        &raw mut d
                                    )
                                );
                                detail_is(&d, 260, "beam", "the pointer is null", None);
                            }
                        }
                        std::thread::yield_now();
                    }
                });
            }
        });
    }
    macro_rules! check {
        ($t:ty, $r:ident, $at:ident, $ext:ident; $($kind:literal => $b:expr, $ex:expr);* $(;)?) => {{
            $(let b = $b.unwrap();
            let input = RmBeamsBeam::<$t> { kind: $kind, args: [4.0, 1.0, 3.0, 2.0] };
            let mut r = RmBeamsReactions::default(); let mut a = RmBeamsResponse::default();
            let mut ex = RmBeamsExtremes::default();
            ffi!(0, $r(&raw const input, &raw mut r, ptr::null_mut())); ffi!(0, $at(&raw const input, 1.5, 2.0, 3.0, &raw mut a, ptr::null_mut()));
            ffi!(0, $ext(&raw const input, 2.0, 3.0, &raw mut ex, ptr::null_mut()));
            let want = b.reactions().unwrap(); let at = b.at(1.5, 2.0, 3.0).unwrap(); let ext = ($ex)(&b).unwrap();
            same(&[r.force_a, r.force_b, r.moment_a, r.moment_b].map(<$t>::to_bits),
                &[want.force_a, want.force_b, want.moment_a, want.moment_b].map(<$t>::to_bits));
            same(&[a.shear, a.moment, a.slope, a.deflection].map(<$t>::to_bits),
                &[at.shear, at.moment, at.slope, at.deflection].map(<$t>::to_bits));
            same(&[ex.moment_value, ex.moment_x, ex.deflection_value, ex.deflection_x].map(<$t>::to_bits),
                &[ext.moment.value, ext.moment.x, ext.deflection.value, ext.deflection.x].map(<$t>::to_bits));
            )*
        }};
    }
    macro_rules! engine_tests {
        ($test:ident, $t:ty, $r:ident, $at:ident, $ex:ident, $ia:ident, $ib:ident, $is:ident, $im:ident, $ma:ident, $mm:ident, $ce:ident, $ca:ident) => {
            mod $test { use super::*; scenarios! {
                // Given each support pair, when exported, then every result has the core bits.
                loaded_bits {
                    let loads = [ RmBeamsLoad::<$t> { kind: 0, args: [2.0, 10.0, 0.0, 0.0], }, RmBeamsLoad { kind: 1, args: [3.0, 4.0, 0.0, 0.0], }, RmBeamsLoad { kind: 2, args: [1.0, 5.0, 2.0, 3.0], }, ];
                    let core_loads = [ Load::Point { a: 2.0, p: 10.0 }, Load::Couple { a: 3.0, m: 4.0 }, Load::Distributed { a1: 1.0, a2: 5.0, w1: 2.0, w2: 3.0, }, ];
                    let mut input = RmBeamsLoadedBeam { length: 6.0, supports: 0, loads: loads.as_ptr(), count: 3, };
                    for (code, supports) in (0..4).zip([ Supports::SimpleSimple, Supports::FixedFree, Supports::FixedFixed, Supports::FixedSimple, ]) { input.supports = code; let b = LoadedBeam::new(6.0, supports, &core_loads).unwrap();
                    let mut r = RmBeamsReactions::default(); let mut a = RmBeamsResponse::default(); let mut ex = RmBeamsExtremes::default(); ffi!(0, $r(&raw const input, &raw mut r, ptr::null_mut()));
                    ffi!(0, $at(&raw const input, 2.5, 2.0, 3.0, &raw mut a, ptr::null_mut())); ffi!(0, $ex(&raw const input, 2.0, 3.0, &raw mut ex, ptr::null_mut())); let want = b.reactions().unwrap(); let at = b.at(2.5, 2.0, 3.0).unwrap();
                    let peak = search_extremes(&b, 2.0, 3.0, &[3.0]).unwrap(); same( &[r.force_a, r.force_b, r.moment_a, r.moment_b].map(<$t>::to_bits), &[want.force_a, want.force_b, want.moment_a, want.moment_b] .map(<$t>::to_bits), );
                    same( &[a.shear, a.moment, a.slope, a.deflection].map(<$t>::to_bits), &[at.shear, at.moment, at.slope, at.deflection].map(<$t>::to_bits), ); let peak = convert_extremes(peak);
                    same( &[ ex.moment_value, ex.moment_x, ex.deflection_value, ex.deflection_x, ] .map(<$t>::to_bits), &[ peak.moment_value, peak.moment_x, peak.deflection_value, peak.deflection_x, ] .map(<$t>::to_bits), ); }
                }
                // Given influence and moving inputs, when exported, then all fields retain their bits.
                influence_and_moving_bits {
                    let mut scalar = 0.0; macro_rules! influence { ($call:expr, $want:expr) => { ffi!(0, $call); same(&scalar.to_bits(), &$want.unwrap().to_bits()); };
                    } influence!( $ia(10.0, 2.5, &raw mut scalar, ptr::null_mut()), influence_reaction_a::<$t>(10.0, 2.5) ); influence!( $ib(10.0, 2.5, &raw mut scalar, ptr::null_mut()), influence_reaction_b::<$t>(10.0, 2.5) );
                    influence!( $is(10.0, 2.5, 4.0, &raw mut scalar, ptr::null_mut()), influence_shear::<$t>(10.0, 2.5, 4.0) ); influence!( $im(10.0, 2.5, 4.0, &raw mut scalar, ptr::null_mut()), influence_moment::<$t>(10.0, 2.5, 4.0) ); let axles: [$t;
                    3] = [8.0, 32.0, 32.0]; let spacings = [14.0, 14.0]; let mut m = RmBeamsMovingMoment::default(); ffi!( 0, $ma( 10.0, 2.5, axles.as_ptr(), 3, spacings.as_ptr(), 2, &raw mut m, ptr::null_mut() ) );
                    let want = moving_max_moment_at(10.0, 2.5, &axles, &spacings).unwrap(); same( &[m.value, m.section, m.front].map(<$t>::to_bits), &[want.value, want.section, want.front].map(<$t>::to_bits), );
                    ffi!( 0, $mm(10.0, axles.as_ptr(), 3, spacings.as_ptr(), 2, &raw mut m, ptr::null_mut()) ); let want = moving_max_moment(10.0, &axles, &spacings).unwrap();
                    same( &[m.value, m.section, m.front].map(<$t>::to_bits), &[want.value, want.section, want.front].map(<$t>::to_bits), );
                }
                // Given continuous beams, when exported, then one, two and five spans match the core.
                continuous_bits {
                    let spans = [ RmBeamsSpanLoad::<$t> { length: 4.0, w: 3.0, p: 0.0, a: 0.0, }, RmBeamsSpanLoad { length: 4.0, w: 3.0, p: 2.0, a: 1.0, }, ];
                    let core_spans = [ SpanLoad { length: 4.0, w: 3.0, p: 0.0, a: 0.0, }, SpanLoad { length: 4.0, w: 3.0, p: 2.0, a: 1.0, }, ]; let mut ends = [RmBeamsSpanEnds::default(); 2];
                    ffi!(0, $ce(spans.as_ptr(), 2, ends.as_mut_ptr(), ptr::null_mut()));
                    macro_rules! ends_bits { ($got:expr, $want:expr) => { for (got, want) in $got.iter().zip($want) { same( &[ got.moment_left, got.moment_right, got.shear_left, got.shear_right, ] .map(<$t>::to_bits), &[ want.moment_left, want.moment_right, want.shear_left, want.shear_right, ] .map(<$t>::to_bits), );
                    } }; } ends_bits!(ends, continuous_span_ends(&core_spans).unwrap()); let mut response = RmBeamsResponse::default(); ffi!( 0, $ca(spans.as_ptr(), 2, 1, 1.5, 2.0, 3.0, &raw mut response, ptr::null_mut()) );
                    let want = continuous_at(&core_spans, 1, 1.5, 2.0, 3.0).unwrap();
                    same( &[ response.shear, response.moment, response.slope, response.deflection, ] .map(<$t>::to_bits), &[want.shear, want.moment, want.slope, want.deflection].map(<$t>::to_bits), ); let repeated = [spans[0]; 5];
                    let mut repeated_out = [RmBeamsSpanEnds::default(); 5]; ffi!(0, $ce(repeated.as_ptr(), 5, repeated_out.as_mut_ptr(), ptr::null_mut())); ends_bits!( repeated_out, continuous_span_ends(&[core_spans[0]; 5]).unwrap() );
                    ffi!(0, $ce(spans.as_ptr(), 1, repeated_out.as_mut_ptr(), ptr::null_mut())); ends_bits!( &repeated_out[..1], continuous_span_ends(&[core_spans[0]]).unwrap() );
                }
                // Given null and oversized arrays, when called, then pointers are rejected before access and outputs survive.
                pointer_rules {
                    let mut r = RmBeamsReactions::<$t> { force_a: 41.0, force_b: 42.0, moment_a: 43.0, moment_b: 44.0 }; let marker = r;
                    let mut input = RmBeamsLoadedBeam { length: 6.0, supports: 0, loads: ptr::null(), count: 1 };
                    ffi!(260, $r(&raw const input, &raw mut r, ptr::null_mut()));  same(&r, &marker);
                    ffi!(260, $r(ptr::null(), &raw mut r, ptr::null_mut()));
                    let load = RmBeamsLoad::default(); input.loads = &raw const load; input.count = usize::MAX;
                    ffi!(257, $r(&raw const input, &raw mut r, ptr::null_mut()));  same(&r, &marker);
                    input.loads = ptr::null(); input.count = 0; ffi!(0, $r(&raw const input, &raw mut r, ptr::null_mut())); same(&r, &RmBeamsReactions::default());
                    let one: $t = 1.0; let mut m = RmBeamsMovingMoment { value: 41.0, section: 42.0, front: 43.0 }; let marker = m;
                    ffi!(513, $mm(10.0, &raw const one, usize::MAX, ptr::null(), 0, &raw mut m, ptr::null_mut()));
                    ffi!(1028, $mm(10.0, &raw const one, 1, ptr::null(), 1, &raw mut m, ptr::null_mut()));
                    ffi!(1025, $mm(10.0, &raw const one, 1, &raw const one, usize::MAX, &raw mut m, ptr::null_mut()));  same(&m, &marker);
                    let span = RmBeamsSpanLoad::<$t> { length: 4.0, w: 3.0, p: 0.0, a: 0.0 }; let mut out = RmBeamsSpanEnds { moment_left: 41.0, moment_right: 42.0, shear_left: 43.0, shear_right: 44.0 }; let marker = out;
                    ffi!(260, $ce(ptr::null(), 1, &raw mut out, ptr::null_mut()));
                    ffi!(257, $ce(&raw const span, usize::MAX, &raw mut out, ptr::null_mut()));  same(&out, &marker);
                    ffi!(772, $ce(&raw const span, 1, ptr::null_mut(), ptr::null_mut()));
                    let many = [span; 17]; let mut response = RmBeamsResponse { shear: 41.0, moment: 42.0, slope: 43.0, deflection: 44.0 }; let marker = response;
                    ffi!(257, $ca(many.as_ptr(), 17, 0, 1.0, 2.0, 3.0, &raw mut response, ptr::null_mut()));  same(&response, &marker);
                    ffi!(257, $ca(ptr::null(), 0, 0, 1.0, 2.0, 3.0, &raw mut response, ptr::null_mut()));  same(&response, &marker);
                }
                // Given invalid records and counts, when called, then codes match and outputs survive.
                errors {
                    let axles: [$t; 3] = [8.0, 32.0, 32.0]; let spacings = [14.0, 14.0]; let mut m = RmBeamsMovingMoment::<$t> { value: 42.0, section: 43.0, front: 44.0 };
                    let mut input = RmBeamsLoadedBeam::<$t> { length: 6.0, supports: 0, loads: ptr::null(), count: 3 }; let spans = [RmBeamsSpanLoad::<$t> { length: 4.0, w: 3.0, p: 0.0, a: 0.0 }];                let marker = m;
                    ffi!(1026, $mm(10.0, axles.as_ptr(), 3, spacings.as_ptr(), 1, &raw mut m, ptr::null_mut()));
                    ffi!(516, $mm(10.0, ptr::null(), 1, ptr::null(), 0, &raw mut m, ptr::null_mut()));  ffi!(1540, $mm( 10.0, axles.as_ptr(), 3, spacings.as_ptr(), 2, ptr::null_mut(), ptr::null_mut()) );
                    same(&m, &marker); let mut r = RmBeamsReactions::default(); let saved = r; input.supports = 4; input.loads = ptr::null(); ffi!(257, $r(&raw const input, &raw mut r, ptr::null_mut()));
                    same(&r, &saved); let bad = RmBeamsLoad { kind: 3, args: [0.0; 4], }; input.supports = 0; input.loads = &raw const bad; input.count = 1; ffi!(257, $r(&raw const input, &raw mut r, ptr::null_mut()));
                     same(&r, &saved); let many = [spans[0]; 17]; let mut output = [RmBeamsSpanEnds { moment_left: 41.0, moment_right: 42.0, shear_left: 43.0, shear_right: 44.0 }; 17]; let saved = output; ffi!(257, $ce(many.as_ptr(), 17, output.as_mut_ptr(), ptr::null_mut()));
                     same(&output, &saved); ffi!(257, $ce(ptr::null(), 0, output.as_mut_ptr(), ptr::null_mut()));
                    same(&output, &saved);
                }
            } }
        };
    }
    engine_tests!(
        engine_f64,
        f64,
        rm_beams_loaded_reactions,
        rm_beams_loaded_at,
        rm_beams_loaded_extremes,
        rm_beams_influence_reaction_a,
        rm_beams_influence_reaction_b,
        rm_beams_influence_shear,
        rm_beams_influence_moment,
        rm_beams_moving_max_moment_at,
        rm_beams_moving_max_moment,
        rm_beams_continuous_span_ends,
        rm_beams_continuous_at
    );
    engine_tests!(
        engine_f32,
        f32,
        rm_beams_loaded_reactions_f32,
        rm_beams_loaded_at_f32,
        rm_beams_loaded_extremes_f32,
        rm_beams_influence_reaction_a_f32,
        rm_beams_influence_reaction_b_f32,
        rm_beams_influence_shear_f32,
        rm_beams_influence_moment_f32,
        rm_beams_moving_max_moment_at_f32,
        rm_beams_moving_max_moment_f32,
        rm_beams_continuous_span_ends_f32,
        rm_beams_continuous_at_f32
    );
    #[test]
    fn engine_layout() {
        same(
            &(
                size_of::<RmBeamsLoad<f64>>(),
                offset_of!(RmBeamsLoad<f64>, args),
            ),
            &(align_of::<f64>() + 32, align_of::<f64>()),
        );
        same(&size_of::<RmBeamsSpanLoad<f32>>(), &16);
    }
    scenarios! {
    // Given failures in either precision, when called, then exact codes preserve every output field.
        stateless_codes { macro_rules! precision { ($t:ty, $r:ident, $at:ident, $mm:ident) => {{ let mut beam = RmBeamsBeam::<$t> { kind: 99,
        args: [4.0, 1.0, 3.0, 0.0], }; let mut r = RmBeamsReactions { force_a: 41.0, force_b: 42.0, moment_a: 43.0, moment_b: 44.0, }; let marker = r;
        ffi!(257, $r(&raw const beam, &raw mut r, ptr::null_mut())); same(&r, &marker); ffi!(260, $r(ptr::null(), &raw mut r, ptr::null_mut())); same(&r, &marker);
        ffi!(516, $r(&raw const beam, ptr::null_mut(), ptr::null_mut())); beam.kind = 0; let mut a = RmBeamsResponse { shear: 41.0, moment: 42.0, slope: 43.0,
        deflection: 44.0, }; let marker = a; ffi!(513, $at(&raw const beam, -1.0, 2.0, 3.0, &raw mut a, ptr::null_mut())); same(&a, &marker);
        let axles: [$t; 3] = [8.0, 32.0, 32.0]; let spacings = [14.0]; let mut m = RmBeamsMovingMoment { value: 41.0, section: 42.0, front: 43.0, };
        let marker = m; ffi!( 1026, $mm(10.0, axles.as_ptr(), 3, spacings.as_ptr(), 1, &raw mut m, ptr::null_mut()) ); same(&m, &marker); ffi!( 1540, $mm( 10.0,
        axles.as_ptr(), 3, spacings.as_ptr(), 1, ptr::null_mut(), ptr::null_mut() ) ); }}; } precision!( f64, rm_beams_reactions, rm_beams_at, rm_beams_moving_max_moment );
        precision!( f32, rm_beams_reactions_f32, rm_beams_at_f32, rm_beams_moving_max_moment_f32 ); same(&rm_beams_error_kind(513), &1);
        for (kind, name) in (0..=6).zip([ "ok", "invalid_input", "length_mismatch", "no_value", "null_pointer", "panic", "unknown_error", ]) {
        same(&text(rm_beams_error_kind_name(kind)), &name.to_owned()); same( &text(rm_beams_error_kind_name(kind + 256)), &name.to_owned(), ); }
        same(&text(rm_beams_error_kind_name(99)), &"unknown".to_owned()); }
        // Given a panic, when caught at the boundary, then its code has no position and output survives.
        panic_code { let beam = 1; let mut out = 42; let mut d = dirty_detail();
        ffi!(5, finish(invoke(&raw const beam, &raw mut out, &["beam", "out"], |_| panic!("boundary test")), &raw mut d));
        detail_is(&d, 5, "", "the library had an internal error", None); same(&out, &42);
        ffi!(5, finish(invoke(&raw const beam, &raw mut out, &["beam", "out"], |_| panic!("boundary test")), ptr::null_mut())); same(&out, &42); }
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
        // Given invalid inputs, when called, then error codes identify arguments and outputs are untouched.
        errors_and_search { let mut b = RmBeamsBeam { kind: 17, args: [4.0, 1.0, 3.0, 2.0], }; let marker = RmBeamsReactions { force_a: 9.0, force_b: 8.0,
        moment_a: 7.0, moment_b: 6.0, }; let mut out = marker;
        ffi!(257, rm_beams_reactions(&raw const b, &raw mut out, ptr::null_mut()));
        b.kind = 0; b.args[0] = 0.0; ffi!(257, rm_beams_reactions(&raw const b, &raw mut out, ptr::null_mut()));
        ffi!(260, rm_beams_reactions(ptr::null(), &raw mut out, ptr::null_mut()));
        ffi!(516, rm_beams_reactions(&raw const b, ptr::null_mut(), ptr::null_mut()));
        same(&out, &marker); let huge = RmBeamsBeam { kind: 1, args: [1e30_f32, 1e30, 0.0, 0.0], }; let mut r = RmBeamsReactions { force_a: 9.0_f32, force_b: 8.0, moment_a: 7.0, moment_b: 6.0 }; let saved_r = r;
        ffi!(3, rm_beams_reactions_f32(&raw const huge, &raw mut r, ptr::null_mut()));  same(&r, &saved_r);
        let uniform = RmBeamsBeam { kind: 1, args: [6.0, 10.0, 0.0, 0.0] }; let mut ex = RmBeamsExtremes::default();
        ffi!(0, rm_beams_search_extremes(&raw const uniform, 2.0, 3.0, ptr::null(), 0, &raw mut ex, ptr::null_mut()));
        let want = search_extremes(&SimpleUniform::new(6.0, 10.0).unwrap(), 2.0, 3.0, &[]).unwrap(); same( &[ ex.moment_value, ex.moment_x, ex.deflection_value,
        ex.deflection_x ] .map(f64::to_bits), &[ want.moment.value, want.moment.x, want.deflection.value, want.deflection.x ] .map(f64::to_bits) );
        let saved = ex; ffi!(1028, rm_beams_search_extremes(&raw const uniform, 2.0, 3.0, ptr::null(), 1, &raw mut ex, ptr::null_mut()));
        ffi!(1025, rm_beams_search_extremes(&raw const uniform, 2.0, 3.0, &1.0, usize::MAX, &raw mut ex, ptr::null_mut())); same(&ex, &saved); }
        // Given metadata and ABI records, when inspected, then names, sizes and offsets match.
        metadata_and_layout { for (status, name) in (0..).zip([ "ok", "invalid_input", "length_mismatch", "no_value", "null_pointer", "panic", "unknown_error", ])
        { same(text(rm_beams_status_name(status)).as_str(), name); } same(text(rm_beams_status_name(99)).as_str(), "unknown");
        let source = include_str!("../../tests/fixtures.rs"); for (kind, name) in (0..17).zip(source .split("const FUNCTIONS") .nth(1) .unwrap() .split('"') .skip(1)
        .step_by(2)) { same(text(rm_beams_kind_name(kind)).as_str(), name); } assert!(rm_beams_kind_name(17).is_null());
        same(text(rm_beams_version()).as_str(), ricemath_beams::VERSION); same( &( size_of::<RmBeamsBeam<f64>>(), offset_of!(RmBeamsBeam<f64>, args) ), &(align_of::<f64>() + 32, align_of::<f64>())
        ); same( &( size_of::<RmBeamsBeam<f32>>(), offset_of!(RmBeamsBeam<f32>, args) ), &(20, 4) ); }
    }
}

/// Numbers with an uncertainty: the optional header `ricemath_beams_uncertain.h`.
pub mod uncertain;

mod number_forms;
pub use number_forms::RmRatio;
use number_forms::{integer_real, ratio_real};
mod number_forms_generated;
pub use number_forms_generated::*;
