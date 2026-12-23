//! Replay `tests/data/uncertain_reference.tsv` through the uncertain C exports, and test the edge cases.
use core::{mem::offset_of, mem::size_of, ptr::null, ptr::null_mut};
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
    assert_eq!(size_of::<RmMeasuredOut<f64>>(), 24);
    assert_eq!(offset_of!(RmMeasuredOut<f64>, std_dev), 8);
    assert_eq!(offset_of!(RmMeasuredOut<f64>, note), 16);
    assert_eq!(size_of::<RmMeasuredOut<f32>>(), 12);
    assert_eq!(offset_of!(RmMeasuredOut<f32>, note), 8);
    assert_eq!(offset_of!(RmBeamsBeamU<f64>, args), 8);
    assert_eq!(size_of::<RmBeamsBeamU<f64>>(), 72);
    assert_eq!(size_of::<RmBeamsUReactions<f64>>(), 96);
}

fn plain_values(kind: u32, v: &[f64], what: &str) -> Vec<f64> {
    let mut a = [0.0; 4];
    let n = KIND_ARGS[kind as usize];
    a[..n].copy_from_slice(&v[..n]);
    let beam = RmBeamsBeam { kind, args: a };
    // SAFETY: valid beam, output and null detail.
    unsafe {
        match what {
            "reactions" => {
                let mut o = RmBeamsReactions::<f64>::default();
                assert_eq!(rm_beams_reactions(&beam, &mut o, null_mut()), 0);
                vec![o.force_a, o.force_b, o.moment_a, o.moment_b]
            }
            "at" => {
                let mut o = RmBeamsResponse::<f64>::default();
                assert_eq!(
                    rm_beams_at(&beam, v[n], v[n + 1], v[n + 2], &mut o, null_mut()),
                    0
                );
                vec![o.shear, o.moment, o.slope, o.deflection]
            }
            _ => {
                let mut o = RmBeamsExtremes::<f64>::default();
                assert_eq!(
                    rm_beams_extremes(&beam, v[n], v[n + 1], &mut o, null_mut()),
                    0
                );
                vec![
                    o.moment_value,
                    o.moment_x,
                    o.deflection_value,
                    o.deflection_x,
                ]
            }
        }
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
        let cp = corr.as_ref().map_or(null(), |m| m.as_ptr());
        let (mut ov, mut os, mut on, mut og) = ([0.0; 4], [0.0; 4], [0; 4], [0.0; 4 * 8]);
        let (status, index, expected) = if names[0].starts_with("influence") {
            let f: unsafe extern "C" fn(
                *const f64,
                *const f64,
                *const f64,
                *mut f64,
                *mut f64,
                *mut i32,
                *mut f64,
                *mut RmBeamsErrorDetail,
            ) -> i32 = match names[0] {
                "influence_reaction_a" => rm_beams_influence_reaction_a_propagate,
                "influence_reaction_b" => rm_beams_influence_reaction_b_propagate,
                "influence_shear" => rm_beams_influence_shear_propagate,
                "influence_moment" => rm_beams_influence_moment_propagate,
                "influence_deflection" => rm_beams_influence_deflection_propagate,
                _ => rm_beams_influence_slope_propagate,
            };
            // SAFETY: arrays have n items, outputs have room.
            let st = unsafe {
                f(
                    v.as_ptr(),
                    s.as_ptr(),
                    cp,
                    ov.as_mut_ptr(),
                    os.as_mut_ptr(),
                    on.as_mut_ptr(),
                    og.as_mut_ptr(),
                    null_mut(),
                )
            };
            (st, 0, None)
        } else {
            let kind = KINDS.iter().find(|k| k.0 == names[0]).unwrap().1;
            let f: unsafe extern "C" fn(
                u32,
                *const f64,
                *const f64,
                *const f64,
                *mut f64,
                *mut f64,
                *mut i32,
                *mut f64,
                *mut RmBeamsErrorDetail,
            ) -> i32 = match names[1] {
                "reactions" => rm_beams_reactions_propagate,
                "at" => rm_beams_at_propagate,
                _ => rm_beams_extremes_propagate,
            };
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
            let i = match (names[1], names[2]) {
                ("reactions", o) => index.iter().position(|x| *x == o).unwrap(),
                ("at", o) => index.iter().position(|x| *x == o).unwrap() - 4,
                (_, "moment") => 0,
                (_, "moment_x") => 1,
                (_, "deflection") => 2,
                _ => 3,
            };
            // SAFETY: arrays have n items, outputs have room.
            let st = unsafe {
                f(
                    kind,
                    v.as_ptr(),
                    s.as_ptr(),
                    cp,
                    ov.as_mut_ptr(),
                    os.as_mut_ptr(),
                    on.as_mut_ptr(),
                    og.as_mut_ptr(),
                    null_mut(),
                )
            };
            (st, i, Some((kind, names[1])))
        };
        assert_eq!(status, 0, "{row}");
        assert!(
            close(os[index], std_dev),
            "std_dev {row}: {} vs {std_dev}",
            os[index]
        );
        for j in 0..n {
            let g = if s[j] == 0.0 { 0.0 } else { grad[j] };
            assert!(close(og[index * n + j], g), "gradient {j} {row}");
        }
        if let Some((kind, what)) = expected {
            let plain = plain_values(kind, &v, what);
            assert_eq!(
                ov[index].to_bits(),
                plain[index].to_bits(),
                "value bits {row}"
            );
        }
        count += 1;
    }
    assert_eq!(count, 360);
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

#[test]
fn exact_inputs_give_zero_std_dev_and_the_plain_bits() {
    let beam = simple_point(4.0, 1.0, 8.0, 0.0, 0.0, 0.0);
    let mut out = RmBeamsUReactions::<f64>::default();
    // SAFETY: valid pointers.
    let st = unsafe { rm_beams_reactions_u(&beam, &mut out, null_mut()) };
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
        let mut d = std::mem::MaybeUninit::<RmBeamsErrorDetail>::zeroed();
        // SAFETY: valid pointers.
        let st = unsafe { rm_beams_reactions_u(&beam, &mut out, d.as_mut_ptr()) };
        // SAFETY: zeroed then written by the call.
        let d = unsafe { d.assume_init() };
        assert_eq!(st & 255, 1);
        assert_eq!(out, sentinel);
        assert_eq!(
            d.field[..7]
                .iter()
                .map(|c| *c as u8 as char)
                .collect::<String>(),
            "std_dev"
        );
    }
    // nominal outside the range
    let beam = simple_point(4.0, 5.0, 8.0, 0.0, 0.0, 0.0);
    let mut out = sentinel;
    // SAFETY: valid pointers.
    let st = unsafe { rm_beams_reactions_u(&beam, &mut out, null_mut()) };
    assert_eq!(st & 255, 1);
    assert_eq!(out, sentinel);
    // null pointers
    // SAFETY: null is checked by the call.
    let st = unsafe { rm_beams_reactions_u(null(), &mut out, null_mut()) };
    assert_eq!(st, 4 + 256);
    // SAFETY: null is checked by the call.
    let st = unsafe { rm_beams_reactions_u(&beam, null_mut(), null_mut()) };
    assert_eq!(st & 255, 4);
    let (v, s) = ([4.0, 1.0, 8.0], [0.0; 3]);
    let mut o = [0.0; 4];
    let mut n = [0; 4];
    // SAFETY: null value pointer is checked by the call.
    let st = unsafe {
        rm_beams_reactions_propagate(
            0,
            null(),
            s.as_ptr(),
            null(),
            o.as_mut_ptr(),
            o.as_mut_ptr(),
            n.as_mut_ptr(),
            null_mut(),
            null_mut(),
        )
    };
    assert_eq!(st, 4 + 256 * 2);
    // a correlation matrix that is not valid
    let c = [1.0, 2.0, 0.0, 2.0, 1.0, 0.0, 0.0, 0.0, 1.0];
    let mut o2 = [9.0; 4];
    // SAFETY: valid arrays.
    let st = unsafe {
        rm_beams_reactions_propagate(
            0,
            v.as_ptr(),
            s.as_ptr(),
            c.as_ptr(),
            o2.as_mut_ptr(),
            o.as_mut_ptr(),
            n.as_mut_ptr(),
            null_mut(),
            null_mut(),
        )
    };
    assert_eq!(st & 255, 1);
    assert_eq!(o2, [9.0; 4]);
}

#[test]
fn near_limit_corner_and_jump_notes() {
    // load position within 2 standard deviations of the support
    let beam = simple_point(4.0, 0.01, 8.0, 0.0, 0.01, 0.0);
    let mut out = RmBeamsUReactions::<f64>::default();
    // SAFETY: valid pointers.
    let st = unsafe { rm_beams_reactions_u(&beam, &mut out, null_mut()) };
    assert_eq!(st, 0);
    assert_eq!(out.force_a.note, 1 + 256 * 2);
    assert!(out.force_a.std_dev > 0.0);
    // shear jumps at the load: only shear is unavailable, status 0
    let mut r = RmBeamsUResponse::<f64>::default();
    let beam = simple_point(4.0, 2.0, 8.0, 0.0, 0.01, 0.0);
    // SAFETY: valid pointers.
    let st = unsafe {
        rm_beams_at_u(
            &beam,
            measured(2.0, 0.0),
            measured(2.0, 0.0),
            measured(3.0, 0.0),
            &mut r,
            null_mut(),
        )
    };
    assert_eq!(st, 0);
    assert_eq!(r.shear.note & 255, 2);
    assert!(r.shear.value.is_nan() && r.shear.std_dev.is_nan());
    assert_eq!(r.deflection.note & 255, 0);
    assert!(r.deflection.std_dev.is_finite());
    // the only output jumps: an error and no write
    let mut o = RmMeasuredOut {
        value: 1.0,
        std_dev: 1.0,
        note: 1,
    };
    // SAFETY: valid pointers.
    let st = unsafe {
        rm_beams_influence_shear_u(
            measured(4.0, 0.0),
            measured(2.0, 0.01),
            measured(2.0, 0.0),
            &mut o,
            null_mut(),
        )
    };
    assert_eq!(st & 255, 7);
    assert_eq!(
        o,
        RmMeasuredOut {
            value: 1.0,
            std_dev: 1.0,
            note: 1
        }
    );
    // SAFETY: the name is a static zero-terminated string.
    assert_eq!(
        unsafe { core::ffi::CStr::from_ptr(rm_beams_status_name(7)) },
        c"unavailable"
    );
}

#[test]
fn four_threads_agree() {
    let handles: Vec<_> = (0..4)
        .map(|_| {
            std::thread::spawn(|| {
                let beam = simple_point(4.0, 1.0, 8.0, 0.01, 0.01, 0.1);
                let mut out = RmBeamsUReactions::<f64>::default();
                // SAFETY: valid pointers.
                assert_eq!(
                    unsafe { rm_beams_reactions_u(&beam, &mut out, null_mut()) },
                    0
                );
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
    assert_eq!(
        unsafe { rm_beams_reactions_f32_u(&beam, &mut out, null_mut()) },
        0
    );
    assert!(out.force_a.std_dev > 0.0);
    for note in [0, 1, 2, 257, 99] {
        assert!(!rm_beams_note_text(note).is_null());
    }
}
