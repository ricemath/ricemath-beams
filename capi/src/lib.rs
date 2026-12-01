#[cfg(test)]
mod tests {
    use super::*;
    use std::{ffi::CStr, mem::{offset_of, size_of}, ptr};
    fn text(p: *const c_char) -> String {
        // SAFETY: callers supply the static strings exported by this module.
        unsafe { CStr::from_ptr(p).to_str().unwrap().into() }
    }
    fn last() -> RmBeamsError {
        let mut r = blank(0);
        // SAFETY: r is writable for one record.
        assert_eq!(unsafe { rm_beams_last_error(&mut r) }, 0); r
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
                    0 => SimplePoint::<$t>::new(4.0, 1.0, 3.0), |b| b.extremes(2.0, 3.0);
                    1 => SimpleUniform::<$t>::new(4.0, 1.0), |b| b.extremes(2.0, 3.0);
                    2 => SimplePartialUniform::<$t>::new(4.0, 1.0, 3.0, 2.0), |b| search_extremes(b, 2.0, 3.0, &[]);
                    3 => SimpleTriangular::<$t>::new(4.0, 1.0), |b| b.extremes(2.0, 3.0);
                    4 => SimpleCouple::<$t>::new(4.0, 1.0, 3.0), |b| search_extremes(b, 2.0, 3.0, &[1.0]);
                    5 => SimpleEndMoments::<$t>::new(4.0, 1.0, 3.0), |b| search_extremes(b, 2.0, 3.0, &[]);
                    6 => CantileverPoint::<$t>::new(4.0, 1.0, 3.0), |b| b.extremes(2.0, 3.0);
                    7 => CantileverUniform::<$t>::new(4.0, 1.0), |b| b.extremes(2.0, 3.0);
                    8 => CantileverEndCouple::<$t>::new(4.0, 1.0), |b| b.extremes(2.0, 3.0);
                    9 => CantileverPartialUniform::<$t>::new(4.0, 1.0, 3.0, 2.0), |b| b.extremes(2.0, 3.0);
                    10 => CantileverTriangular::<$t>::new(4.0, 1.0), |b| b.extremes(2.0, 3.0);
                    11 => FixedPoint::<$t>::new(4.0, 1.0, 3.0), |b| b.extremes(2.0, 3.0);
                    12 => FixedUniform::<$t>::new(4.0, 1.0), |b| b.extremes(2.0, 3.0);
                    13 => ProppedPoint::<$t>::new(4.0, 1.0, 3.0), |b| search_extremes(b, 2.0, 3.0, &[]);
                    14 => ProppedUniform::<$t>::new(4.0, 1.0), |b| b.extremes(2.0, 3.0);
                    15 => OverhangPoint::<$t>::new(4.0, 1.0, 3.0), |b| b.extremes(2.0, 3.0);
                    16 => OverhangUniform::<$t>::new(4.0, 1.0, 3.0), |b| search_extremes(b, 2.0, 3.0, &[]);
                );
            };
        }
        precision!(f64, rm_beams_reactions, rm_beams_at, rm_beams_extremes);
        precision!(f32, rm_beams_reactions_f32, rm_beams_at_f32, rm_beams_extremes_f32);
    }
    // Given invalid inputs, when called, then errors are recorded and outputs are untouched.
    #[test]
    fn errors_and_search() {
        let mut b = RmBeamsBeam { kind: 17, args: [4.0, 1.0, 3.0, 2.0] };
        let marker = RmBeamsReactions { force_a: 9.0, force_b: 8.0, moment_a: 7.0, moment_b: 6.0 };
        let mut out = marker;
        // SAFETY: objects are live; null pointers deliberately exercise rejection paths.
        unsafe {
            assert_eq!(rm_beams_reactions(&b, &mut out), 1); assert_eq!(last().name, error_record(&Error::InvalidInput { name: "kind", reason: "" }).name);
            b.kind = 0; b.args[0] = 0.0;
            assert_eq!(rm_beams_reactions(&b, &mut out), 1);
            assert_eq!(last(), error_record(&SimplePoint::new(0.0, 1.0, 3.0).unwrap_err()));
            assert_eq!(rm_beams_reactions(ptr::null(), &mut out), 4); assert_eq!(last().name, named(4, "beam").name);
            assert_eq!(rm_beams_reactions(&b, ptr::null_mut()), 4); assert_eq!(last().name, named(4, "out").name);
            assert_eq!(out, marker);
            let huge = RmBeamsBeam { kind: 1, args: [1e30_f32, 1e30, 0.0, 0.0] };
            let mut r = RmBeamsReactions::default(); assert_eq!(rm_beams_reactions_f32(&huge, &mut r), 3); assert_eq!(last().status, 3);
            let uniform = RmBeamsBeam { kind: 1, args: [6.0, 10.0, 0.0, 0.0] };
            let mut ex = RmBeamsExtremes::default();
            assert_eq!(rm_beams_search_extremes(&uniform, 2.0, 3.0, ptr::null(), 0, &mut ex), 0);
            let want = search_extremes(&SimpleUniform::new(6.0, 10.0).unwrap(), 2.0, 3.0, &[]).unwrap();
            assert_eq!([ex.moment_value, ex.moment_x, ex.deflection_value, ex.deflection_x].map(f64::to_bits), [want.moment.value, want.moment.x, want.deflection.value, want.deflection.x].map(f64::to_bits));
            let saved = ex;
            assert_eq!(rm_beams_search_extremes(&uniform, 2.0, 3.0, ptr::null(), 1, &mut ex), 4); assert_eq!(last().name, named(4, "couples").name);
            assert_eq!(rm_beams_search_extremes(&uniform, 2.0, 3.0, &1.0, usize::MAX, &mut ex), 1); assert_eq!(ex, saved);
        }
    }
    // Given metadata and ABI records, when inspected, then names, sizes and offsets match.
    #[test]
    fn metadata_and_layout() {
        for (k, name) in ["ok", "invalid_input", "length_mismatch", "no_value", "null_pointer", "panic", "unknown_error"].iter().enumerate() { assert_eq!(text(rm_beams_status_name(k as i32)), *name); }
        assert_eq!(text(rm_beams_status_name(99)), "unknown");
        let source = include_str!("../../tests/fixtures.rs");
        for (k, name) in source.split("const FUNCTIONS").nth(1).unwrap().split('"').skip(1).step_by(2).take(17).enumerate() { assert_eq!(text(rm_beams_kind_name(k as u32)), name); }
        assert!(rm_beams_kind_name(17).is_null()); assert_eq!(text(rm_beams_version()), ricemath_beams::VERSION);
        assert_eq!(size_of::<RmBeamsError>(), 128);
        assert_eq!([offset_of!(RmBeamsError, expected), offset_of!(RmBeamsError, found), offset_of!(RmBeamsError, status), offset_of!(RmBeamsError, name), offset_of!(RmBeamsError, reason)], [0, 8, 16, 20, 48]);
        assert_eq!((size_of::<RmBeamsBeam<f64>>(), offset_of!(RmBeamsBeam<f64>, args)), (40, 8));
        assert_eq!((size_of::<RmBeamsBeam<f32>>(), offset_of!(RmBeamsBeam<f32>, args)), (20, 4));
    }
}
