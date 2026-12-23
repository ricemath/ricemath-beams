//! C boundary for numbers with an uncertainty (header `ricemath_beams_uncertain.h`).
//! The plain exports are not changed. Layouts here are frozen.
use super::{
    Fault, KIND_ARGS, RM_BEAMS_NON_FINITE, RM_BEAMS_UNAVAILABLE, RmBeamsErrorDetail, error_code,
    fault_of, finish,
};
use core::panic::AssertUnwindSafe;
use ricemath_beams::influence::{
    influence_deflection_propagate, influence_moment_propagate, influence_reaction_a_propagate,
    influence_reaction_b_propagate, influence_shear_propagate, influence_slope_propagate,
};
use ricemath_beams::uncertain::{Unavailable, Uncertain, UncertainError, Warning};
use ricemath_beams::{
    CantileverEndCouple, CantileverPoint, CantileverTriangular, CantileverUniform, Error,
    FixedUniform, Float, ProppedUniform, SimpleEndMoments, SimplePoint, SimpleTriangular,
    SimpleUniform,
};
use std::panic::catch_unwind;

/// Note kind: the result is valid, an input or corner is near a limit.
pub const RM_NOTE_NEAR_LIMIT: i32 = 1;
/// Note kind: the output is unavailable (value and `std_dev` are NaN).
pub const RM_NOTE_UNAVAILABLE: i32 = 2;

record!([Default] RmMeasured<T> { value: T, std_dev: T });
record!([Default] RmMeasuredOut<T> { value: T, std_dev: T, note: i32 });
record!([Default] RmBeamsBeamU<T> { kind: u32, args: [RmMeasured<T>; 4] });
record!([Default] RmBeamsUReactions<T> { force_a: RmMeasuredOut<T>, force_b: RmMeasuredOut<T>, moment_a: RmMeasuredOut<T>, moment_b: RmMeasuredOut<T> });
record!([Default] RmBeamsUResponse<T> { shear: RmMeasuredOut<T>, moment: RmMeasuredOut<T>, slope: RmMeasuredOut<T>, deflection: RmMeasuredOut<T> });
record!([Default] RmBeamsUExtremes<T> { moment_value: RmMeasuredOut<T>, moment_x: RmMeasuredOut<T>, deflection_value: RmMeasuredOut<T>, deflection_x: RmMeasuredOut<T> });

/// Return a static text for a note (0 nothing to report, 1 near_limit, 2 unavailable).
#[unsafe(no_mangle)]
pub extern "C" fn rm_beams_note_text(note: i32) -> *const core::ffi::c_char {
    match note & 255 {
        0 => c"nothing to report",
        1 => c"near_limit: nominal value plus or minus 2 standard deviations of the named input reaches a limit or a corner; the result is valid",
        2 => c"unavailable: the output has a jump within 2 standard deviations of the named input; value and std_dev are NaN",
        _ => c"unknown note",
    }
    .as_ptr()
}

struct Item<T> {
    value: T,
    std: T,
    note: i32,
    grad: Vec<T>,
}

fn position_note(kind: i32, position: Option<usize>) -> i32 {
    kind + 256 * i32::try_from(position.unwrap_or(0) + 1).unwrap_or(1)
}
fn warning_note(w: Option<Warning>, names: &[&str]) -> i32 {
    w.map_or(0, |w| {
        position_note(RM_NOTE_NEAR_LIMIT, names.iter().position(|n| w.contains(n)))
    })
}
fn item<T: Float, const N: usize>(
    r: &Result<Uncertain<T, N>, Unavailable>,
    names: &[&str],
) -> Item<T> {
    match r {
        Ok(u) => Item {
            value: u.value,
            std: u.std_dev,
            note: warning_note(u.warning, names),
            grad: u.gradient.to_vec(),
        },
        Err(Unavailable::Jump { input }) => Item {
            value: T::from_f64(f64::NAN),
            std: T::from_f64(f64::NAN),
            note: position_note(RM_NOTE_UNAVAILABLE, names.iter().position(|n| n == input)),
            grad: vec![T::from_f64(f64::NAN); N],
        },
    }
}
fn checked<T: Float>(items: Vec<Item<T>>) -> Result<Vec<Item<T>>, UncertainError> {
    if items.iter().all(|i| i.note & 255 == RM_NOTE_UNAVAILABLE) {
        return Err(UncertainError::Jump { input: "input" });
    }
    Ok(items)
}

fn names_of(kind: u32) -> Result<&'static [&'static str], UncertainError> {
    Ok(match kind {
        0 => &["span", "a", "p"],
        1 | 3 | 12 | 14 => &["span", "w"],
        5 => &["span", "ma", "mb"],
        6 => &["length", "a", "p"],
        7 | 10 => &["length", "w"],
        8 => &["length", "m"],
        _ => {
            return Err(UncertainError::InvalidInput {
                name: "kind",
                reason: "has no uncertain form",
            });
        }
    })
}
fn names_with(kind: u32, extra: &[&'static str]) -> Result<Vec<&'static str>, UncertainError> {
    let mut v = names_of(kind)?.to_vec();
    v.extend_from_slice(extra);
    Ok(v)
}

fn arr<T: Float, const N: usize>(s: &[T]) -> [T; N] {
    core::array::from_fn(|i| s.get(i).copied().unwrap_or(T::ZERO))
}
fn corr_arr<T: Float, const N: usize>(c: Option<&[T]>) -> Option<[[T; N]; N]> {
    c.map(|c| {
        core::array::from_fn(|i| {
            core::array::from_fn(|j| c.get(i * N + j).copied().unwrap_or(T::ZERO))
        })
    })
}
type Propagate<T, const N: usize, R> =
    fn([T; N], [T; N], Option<[[T; N]; N]>) -> Result<R, UncertainError>;
fn run<T: Float, const N: usize, R>(
    v: &[T],
    s: &[T],
    c: Option<&[T]>,
    f: Propagate<T, N, R>,
) -> Result<R, UncertainError> {
    f(arr(v), arr(s), corr_arr(c))
}

macro_rules! by_kind {
    ($kind:expr, $v:expr, $s:expr, $c:expr, $m:ident, $conv:ident, $names:expr, $np:literal, $ns:literal, $five:expr) => {{
        let names = $names;
        macro_rules! arm {
            ($ty:ident, $n:literal) => {
                run::<T, $n, _>($v, $s, $c, $ty::<T>::$m).map(|r| $conv(&r, &names))
            };
        }
        match $kind {
            0 => arm!(SimplePoint, $np),
            6 => arm!(CantileverPoint, $np),
            1 => arm!(SimpleUniform, $ns),
            3 => arm!(SimpleTriangular, $ns),
            7 => arm!(CantileverUniform, $ns),
            8 => arm!(CantileverEndCouple, $ns),
            10 => arm!(CantileverTriangular, $ns),
            12 => arm!(FixedUniform, $ns),
            14 => arm!(ProppedUniform, $ns),
            5 => $five,
            _ => Err(UncertainError::InvalidInput {
                name: "kind",
                reason: "has no uncertain form",
            }),
        }
        .and_then(checked)
    }};
}

type Items<T> = Result<Vec<Item<T>>, UncertainError>;
fn reactions_items<T: Float>(kind: u32, v: &[T], s: &[T], c: Option<&[T]>) -> Items<T> {
    fn conv<T: Float, const N: usize>(
        r: &ricemath_beams::uncertain::UncertainReactions<T, N>,
        names: &[&str],
    ) -> Vec<Item<T>> {
        vec![
            item(&r.force_a, names),
            item(&r.force_b, names),
            item(&r.moment_a, names),
            item(&r.moment_b, names),
        ]
    }
    let names = names_with(kind, &[])?;
    by_kind!(
        kind,
        v,
        s,
        c,
        reactions_propagate,
        conv,
        names,
        3,
        2,
        arm!(SimpleEndMoments, 3)
    )
}
fn at_items<T: Float>(kind: u32, v: &[T], s: &[T], c: Option<&[T]>) -> Items<T> {
    fn conv<T: Float, const N: usize>(
        r: &ricemath_beams::uncertain::UncertainResponse<T, N>,
        names: &[&str],
    ) -> Vec<Item<T>> {
        vec![
            item(&r.shear, names),
            item(&r.moment, names),
            item(&r.slope, names),
            item(&r.deflection, names),
        ]
    }
    let names = names_with(kind, &["x", "e", "i"])?;
    by_kind!(
        kind,
        v,
        s,
        c,
        at_propagate,
        conv,
        names,
        6,
        5,
        arm!(SimpleEndMoments, 6)
    )
}
fn extremes_items<T: Float>(kind: u32, v: &[T], s: &[T], c: Option<&[T]>) -> Items<T> {
    fn conv<T: Float, const N: usize>(
        r: &ricemath_beams::uncertain::UncertainExtremes<T, N>,
        names: &[&str],
    ) -> Vec<Item<T>> {
        vec![
            item(&r.moment.value, names),
            item(&r.moment.x, names),
            item(&r.deflection.value, names),
            item(&r.deflection.x, names),
        ]
    }
    if kind == 5 {
        return Err(UncertainError::InvalidInput {
            name: "kind",
            reason: "has no uncertain extremes",
        });
    }
    let names = names_with(kind, &["e", "i"])?;
    by_kind!(
        kind,
        v,
        s,
        c,
        extremes_propagate,
        conv,
        names,
        5,
        4,
        Err(UncertainError::InvalidInput {
            name: "kind",
            reason: "has no uncertain extremes"
        })
    )
}

fn count_of(kind: u32, extra: usize) -> Result<usize, UncertainError> {
    names_of(kind)?;
    KIND_ARGS
        .get(kind as usize)
        .map(|n| n + extra)
        .ok_or(UncertainError::InvalidInput {
            name: "kind",
            reason: "is not a beam kind (0 to 16)",
        })
}

fn fault_u(e: &UncertainError, args: &[&str]) -> Fault {
    match e {
        UncertainError::InvalidInput { name, reason } => {
            let mut f = fault_of(&Error::InvalidInput { name, reason }, args);
            if *name == "std_dev" {
                f.code = error_code(1, Some("std_dev"), args);
            }
            f
        }
        UncertainError::Nominal(e) => fault_of(e, args),
        UncertainError::Correlation { reason } => Fault {
            code: error_code(1, Some("corr"), args),
            field: "corr",
            reason,
            expected: None,
            found: None,
        },
        UncertainError::Jump { input } => Fault {
            code: RM_BEAMS_UNAVAILABLE,
            field: input,
            reason: "every output is unavailable: a jump is within 2 standard deviations",
            expected: None,
            found: None,
        },
        _ => Fault {
            code: RM_BEAMS_NON_FINITE,
            field: "",
            reason: "a propagated value or derivative is not finite",
            expected: None,
            found: None,
        },
    }
}
fn null_fault(name: &'static str, args: &[&str]) -> Fault {
    Fault {
        code: error_code(4, Some(name), args),
        field: name,
        reason: "the pointer is null",
        expected: None,
        found: None,
    }
}
fn panic_fault() -> Fault {
    Fault {
        code: 5,
        field: "",
        reason: "the library had an internal error",
        expected: None,
        found: None,
    }
}

/// Pointers of a `_propagate` call.
struct Ptrs<T> {
    value: *const T,
    std_dev: *const T,
    corr: *const T,
    out_value: *mut T,
    out_std_dev: *mut T,
    out_note: *mut i32,
    out_grad: *mut T,
}
const PROPAGATE_ARGS: [&str; 7] = [
    "value",
    "std_dev",
    "corr",
    "out_value",
    "out_std_dev",
    "out_note",
    "out_grad",
];
fn propagate_args(lead: &[&'static str]) -> Vec<&'static str> {
    let mut v = lead.to_vec();
    v.extend_from_slice(&PROPAGATE_ARGS);
    v
}
// SAFETY contract: callers pass pointers valid for n inputs and for the outputs; see the header.
unsafe fn read<'a, T>(p: *const T, n: usize) -> &'a [T] {
    // SAFETY: the export contract requires n readable items; null was checked by the caller.
    unsafe { core::slice::from_raw_parts(p, n) }
}
unsafe fn put<T>(p: *mut T, i: usize, v: T) {
    // SAFETY: the export contract requires writable outputs for every output item.
    unsafe { p.add(i).write(v) }
}
/// Evaluate, then write all outputs only on success.
unsafe fn propagate<T: Float>(
    p: &Ptrs<T>,
    n: Result<usize, UncertainError>,
    args: &[&str],
    eval: impl FnOnce(&[T], &[T], Option<&[T]>) -> Items<T>,
) -> Result<(), Fault> {
    let checks: [(&'static str, bool); 5] = [
        ("value", p.value.is_null()),
        ("std_dev", p.std_dev.is_null()),
        ("out_value", p.out_value.is_null()),
        ("out_std_dev", p.out_std_dev.is_null()),
        ("out_note", p.out_note.is_null()),
    ];
    if let Some((name, _)) = checks.iter().find(|c| c.1) {
        return Err(null_fault(name, args));
    }
    let n = n.map_err(|e| fault_u(&e, args))?;
    let run = || {
        // SAFETY: nonnull value and std_dev hold n items (export contract).
        let v = unsafe { read(p.value, n) };
        // SAFETY: as above for std_dev.
        let s = unsafe { read(p.std_dev, n) };
        let c = if p.corr.is_null() {
            None
        } else {
            // SAFETY: nonnull corr holds n * n items (export contract).
            Some(unsafe { read(p.corr, n * n) })
        };
        eval(v, s, c).map(|items| (items, s.to_vec()))
    };
    let (items, s) = catch_unwind(AssertUnwindSafe(run))
        .map_err(|_| panic_fault())?
        .map_err(|e| fault_u(&e, args))?;
    for (k, it) in items.iter().enumerate() {
        // SAFETY: the export contract gives room for every output item.
        unsafe {
            put(p.out_value, k, it.value);
        }
        // SAFETY: as above.
        unsafe {
            put(p.out_std_dev, k, it.std);
        }
        // SAFETY: as above.
        unsafe {
            put(p.out_note, k, it.note);
        }
        if !p.out_grad.is_null() {
            for j in 0..n {
                let exact = s.get(j).is_none_or(|u| *u == T::ZERO);
                let g = if exact {
                    T::ZERO
                } else {
                    it.grad.get(j).copied().unwrap_or(T::ZERO)
                };
                // SAFETY: out_grad holds outputs x n items (export contract).
                unsafe {
                    put(p.out_grad, k * n + j, g);
                }
            }
        }
    }
    Ok(())
}

fn out_of<T: Float>(i: &Item<T>) -> RmMeasuredOut<T> {
    RmMeasuredOut {
        value: i.value,
        std_dev: i.std,
        note: i.note,
    }
}
fn check_std<T: Float>(arg: &'static str, m: &RmMeasured<T>, args: &[&str]) -> Result<(), Fault> {
    if m.std_dev.is_finite() && m.std_dev >= T::ZERO {
        return Ok(());
    }
    Err(Fault {
        code: error_code(1, Some(arg), args),
        field: "std_dev",
        reason: "std_dev must be finite and not negative",
        expected: None,
        found: None,
    })
}
fn split<T: Float>(m: &[RmMeasured<T>]) -> (Vec<T>, Vec<T>) {
    (
        m.iter().map(|m| m.value).collect(),
        m.iter().map(|m| m.std_dev).collect(),
    )
}
/// Shared body of the measured forms: checks, evaluates, and returns the items.
unsafe fn measured_beam<T: Float>(
    beam: *const RmBeamsBeamU<T>,
    out_null: bool,
    extra: &[(&'static str, RmMeasured<T>)],
    args: &[&str],
    eval: fn(u32, &[T], &[T], Option<&[T]>) -> Items<T>,
) -> Result<Vec<Item<T>>, Fault> {
    if beam.is_null() {
        return Err(null_fault("beam", args));
    }
    if out_null {
        return Err(null_fault("out", args));
    }
    let run = || {
        // SAFETY: the export contract requires a readable beam; null was checked above.
        let b = unsafe { &*beam };
        let n = count_of(b.kind, 0).map_err(|e| fault_u(&e, args))?;
        let mut m: Vec<RmMeasured<T>> = b.args.iter().copied().take(n).collect();
        for x in &m {
            check_std("beam", x, args)?;
        }
        for (name, x) in extra {
            check_std(name, x, args)?;
            m.push(*x);
        }
        let (v, s) = split(&m);
        eval(b.kind, &v, &s, None).map_err(|e| fault_u(&e, args))
    };
    catch_unwind(AssertUnwindSafe(run)).unwrap_or(Err(panic_fault()))
}

macro_rules! beam_exports {
    ($t:ty, $sfx:literal; $r:ident, $at:ident, $ex:ident, $rp:ident, $atp:ident, $exp:ident) => {
        /// Reactions with measured constructor arguments.
        /// # Safety
        /// `beam` and `out` are null or valid; `detail` is null or valid and separate.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $r(
            beam: *const RmBeamsBeamU<$t>,
            out: *mut RmBeamsUReactions<$t>,
            detail: *mut RmBeamsErrorDetail,
        ) -> i32 {
            let args = ["beam", "out"];
            // SAFETY: the export contract.
            let r =
                unsafe { measured_beam(beam, out.is_null(), &[], &args, reactions_items::<$t>) };
            finish(r.map(|i| write_reactions(out, &i)), detail)
        }
        /// Section response with measured arguments.
        /// # Safety
        /// As for the reactions function.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $at(
            beam: *const RmBeamsBeamU<$t>,
            x: RmMeasured<$t>,
            e: RmMeasured<$t>,
            i: RmMeasured<$t>,
            out: *mut RmBeamsUResponse<$t>,
            detail: *mut RmBeamsErrorDetail,
        ) -> i32 {
            let args = ["beam", "x", "e", "i", "out"];
            // SAFETY: the export contract.
            let r = unsafe {
                measured_beam(
                    beam,
                    out.is_null(),
                    &[("x", x), ("e", e), ("i", i)],
                    &args,
                    at_items::<$t>,
                )
            };
            finish(r.map(|it| write_response(out, &it)), detail)
        }
        /// Extremes with measured e and i.
        /// # Safety
        /// As for the reactions function.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $ex(
            beam: *const RmBeamsBeamU<$t>,
            e: RmMeasured<$t>,
            i: RmMeasured<$t>,
            out: *mut RmBeamsUExtremes<$t>,
            detail: *mut RmBeamsErrorDetail,
        ) -> i32 {
            let args = ["beam", "e", "i", "out"];
            // SAFETY: the export contract.
            let r = unsafe {
                measured_beam(
                    beam,
                    out.is_null(),
                    &[("e", e), ("i", i)],
                    &args,
                    extremes_items::<$t>,
                )
            };
            finish(r.map(|it| write_extremes(out, &it)), detail)
        }
        beam_propagate!($t, $rp, reactions_items, 0, 4);
        beam_propagate!($t, $atp, at_items, 3, 4);
        beam_propagate!($t, $exp, extremes_items, 2, 4);
    };
}
macro_rules! beam_propagate {
    ($t:ty, $name:ident, $items:ident, $extra:literal, $outs:literal) => {
        /// Lower-level form: arrays of values and standard deviations, optional correlation.
        /// # Safety
        /// Arrays hold the constructor arguments (and x, e, i, or e, i) of the kind; outputs hold the output count.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            kind: u32,
            value: *const $t,
            std_dev: *const $t,
            corr: *const $t,
            out_value: *mut $t,
            out_std_dev: *mut $t,
            out_note: *mut i32,
            out_grad: *mut $t,
            detail: *mut RmBeamsErrorDetail,
        ) -> i32 {
            let args = propagate_args(&["kind"]);
            let p = Ptrs {
                value,
                std_dev,
                corr,
                out_value,
                out_std_dev,
                out_note,
                out_grad,
            };
            // SAFETY: the export contract.
            let r = unsafe {
                propagate(&p, count_of(kind, $extra), &args, |v, s, c| {
                    $items(kind, v, s, c)
                })
            };
            finish(r, detail)
        }
    };
}
fn write_reactions<T: Float>(out: *mut RmBeamsUReactions<T>, i: &[Item<T>]) {
    if let [a, b, c, d] = i {
        let r = RmBeamsUReactions {
            force_a: out_of(a),
            force_b: out_of(b),
            moment_a: out_of(c),
            moment_b: out_of(d),
        };
        // SAFETY: out is nonnull and writable (export contract, checked before evaluation).
        unsafe { out.write(r) }
    }
}
fn write_response<T: Float>(out: *mut RmBeamsUResponse<T>, i: &[Item<T>]) {
    if let [a, b, c, d] = i {
        let r = RmBeamsUResponse {
            shear: out_of(a),
            moment: out_of(b),
            slope: out_of(c),
            deflection: out_of(d),
        };
        // SAFETY: out is nonnull and writable (export contract, checked before evaluation).
        unsafe { out.write(r) }
    }
}
fn write_extremes<T: Float>(out: *mut RmBeamsUExtremes<T>, i: &[Item<T>]) {
    if let [a, b, c, d] = i {
        let r = RmBeamsUExtremes {
            moment_value: out_of(a),
            moment_x: out_of(b),
            deflection_value: out_of(c),
            deflection_x: out_of(d),
        };
        // SAFETY: out is nonnull and writable (export contract, checked before evaluation).
        unsafe { out.write(r) }
    }
}
beam_exports!(f64, ""; rm_beams_reactions_u, rm_beams_at_u, rm_beams_extremes_u, rm_beams_reactions_propagate, rm_beams_at_propagate, rm_beams_extremes_propagate);
beam_exports!(f32, "_f32"; rm_beams_reactions_f32_u, rm_beams_at_f32_u, rm_beams_extremes_f32_u, rm_beams_reactions_f32_propagate, rm_beams_at_f32_propagate, rm_beams_extremes_f32_propagate);

macro_rules! influence_exports {
    ($t:ty, $u:ident, $p:ident, $f:ident, $n:literal, [$($arg:ident),*], [$($name:literal),*]) => {
        /// Influence value with measured arguments, in the order of the plain function.
        /// # Safety
        /// `out` is null or writable; `detail` is null or valid and separate.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $u($($arg: RmMeasured<$t>,)* out: *mut RmMeasuredOut<$t>, detail: *mut RmBeamsErrorDetail) -> i32 {
            let args = [$($name,)* "out"];
            let run = || -> Result<RmMeasuredOut<$t>, Fault> {
                if out.is_null() {
                    return Err(null_fault("out", &args));
                }
                $(check_std($name, &$arg, &args)?;)*
                let (v, s) = split(&[$($arg),*]);
                let items = influence_item($f::<$t>(arr::<$t, $n>(&v), arr::<$t, $n>(&s), None), &[$($name),*])
                    .map_err(|e| fault_u(&e, &args))?;
                items.first().map(out_of).ok_or_else(panic_fault)
            };
            let r = catch_unwind(AssertUnwindSafe(run)).unwrap_or(Err(panic_fault()));
            // SAFETY: out was checked for null and the export contract requires it writable.
            finish(r.map(|o| unsafe { out.write(o) }), detail)
        }
        /// Lower-level form for linked inputs.
        /// # Safety
        /// Arrays hold the arguments of the plain function; outputs hold one item.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $p(value: *const $t, std_dev: *const $t, corr: *const $t, out_value: *mut $t, out_std_dev: *mut $t, out_note: *mut i32, out_grad: *mut $t, detail: *mut RmBeamsErrorDetail) -> i32 {
            let args = propagate_args(&[]);
            let p = Ptrs { value, std_dev, corr, out_value, out_std_dev, out_note, out_grad };
            let names = [$($name),*];
            // SAFETY: the export contract.
            let r = unsafe { propagate(&p, Ok($n), &args, |v, s, c| {
                influence_item($f::<$t>(arr::<$t, $n>(v), arr::<$t, $n>(s), corr_arr::<$t, $n>(c)), &names)
            }) };
            finish(r, detail)
        }
    };
}
fn influence_item<T: Float, const N: usize>(
    r: Result<Uncertain<T, N>, UncertainError>,
    names: &[&str],
) -> Items<T> {
    let u = r?;
    Ok(vec![item::<T, N>(&Ok(u), names)])
}
macro_rules! influence_pair {
    ($u:ident, $p:ident, $uf:ident, $pf:ident, $f:ident, $n:literal, $args:tt, $names:tt) => {
        influence_exports!(f64, $u, $p, $f, $n, $args, $names);
        influence_exports!(f32, $uf, $pf, $f, $n, $args, $names);
    };
}
influence_pair!(
    rm_beams_influence_reaction_a_u,
    rm_beams_influence_reaction_a_propagate,
    rm_beams_influence_reaction_a_f32_u,
    rm_beams_influence_reaction_a_f32_propagate,
    influence_reaction_a_propagate,
    2,
    [span, load_x],
    ["span", "load_x"]
);
influence_pair!(
    rm_beams_influence_reaction_b_u,
    rm_beams_influence_reaction_b_propagate,
    rm_beams_influence_reaction_b_f32_u,
    rm_beams_influence_reaction_b_f32_propagate,
    influence_reaction_b_propagate,
    2,
    [span, load_x],
    ["span", "load_x"]
);
influence_pair!(
    rm_beams_influence_shear_u,
    rm_beams_influence_shear_propagate,
    rm_beams_influence_shear_f32_u,
    rm_beams_influence_shear_f32_propagate,
    influence_shear_propagate,
    3,
    [span, section, load_x],
    ["span", "section", "load_x"]
);
influence_pair!(
    rm_beams_influence_moment_u,
    rm_beams_influence_moment_propagate,
    rm_beams_influence_moment_f32_u,
    rm_beams_influence_moment_f32_propagate,
    influence_moment_propagate,
    3,
    [span, section, load_x],
    ["span", "section", "load_x"]
);
influence_pair!(
    rm_beams_influence_deflection_u,
    rm_beams_influence_deflection_propagate,
    rm_beams_influence_deflection_f32_u,
    rm_beams_influence_deflection_f32_propagate,
    influence_deflection_propagate,
    5,
    [span, section, load_x, e, i],
    ["span", "section", "load_x", "e", "i"]
);
influence_pair!(
    rm_beams_influence_slope_u,
    rm_beams_influence_slope_propagate,
    rm_beams_influence_slope_f32_u,
    rm_beams_influence_slope_f32_propagate,
    influence_slope_propagate,
    5,
    [span, section, load_x, e, i],
    ["span", "section", "load_x", "e", "i"]
);
