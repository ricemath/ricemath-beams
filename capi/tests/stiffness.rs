//! The C exports of the general stiffness method give the same bits as the Rust core.

use core::ptr;
use ricemath_beams::Load;
use ricemath_beams::stiffness::{NodeSupport, StiffnessSpan, stiffness_at, stiffness_solve};
use ricemath_beams_capi::*;

/// The same three spans and four nodes for the C call and for the core call.
macro_rules! inputs {
    ($t:ty, $first:ident, $second:ident, $spans:ident, $core_first:ident, $core_second:ident, $core:ident, $codes:ident, $nodes:ident) => {
        let $first: [RmBeamsLoad<$t>; 2] = [
            RmBeamsLoad {
                kind: RM_BEAMS_LOAD_POINT,
                args: [1.5, 7.0, 0.0, 0.0],
            },
            RmBeamsLoad {
                kind: RM_BEAMS_LOAD_DISTRIBUTED,
                args: [0.5, 3.0, 2.0, 4.0],
            },
        ];
        let $second: [RmBeamsLoad<$t>; 1] = [RmBeamsLoad {
            kind: RM_BEAMS_LOAD_COUPLE,
            args: [2.0, 3.0, 0.0, 0.0],
        }];
        let $spans = [
            RmBeamsStiffnessSpan {
                length: 4.0,
                e: 2.0,
                i: 3.0,
                loads: $first.as_ptr(),
                count: 2,
            },
            RmBeamsStiffnessSpan {
                length: 5.0,
                e: 1.0,
                i: 7.0,
                loads: $second.as_ptr(),
                count: 1,
            },
            RmBeamsStiffnessSpan {
                length: 2.0,
                e: 1.0,
                i: 1.0,
                loads: ptr::null(),
                count: 0,
            },
        ];
        let $core_first: [Load<$t>; 2] = [
            Load::Point { a: 1.5, p: 7.0 },
            Load::Distributed {
                a1: 0.5,
                a2: 3.0,
                w1: 2.0,
                w2: 4.0,
            },
        ];
        let $core_second: [Load<$t>; 1] = [Load::Couple { a: 2.0, m: 3.0 }];
        let $core = [
            StiffnessSpan {
                length: 4.0,
                e: 2.0,
                i: 3.0,
                loads: &$core_first[..],
            },
            StiffnessSpan {
                length: 5.0,
                e: 1.0,
                i: 7.0,
                loads: &$core_second[..],
            },
            StiffnessSpan {
                length: 2.0,
                e: 1.0,
                i: 1.0,
                loads: &[],
            },
        ];
        let $codes = [
            RM_BEAMS_NODE_FIXED,
            RM_BEAMS_NODE_PINNED,
            RM_BEAMS_NODE_PINNED,
            RM_BEAMS_NODE_FREE,
        ];
        let $nodes = [
            NodeSupport::Fixed,
            NodeSupport::Pinned,
            NodeSupport::Pinned,
            NodeSupport::Free,
        ];
    };
}

macro_rules! precision {
    ($test:ident, $response:ident, $errors:ident, $t:ty, $solve:ident, $at:ident) => {
        #[test]
        fn $test() {
            inputs!(
                $t,
                first,
                second,
                spans,
                core_first,
                core_second,
                core,
                codes,
                nodes
            );
            let mut out = [RmBeamsSpanSolution::<$t>::default(); 3];
            // SAFETY: the arrays have the counts that are passed; out has n items.
            let code = unsafe {
                $solve(
                    spans.as_ptr(),
                    3,
                    codes.as_ptr(),
                    4,
                    out.as_mut_ptr(),
                    ptr::null_mut(),
                )
            };
            assert_eq!(code, RM_BEAMS_OK);
            for (got, want) in out.iter().zip(stiffness_solve(&core, &nodes).unwrap()) {
                let got = [
                    got.force_a,
                    got.force_b,
                    got.moment_a,
                    got.moment_b,
                    got.deflection_a,
                    got.slope_a,
                    got.deflection_b,
                    got.slope_b,
                ];
                let e = want.ends;
                let want = [
                    e.force_a,
                    e.force_b,
                    e.moment_a,
                    e.moment_b,
                    want.deflection_a,
                    want.slope_a,
                    want.deflection_b,
                    want.slope_b,
                ];
                assert_eq!(got.map(<$t>::to_bits), want.map(<$t>::to_bits));
            }
        }
        #[test]
        fn $response() {
            inputs!(
                $t,
                first,
                second,
                spans,
                core_first,
                core_second,
                core,
                codes,
                nodes
            );
            for (span, x) in [(0, 0.0), (0, 1.5), (1, 2.0), (2, 2.0)] {
                let mut r = RmBeamsResponse::<$t>::default();
                // SAFETY: the arrays have the counts that are passed; out is one item.
                let code = unsafe {
                    $at(
                        spans.as_ptr(),
                        3,
                        codes.as_ptr(),
                        4,
                        span,
                        x,
                        &raw mut r,
                        ptr::null_mut(),
                    )
                };
                assert_eq!(code, RM_BEAMS_OK);
                let w = stiffness_at(&core, &nodes, span, x).unwrap();
                assert_eq!(
                    [r.shear, r.moment, r.slope, r.deflection].map(<$t>::to_bits),
                    [w.shear, w.moment, w.slope, w.deflection].map(<$t>::to_bits)
                );
            }
        }
        #[test]
        fn $errors() {
            let load = [RmBeamsLoad::<$t> {
                kind: RM_BEAMS_LOAD_POINT,
                args: [1.0, 1.0, 0.0, 0.0],
            }];
            let one = RmBeamsStiffnessSpan {
                length: 2.0,
                e: 1.0,
                i: 1.0,
                loads: load.as_ptr(),
                count: 1,
            };
            let spans = [one; 3];
            let codes = [RM_BEAMS_NODE_PINNED; 4];
            // Errors: the code is kind + 256 * argument position, and out keeps its value.
            let mut r = RmBeamsResponse::<$t> {
                shear: 9.0,
                moment: 9.0,
                slope: 9.0,
                deflection: 9.0,
            };
            let kept = r;
            let free = [RM_BEAMS_NODE_FREE; 4];
            let unknown = [3_u32; 4];
            let many = [one; 17];
            let null_loads = [RmBeamsStiffnessSpan {
                count: 1,
                loads: ptr::null(),
                ..one
            }];
            // SAFETY: each pointer is valid for its count, or null where the call must refuse it.
            unsafe {
                let p = spans.as_ptr();
                let c = codes.as_ptr();
                let o = &raw mut r;
                let d = ptr::null_mut();
                assert_eq!($at(p, 0, c, 4, 0, 1.0, o, d), 1 + 256);
                assert_eq!($at(many.as_ptr(), 17, c, 4, 0, 1.0, o, d), 1 + 256);
                assert_eq!($at(ptr::null(), 3, c, 4, 0, 1.0, o, d), 4 + 256);
                assert_eq!($at(null_loads.as_ptr(), 1, c, 2, 0, 1.0, o, d), 4 + 256);
                assert_eq!($at(p, 3, c, 3, 0, 1.0, o, d), 2 + 768);
                assert_eq!($at(p, 3, unknown.as_ptr(), 4, 0, 1.0, o, d), 1 + 768);
                assert_eq!($at(p, 3, free.as_ptr(), 4, 0, 1.0, o, d), 1 + 768);
                assert_eq!($at(p, 3, c, 4, 3, 1.0, o, d), 1 + 1280);
                assert_eq!($at(p, 3, c, 4, 0, 9.0, o, d), 1 + 1536);
                assert_eq!($solve(p, 3, c, 4, ptr::null_mut(), d), 4 + 1280);
            }
            assert_eq!(r, kept);
        }
    };
}
precision!(
    stiffness_f64,
    response_f64,
    errors_f64,
    f64,
    rm_beams_stiffness_solve,
    rm_beams_stiffness_at
);
precision!(
    stiffness_f32,
    response_f32,
    errors_f32,
    f32,
    rm_beams_stiffness_solve_f32,
    rm_beams_stiffness_at_f32
);
