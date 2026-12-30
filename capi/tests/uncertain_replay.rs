//! Replay `tests/data/uncertain_reference.tsv` through the uncertain C exports, and test the edge cases.
#[cfg(test)]
mod t {
    use core::{
        mem::MaybeUninit, mem::align_of, mem::offset_of, mem::size_of, ptr::null, ptr::null_mut,
    };
    use ricemath_beams_capi::uncertain::*;
    use ricemath_beams_capi::*;

    const KINDS: [(&str, u32); 9] = [
        ("simple_point", 0),
        ("simple_uniform", 1),
        ("simple_triangular", 3),
        ("cantilever_point", 6),
        ("cantilever_uniform", 7),
        ("cantilever_end_couple", 8),
        ("cantilever_triangular", 10),
        ("fixed_uniform", 12),
        ("propped_uniform", 14),
    ];

    type InfluenceFn = unsafe extern "C" fn(
        *const f64,
        *const f64,
        *const f64,
        *mut f64,
        *mut f64,
        *mut i32,
        *mut f64,
        *mut RmBeamsErrorDetail,
    ) -> i32;
    type BeamFn = unsafe extern "C" fn(
        u32,
        *const f64,
        *const f64,
        *const f64,
        *mut f64,
        *mut f64,
        *mut i32,
        *mut f64,
        *mut RmBeamsErrorDetail,
    ) -> i32;

    /// Output arrays of a `_propagate` call.
    struct Outs {
        value: [f64; 4],
        std_dev: [f64; 4],
        note: [i32; 4],
        grad: [f64; 32],
    }

    fn list(text: &str) -> Vec<f64> {
        text.split(',').map(|x| x.parse().unwrap()).collect()
    }
    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() <= 1e-9 * b.abs().max(a.abs()) + 1e-13
    }

    #[test]
    fn layout_is_frozen() {
        assert_eq!(size_of::<RmMeasured<f64>>(), 16);
        assert_eq!(size_of::<RmMeasured<f32>>(), 8);
        // Two f64 (16 bytes), then an i32 at 16: the size rounds up to the alignment of f64 (8 on
        // 64-bit, 4 on 32-bit x86), so the size is 24 or 20.
        let a = align_of::<f64>();
        assert_eq!(
            size_of::<RmMeasuredOut<f64>>(),
            (16 + 4_usize).div_ceil(a) * a
        );
        assert_eq!(offset_of!(RmMeasuredOut<f64>, std_dev), 8);
        assert_eq!(offset_of!(RmMeasuredOut<f64>, note), 16);
        assert_eq!(size_of::<RmMeasuredOut<f32>>(), 12);
        assert_eq!(offset_of!(RmMeasuredOut<f32>, note), 8);
        // The u32 kind is followed by four RmMeasured<f64>: the offset is the alignment of f64.
        assert_eq!(offset_of!(RmBeamsBeamU<f64>, args), align_of::<f64>());
        assert_eq!(size_of::<RmBeamsBeamU<f64>>(), align_of::<f64>() + 64);
        assert_eq!(
            size_of::<RmBeamsUReactions<f64>>(),
            4 * size_of::<RmMeasuredOut<f64>>()
        );
    }

    fn plain_reactions(beam: &RmBeamsBeam<f64>) -> Vec<f64> {
        let mut o = RmBeamsReactions::<f64>::default();
        // SAFETY: valid beam, output and null detail.
        let st = unsafe { rm_beams_reactions(beam, &raw mut o, null_mut()) };
        assert_eq!(st, 0);
        vec![o.force_a, o.force_b, o.moment_a, o.moment_b]
    }
    fn plain_at(beam: &RmBeamsBeam<f64>, x: [f64; 3]) -> Vec<f64> {
        let mut o = RmBeamsResponse::<f64>::default();
        // SAFETY: valid beam, output and null detail.
        let st = unsafe { rm_beams_at(beam, x[0], x[1], x[2], &raw mut o, null_mut()) };
        assert_eq!(st, 0);
        vec![o.shear, o.moment, o.slope, o.deflection]
    }
    fn plain_extremes(beam: &RmBeamsBeam<f64>, x: [f64; 2]) -> Vec<f64> {
        let mut o = RmBeamsExtremes::<f64>::default();
        // SAFETY: valid beam, output and null detail.
        let st = unsafe { rm_beams_extremes(beam, x[0], x[1], &raw mut o, null_mut()) };
        assert_eq!(st, 0);
        vec![
            o.moment_value,
            o.moment_x,
            o.deflection_value,
            o.deflection_x,
        ]
    }

    fn plain_values(kind: u32, v: &[f64], what: &str) -> Vec<f64> {
        let n = KIND_ARGS[kind as usize];
        let mut args = [0.0; 4];
        args[..n].copy_from_slice(&v[..n]);
        let beam = RmBeamsBeam { kind, args };
        match what {
            "reactions" => plain_reactions(&beam),
            "at" => plain_at(&beam, [v[n], v[n + 1], v[n + 2]]),
            _ => plain_extremes(&beam, [v[n], v[n + 1]]),
        }
    }

    fn call_influence(f: InfluenceFn, v: &[f64], s: &[f64], cp: *const f64, o: &mut Outs) -> i32 {
        // SAFETY: arrays have n items, outputs have room.
        unsafe {
            f(
                v.as_ptr(),
                s.as_ptr(),
                cp,
                o.value.as_mut_ptr(),
                o.std_dev.as_mut_ptr(),
                o.note.as_mut_ptr(),
                o.grad.as_mut_ptr(),
                null_mut(),
            )
        }
    }
    fn call_beam(f: BeamFn, kind: u32, v: &[f64], s: &[f64], cp: *const f64, o: &mut Outs) -> i32 {
        // SAFETY: arrays have n items, outputs have room.
        unsafe {
            f(
                kind,
                v.as_ptr(),
                s.as_ptr(),
                cp,
                o.value.as_mut_ptr(),
                o.std_dev.as_mut_ptr(),
                o.note.as_mut_ptr(),
                o.grad.as_mut_ptr(),
                null_mut(),
            )
        }
    }

    fn influence_fn(name: &str) -> InfluenceFn {
        match name {
            "influence_reaction_a" => rm_beams_influence_reaction_a_propagate,
            "influence_reaction_b" => rm_beams_influence_reaction_b_propagate,
            "influence_shear" => rm_beams_influence_shear_propagate,
            "influence_moment" => rm_beams_influence_moment_propagate,
            "influence_deflection" => rm_beams_influence_deflection_propagate,
            _ => rm_beams_influence_slope_propagate,
        }
    }
    fn beam_fn(name: &str) -> BeamFn {
        match name {
            "reactions" => rm_beams_reactions_propagate,
            "at" => rm_beams_at_propagate,
            _ => rm_beams_extremes_propagate,
        }
    }
    fn output_index(group: &str, out: &str) -> usize {
        let index = [
            "force_a",
            "force_b",
            "moment_a",
            "moment_b",
            "shear",
            "moment",
            "slope",
            "deflection",
            "moment_x",
            "deflection_x",
        ];
        let pos = || index.iter().position(|x| *x == out).unwrap();
        match (group, out) {
            ("reactions", _) => pos(),
            ("at", _) => pos() - 4,
            (_, "moment") => 0,
            (_, "moment_x") => 1,
            (_, "deflection") => 2,
            _ => 3,
        }
    }

    #[test]
    fn replay_reference_through_propagate_and_measured_forms() {
        let mut count = 0;
        for row in include_str!("../../tests/data/uncertain_reference.tsv")
            .lines()
            .filter(|r| !r.starts_with('#'))
        {
            let c: Vec<_> = row.split('\t').collect();
            let names: Vec<_> = c[0].split(':').collect();
            let (v, s) = (list(c[1]), list(c[2]));
            let corr = (c[3] != "none").then(|| list(c[3]));
            let (grad, std_dev): (Vec<f64>, f64) = (list(c[4]), c[5].parse().unwrap());
            let n = v.len();
            let cp = corr.as_ref().map_or(null(), Vec::as_ptr);
            let mut o = Outs {
                value: [0.0; 4],
                std_dev: [0.0; 4],
                note: [0; 4],
                grad: [0.0; 32],
            };
            let (status, index, expected) = if names[0].starts_with("influence") {
                (
                    call_influence(influence_fn(names[0]), &v, &s, cp, &mut o),
                    0,
                    None,
                )
            } else {
                let kind = KINDS.iter().find(|k| k.0 == names[0]).unwrap().1;
                let st = call_beam(beam_fn(names[1]), kind, &v, &s, cp, &mut o);
                (st, output_index(names[1], names[2]), Some((kind, names[1])))
            };
            assert_eq!(status, 0, "{row}");
            assert!(
                close(o.std_dev[index], std_dev),
                "std_dev {row}: {} vs {std_dev}",
                o.std_dev[index]
            );
            for j in 0..n {
                let g = grad[j];
                assert!(close(o.grad[index * n + j], g), "gradient {j} {row}");
            }
            if let Some((kind, what)) = expected {
                let plain = plain_values(kind, &v, what);
                assert_eq!(
                    o.value[index].to_bits(),
                    plain[index].to_bits(),
                    "value bits {row}"
                );
            }
            count += 1;
        }
        assert_eq!(count, 360);
    }

    #[test]
    fn mixed_exact_and_measured_input_keeps_the_full_gradient() {
        let v = [4.0, 2.0];
        let mut exact = Outs {
            value: [0.0; 4],
            std_dev: [0.0; 4],
            note: [0; 4],
            grad: [0.0; 32],
        };
        let mut both = Outs {
            value: [0.0; 4],
            std_dev: [0.0; 4],
            note: [0; 4],
            grad: [0.0; 32],
        };
        let f = influence_fn("influence_reaction_a");
        assert_eq!(call_influence(f, &v, &[0.0, 0.01], null(), &mut exact), 0);
        assert_eq!(call_influence(f, &v, &[0.001, 0.01], null(), &mut both), 0);
        assert!(
            exact.grad[0] != 0.0,
            "exact input gradient is its full partial derivative"
        );
        assert!(close(exact.grad[0], both.grad[0]) && close(exact.grad[1], both.grad[1]));
        assert_eq!(exact.value[0].to_bits(), both.value[0].to_bits());
    }

    fn measured(value: f64, std_dev: f64) -> RmMeasured<f64> {
        RmMeasured { value, std_dev }
    }
    fn simple_point(l: f64, a: f64, p: f64, sl: f64, sa: f64, sp: f64) -> RmBeamsBeamU<f64> {
        let mut args = [RmMeasured::default(); 4];
        args[0] = measured(l, sl);
        args[1] = measured(a, sa);
        args[2] = measured(p, sp);
        RmBeamsBeamU { kind: 0, args }
    }
    fn reactions_u(
        beam: *const RmBeamsBeamU<f64>,
        out: *mut RmBeamsUReactions<f64>,
        detail: *mut RmBeamsErrorDetail,
    ) -> i32 {
        // SAFETY: the pointers are valid or null; the call checks null.
        unsafe { rm_beams_reactions_u(beam, out, detail) }
    }

    #[test]
    fn exact_inputs_give_zero_std_dev_and_the_plain_bits() {
        let beam = simple_point(4.0, 1.0, 8.0, 0.0, 0.0, 0.0);
        let mut out = RmBeamsUReactions::<f64>::default();
        let st = reactions_u(&raw const beam, &raw mut out, null_mut());
        assert_eq!(st, 0);
        assert_eq!(out.force_a.std_dev, 0.0);
        assert_eq!(out.force_a.note, 0);
        assert_eq!(out.force_a.value.to_bits(), 6.0_f64.to_bits());
    }

    #[test]
    fn errors_name_the_reason_and_write_nothing() {
        let sentinel = RmBeamsUReactions::<f64> {
            force_a: RmMeasuredOut {
                value: 7.0,
                std_dev: 7.0,
                note: 7,
            },
            ..Default::default()
        };
        for bad in [-1.0, f64::NAN, f64::INFINITY] {
            let beam = simple_point(4.0, 1.0, 8.0, 0.0, 0.0, bad);
            let mut out = sentinel;
            let mut d = MaybeUninit::<RmBeamsErrorDetail>::zeroed();
            let st = reactions_u(&raw const beam, &raw mut out, d.as_mut_ptr());
            // SAFETY: zeroed, then written by the call.
            let d = unsafe { d.assume_init() };
            assert_eq!(st & 255, 1);
            assert_eq!(out, sentinel);
            assert_eq!(
                d.field
                    .get(..7)
                    .unwrap()
                    .iter()
                    .map(|c| char::from(c.to_ne_bytes()[0]))
                    .collect::<String>(),
                "std_dev"
            );
        }
        // nominal outside the range
        let beam = simple_point(4.0, 5.0, 8.0, 0.0, 0.0, 0.0);
        let mut out = sentinel;
        let st = reactions_u(&raw const beam, &raw mut out, null_mut());
        assert_eq!(st & 255, 1);
        assert_eq!(out, sentinel);
        // null pointers
        assert_eq!(reactions_u(null(), &raw mut out, null_mut()), 4 + 256);
        let st = reactions_u(&raw const beam, null_mut(), null_mut());
        assert_eq!(st & 255, 4);
        let (v, s) = ([4.0, 1.0, 8.0], [0.0; 3]);
        let mut o = Outs {
            value: [0.0; 4],
            std_dev: [0.0; 4],
            note: [0; 4],
            grad: [0.0; 32],
        };
        // SAFETY: the null value pointer is checked by the call.
        let st = unsafe {
            rm_beams_reactions_propagate(
                0,
                null(),
                s.as_ptr(),
                null(),
                o.value.as_mut_ptr(),
                o.std_dev.as_mut_ptr(),
                o.note.as_mut_ptr(),
                null_mut(),
                null_mut(),
            )
        };
        assert_eq!(st, 4 + 256 * 2);
        // a correlation matrix that is not valid
        let c = [1.0, 2.0, 0.0, 2.0, 1.0, 0.0, 0.0, 0.0, 1.0];
        let st = call_beam(rm_beams_reactions_propagate, 0, &v, &s, c.as_ptr(), &mut o);
        assert_eq!(st & 255, 1);
        assert_eq!(o.value, [0.0; 4]);
    }

    #[test]
    fn near_limit_corner_and_jump_notes() {
        // load position within 2 standard deviations of the support
        let beam = simple_point(4.0, 0.01, 8.0, 0.0, 0.01, 0.0);
        let mut out = RmBeamsUReactions::<f64>::default();
        let st = reactions_u(&raw const beam, &raw mut out, null_mut());
        assert_eq!(st, 0);
        assert_eq!(out.force_a.note, 1 + 256 * 2);
        assert!(out.force_a.std_dev > 0.0);
        // shear jumps at the load: only shear is unavailable, status 0
        let mut r = RmBeamsUResponse::<f64>::default();
        let beam = simple_point(4.0, 2.0, 8.0, 0.0, 0.01, 0.0);
        // SAFETY: valid pointers.
        let st = unsafe {
            rm_beams_at_u(
                &raw const beam,
                measured(2.0, 0.0),
                measured(2.0, 0.0),
                measured(3.0, 0.0),
                &raw mut r,
                null_mut(),
            )
        };
        assert_eq!(st, 0);
        assert_eq!(r.shear.note & 255, 2);
        assert!(r.shear.value.is_nan() && r.shear.std_dev.is_nan());
        assert_eq!(r.deflection.note & 255, 0);
        assert!(r.deflection.std_dev.is_finite());
        // the only output jumps: an error and no write
        let keep = RmMeasuredOut {
            value: 1.0,
            std_dev: 1.0,
            note: 1,
        };
        let mut o = keep;
        // SAFETY: valid pointers.
        let st = unsafe {
            rm_beams_influence_shear_u(
                measured(4.0, 0.0),
                measured(2.0, 0.01),
                measured(2.0, 0.0),
                &raw mut o,
                null_mut(),
            )
        };
        assert_eq!(st & 255, 7);
        assert_eq!(o, keep);
        // SAFETY: the name is a static zero-terminated string.
        let name = unsafe { core::ffi::CStr::from_ptr(rm_beams_status_name(7)) };
        assert_eq!(name, c"unavailable");
    }

    #[test]
    fn four_threads_agree() {
        let handles: Vec<_> = (0..4)
            .map(|_| {
                std::thread::spawn(|| {
                    let beam = simple_point(4.0, 1.0, 8.0, 0.01, 0.01, 0.1);
                    let mut out = RmBeamsUReactions::<f64>::default();
                    assert_eq!(reactions_u(&raw const beam, &raw mut out, null_mut()), 0);
                    out.force_a.std_dev.to_bits()
                })
            })
            .collect();
        let bits: Vec<_> = handles.into_iter().map(|h| h.join().unwrap()).collect();
        assert!(bits.iter().all(|b| *b == bits[0]));
    }

    #[test]
    fn f32_forms_and_note_text() {
        let mut args = [RmMeasured::<f32>::default(); 4];
        args[0] = RmMeasured {
            value: 4.0,
            std_dev: 0.0,
        };
        args[1] = RmMeasured {
            value: 1.0,
            std_dev: 0.01,
        };
        args[2] = RmMeasured {
            value: 8.0,
            std_dev: 0.0,
        };
        let beam = RmBeamsBeamU { kind: 0, args };
        let mut out = RmBeamsUReactions::<f32>::default();
        // SAFETY: valid pointers.
        let st = unsafe { rm_beams_reactions_f32_u(&raw const beam, &raw mut out, null_mut()) };
        assert_eq!(st, 0);
        assert!(out.force_a.std_dev > 0.0);
        for note in [0, 1, 2, 257, 99] {
            assert!(!rm_beams_note_text(note).is_null());
        }
    }
}
