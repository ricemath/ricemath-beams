//! The C exports of the general stiffness method give the same bits as the Rust core.

use core::ptr;
use ricemath_beams::Load;
use ricemath_beams::stiffness::{NodeSupport as N, StiffnessSpan, stiffness_at, stiffness_solve};
use ricemath_beams_capi::*;

macro_rules! precision {
    ($test:ident, $t:ty, $solve:ident, $at:ident) => {
        #[test]
        fn $test() {
            let args = [1.5, 7.0, 0.0, 0.0];
            let load = RmBeamsLoad::<$t> {
                kind: RM_BEAMS_LOAD_POINT,
                args,
            };
            let span = |length| RmBeamsStiffnessSpan {
                length,
                e: 2.0,
                i: 3.0,
                loads: &raw const load,
                count: 1,
            };
            let loads: [Load<$t>; 1] = [Load::Point { a: 1.5, p: 7.0 }];
            let core = |length| StiffnessSpan {
                length,
                e: 2.0,
                i: 3.0,
                loads: &loads,
            };
            let (spans, core) = ([span(4.0), span(5.0)], [core(4.0), core(5.0)]);
            let (codes, nodes) = ([2, 1, 0], [N::Fixed, N::Pinned, N::Free]);
            let (p, c, d) = (spans.as_ptr(), codes.as_ptr(), ptr::null_mut());
            let mut out = [RmBeamsSpanSolution::<$t>::default(); 2];
            // SAFETY: the arrays have the counts that are passed; out has two items.
            let code = unsafe { $solve(p, 2, c, 3, out.as_mut_ptr(), d) };
            assert_eq!(code, RM_BEAMS_OK);
            for (g, w) in out.iter().zip(stiffness_solve(&core, &nodes).unwrap()) {
                let got = [
                    g.force_a,
                    g.force_b,
                    g.moment_a,
                    g.moment_b,
                    g.deflection_a,
                    g.slope_a,
                    g.deflection_b,
                    g.slope_b,
                ];
                let e = w.ends;
                let want = [
                    e.force_a,
                    e.force_b,
                    e.moment_a,
                    e.moment_b,
                    w.deflection_a,
                    w.slope_a,
                    w.deflection_b,
                    w.slope_b,
                ];
                assert_eq!(got.map(<$t>::to_bits), want.map(<$t>::to_bits));
            }
            let mut r = RmBeamsResponse::<$t>::default();
            // SAFETY: the arrays have the counts that are passed; r is one item.
            let code = unsafe { $at(p, 2, c, 3, 1, 2.0, &raw mut r, d) };
            assert_eq!(code, RM_BEAMS_OK);
            let w = stiffness_at(&core, &nodes, 1, 2.0).unwrap();
            let got = [r.shear, r.moment, r.slope, r.deflection];
            let want = [w.shear, w.moment, w.slope, w.deflection];
            assert_eq!(got.map(<$t>::to_bits), want.map(<$t>::to_bits));
            // Errors: the code is kind + 256 * argument position, and r keeps its value.
            let (kept, o) = (r, &raw mut r);
            let many = [span(4.0); 17];
            let null_loads = [RmBeamsStiffnessSpan {
                loads: ptr::null(),
                ..span(4.0)
            }];
            // SAFETY: each pointer is valid for its count, or null where the call must refuse it.
            unsafe {
                assert_eq!($at(p, 0, c, 3, 0, 1.0, o, d), 1 + 256);
                assert_eq!($at(many.as_ptr(), 17, c, 3, 0, 1.0, o, d), 1 + 256);
                assert_eq!($at(ptr::null(), 2, c, 3, 0, 1.0, o, d), 4 + 256);
                assert_eq!($at(null_loads.as_ptr(), 1, c, 2, 0, 1.0, o, d), 4 + 256);
                assert_eq!($at(p, 2, c, 2, 0, 1.0, o, d), 2 + 768);
                assert_eq!($at(p, 2, [3, 3, 3].as_ptr(), 3, 0, 1.0, o, d), 1 + 768);
                assert_eq!($at(p, 2, [0, 0, 0].as_ptr(), 3, 0, 1.0, o, d), 1 + 768);
                assert_eq!($at(p, 2, c, 3, 2, 1.0, o, d), 1 + 1280);
                assert_eq!($at(p, 2, c, 3, 0, 9.0, o, d), 1 + 1536);
                assert_eq!($solve(p, 2, c, 3, ptr::null_mut(), d), 4 + 1280);
            }
            assert_eq!(r, kept);
        }
    };
}
precision!(
    stiffness_f64,
    f64,
    rm_beams_stiffness_solve,
    rm_beams_stiffness_at
);
precision!(
    stiffness_f32,
    f32,
    rm_beams_stiffness_solve_f32,
    rm_beams_stiffness_at_f32
);
