//! Uncertainty protocol over the shared C propagation boundary.
use crate::{Fault, RmBeamsError, blank_error, copy_text};
use ricemath_beams::Float;
use ricemath_beams_capi::{
    RmBeamsErrorDetail,
    uncertain::{
        rm_beams_at_f32_propagate, rm_beams_at_propagate, rm_beams_extremes_f32_propagate,
        rm_beams_extremes_propagate, rm_beams_influence_deflection_f32_propagate,
        rm_beams_influence_deflection_propagate, rm_beams_influence_moment_f32_propagate,
        rm_beams_influence_moment_propagate, rm_beams_influence_reaction_a_f32_propagate,
        rm_beams_influence_reaction_a_propagate, rm_beams_influence_reaction_b_f32_propagate,
        rm_beams_influence_reaction_b_propagate, rm_beams_influence_shear_f32_propagate,
        rm_beams_influence_shear_propagate, rm_beams_influence_slope_f32_propagate,
        rm_beams_influence_slope_propagate, rm_beams_reactions_f32_propagate,
        rm_beams_reactions_propagate,
    },
};

macro_rules! dispatch {
    ($name:ident, $t:ty, $rp:ident, $at:ident, $ex:ident, $($id:literal => $f:ident),*) => {
        pub(crate) fn $name(function: u32, what: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
            let n = args.len() / 2;
            let expected = match function {
                0 | 6 => 3, 1 | 3 | 7 | 8 | 10 | 12 | 14 => 2, 5 => 3,
                19 | 20 => 2, 21 | 22 => 3, 27 | 28 => 5,
                _ => return Err(Fault::BadCall("kind has no uncertain form")),
            } + if function < 17 { match what { 1 => 0, 2 => 3, 3 => 2, _ => return Err(Fault::BadCall("unsupported operation")) } } else { 0 };
            if n != expected || args.len() != 2 * n { return Err(Fault::BadCall("wrong argument count")); }
            let v: Vec<$t> = args.iter().take(n).map(|x| <$t>::from_f64(*x)).collect();
            let u: Vec<$t> = args.iter().skip(n).map(|x| <$t>::from_f64(*x)).collect();
            let mut values = [<$t>::ZERO; 4];
            let mut stds = [<$t>::ZERO; 4];
            let mut notes = [0_i32; 4];
            let mut grad = vec![<$t>::ZERO; 4 * n];
            let mut detail = RmBeamsErrorDetail {code: 0, set: 0, expected: 0, found: 0, index: 0, expected_value: 0.0, found_value: 0.0, field: [0;32], reason: [0;128]};
            // SAFETY: counts are checked before the C boundary; all buffers are distinct and large enough.
            let rc = unsafe {
                let (v, u, c, ov, os, on, og, d) = (v.as_ptr(), u.as_ptr(), core::ptr::null(), values.as_mut_ptr(), stds.as_mut_ptr(), notes.as_mut_ptr(), grad.as_mut_ptr(), &raw mut detail);
                match function {
                    0..=16 => match what { 1 => $rp(function, v,u,c,ov,os,on,og,d), 2 => $at(function,v,u,c,ov,os,on,og,d), _ => $ex(function,v,u,c,ov,os,on,og,d) },
                    $($id => $f(v,u,c,ov,os,on,og,d),)*
                    _ => unreachable!(),
                }
            };
            if rc != 0 {
                return Err(Fault::Uncertain(Box::new(detail_record(rc, &detail))));
            }
            for (((value, std), note), gradient) in values.iter().zip(&stds).zip(&notes).zip(grad.chunks_exact(n)).take(if function < 17 {4} else {1}) {
                out.extend([value.to_f64(), std.to_f64(), f64::from(*note)]);
                out.extend(gradient.iter().map(|x| x.to_f64()));
            }
            Ok(())
        }
    };
}
fn detail_record(rc: i32, d: &RmBeamsErrorDetail) -> RmBeamsError {
    let mut r = blank_error(rc & 255);
    let name: String = d
        .field
        .iter()
        .take_while(|x| **x != 0)
        .map(|x| char::from(x.to_ne_bytes()[0]))
        .collect();
    let reason: String = d
        .reason
        .iter()
        .take_while(|x| **x != 0)
        .map(|x| char::from(x.to_ne_bytes()[0]))
        .collect();
    copy_text(&mut r.name, &name);
    copy_text(&mut r.reason, &reason);
    r
}
dispatch!(call_f64, f64, rm_beams_reactions_propagate, rm_beams_at_propagate, rm_beams_extremes_propagate,
19 => rm_beams_influence_reaction_a_propagate,
20 => rm_beams_influence_reaction_b_propagate,
21 => rm_beams_influence_shear_propagate,
22 => rm_beams_influence_moment_propagate,
27 => rm_beams_influence_deflection_propagate,
28 => rm_beams_influence_slope_propagate);
dispatch!(call_f32, f32, rm_beams_reactions_f32_propagate, rm_beams_at_f32_propagate, rm_beams_extremes_f32_propagate,
19 => rm_beams_influence_reaction_a_f32_propagate,
20 => rm_beams_influence_reaction_b_f32_propagate,
21 => rm_beams_influence_shear_f32_propagate,
22 => rm_beams_influence_moment_f32_propagate,
27 => rm_beams_influence_deflection_f32_propagate,
28 => rm_beams_influence_slope_f32_propagate);
