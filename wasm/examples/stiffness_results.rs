//! Native results of the stiffness method for `wasm/tests/stiffness.mjs`, one JSON array
//! per precision: the hex bits of each end value, then of the response in span 1 at `x` = 2.

use ricemath_beams::Load;
use ricemath_beams::stiffness::{NodeSupport as N, StiffnessSpan, stiffness_at, stiffness_solve};
use std::io::Write;

macro_rules! precision {
    ($t:ty) => {{
        let loads: [Load<$t>; 1] = [Load::Point { a: 1.3, p: 7.1 }];
        let span = |length| StiffnessSpan {
            length,
            e: 2.1,
            i: 3.0,
            loads: &loads,
        };
        let (spans, nodes) = ([span(4.0), span(5.3)], [N::Fixed, N::Pinned, N::Free]);
        let mut values = Vec::new();
        for s in stiffness_solve(&spans, &nodes).unwrap() {
            let e = s.ends;
            values.extend([e.force_a, e.force_b, e.moment_a, e.moment_b]);
            values.extend([s.deflection_a, s.slope_a, s.deflection_b, s.slope_b]);
        }
        let r = stiffness_at(&spans, &nodes, 1, 2.0).unwrap();
        values.extend([r.shear, r.moment, r.slope, r.deflection]);
        values
            .iter()
            .map(|&v| format!("{:016x}", f64::from(v).to_bits()))
            .collect::<Vec<_>>()
    }};
}

fn main() -> std::io::Result<()> {
    let (double, single) = (precision!(f64), precision!(f32));
    writeln!(
        std::io::stdout(),
        "{{\"f64\":{double:?},\"f32\":{single:?}}}"
    )
}
