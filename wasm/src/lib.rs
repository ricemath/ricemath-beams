#[cfg(test)]
mod tests {
    use super::*;
    use ricemath_beams::*;
    fn same<A: core::fmt::Debug + PartialEq + ?Sized>(got: &A, want: &A) { assert_eq!(got, want); }
    fn bits(values: &[f64]) -> Vec<u64> { values.iter().map(|v| v.to_bits()).collect() }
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
    // Given every supported beam, when dispatched in both precisions, then direct core bits match.
    #[test] fn core_bits_f64() { precision!(f64); }
    #[test] fn core_bits_f32() { precision!(f32); }
    // Given a core error or bad call, when run after success, then the result clears and the record updates.
    #[test] fn errors_and_recovery() {
        let core = SimplePoint::new(0.0, 1.0, 3.0).unwrap_err();
        for (function, what, args, status) in [
            (0, WHAT_NEW, vec![0.0, 1.0, 3.0], 1), (27, 0, vec![], 100), (17, 0, vec![], 100),
            (0, WHAT_AT, vec![4.0; 5], 100), (0, WHAT_VALUE, vec![4.0, 1.0, 3.0], 100),
            (0, 5, vec![4.0, 1.0, 3.0], 100), (0, WHAT_NEW, vec![4.0; 4], 100),
        ] {
            STATE.with(|s| s.borrow_mut().args = vec![4.0, 1.0, 3.0]);
            same(&run::<f64>(0, WHAT_REACTIONS), &0);
            STATE.with(|s| s.borrow_mut().args = args);
            same(&run::<f64>(function, what), &status);
            STATE.with(|s| { let s = s.borrow(); same(&s.out.len(), &0); same(&s.error.status, &status);
                if status == 1 { same(&s.error, &error_record(&core)); }
                else { assert_ne!(s.error.reason.first(), Some(&0)); }
            });
        }
        STATE.with(|s| s.borrow_mut().args = vec![4.0, 1.0, 3.0]);
        same(&run::<f32>(0, WHAT_NEW), &0);
        STATE.with(|s| same(&s.borrow().error, &blank_error(0)));
    }
    // Given metadata, when inspected natively, then fixture order and ABI addresses agree.
    #[test] fn metadata_and_buffers() {
        let source = include_str!("../../tests/fixtures.rs");
        let names: Vec<_> = source.split("const FUNCTIONS").nth(1).unwrap().split('"').skip(1).step_by(2).take(27).collect();
        same(&FUNCTION_NAMES.map(|s| s.to_str().unwrap()).as_slice(), &names.as_slice());
        same(&rm_beams_wasm_function_count(), &27); same(&rm_beams_wasm_function_name(27), &0);
        for (k, name) in (0..27).zip(FUNCTION_NAMES) { same(&rm_beams_wasm_function_name(k), &address(name.as_ptr())); }
        same(&rm_beams_wasm_status_name(100), &address(c"bad_call".as_ptr()));
        same(&rm_beams_wasm_status_name(0), &address(rm_beams_status_name(0)));
        same(&rm_beams_wasm_version(), &address(rm_beams_version()));
        same(ricemath_beams::VERSION, env!("CARGO_PKG_VERSION"));
        let p = args_ptr(6); assert!(!p.is_null());
        STATE.with(|s| { same(&s.borrow().args, &vec![0.0; 6]); same(&s.borrow().args.as_ptr(), &p.cast_const()); });
        assert!(args_ptr(16_777_217).is_null());
        same(&core::mem::size_of::<RmBeamsError>(), &128);
    }
}
