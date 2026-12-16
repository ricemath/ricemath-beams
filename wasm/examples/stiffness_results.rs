//! Native results of the stiffness method for `wasm/tests/stiffness.mjs`, as JSON.
//! Each number of a result is written as the hex bits of its `f64` value.

use ricemath_beams::Load;
use ricemath_beams::stiffness::{NodeSupport, StiffnessSpan, stiffness_at, stiffness_solve};
use std::io::Write;

fn hex(values: &[f64]) -> String {
    let words: Vec<_> = values
        .iter()
        .map(|v| format!("\"{:016x}\"", v.to_bits()))
        .collect();
    format!("[{}]", words.join(","))
}

macro_rules! precision {
    ($name:ident, $t:ty) => {
        fn $name() -> String {
            let first: [Load<$t>; 2] = [
                Load::Point { a: 1.3, p: 7.1 },
                Load::Distributed {
                    a1: 0.5,
                    a2: 3.0,
                    w1: 2.0,
                    w2: 4.0,
                },
            ];
            let second: [Load<$t>; 1] = [Load::Couple { a: 2.1, m: 3.0 }];
            let spans = [
                StiffnessSpan {
                    length: 4.0,
                    e: 2.1,
                    i: 3.0,
                    loads: &first[..],
                },
                StiffnessSpan {
                    length: 5.3,
                    e: 1.0,
                    i: 7.0,
                    loads: &second[..],
                },
                StiffnessSpan {
                    length: 2.0,
                    e: 1.0,
                    i: 1.0,
                    loads: &[],
                },
            ];
            let nodes = [
                NodeSupport::Fixed,
                NodeSupport::Pinned,
                NodeSupport::Pinned,
                NodeSupport::Free,
            ];
            let solve: Vec<f64> = stiffness_solve(&spans, &nodes)
                .unwrap()
                .iter()
                .flat_map(|s| {
                    let e = s.ends;
                    [
                        e.force_a,
                        e.force_b,
                        e.moment_a,
                        e.moment_b,
                        s.deflection_a,
                        s.slope_a,
                        s.deflection_b,
                        s.slope_b,
                    ]
                })
                .map(f64::from)
                .collect();
            let at: Vec<String> = [(0, 1.3), (1, 2.7), (2, 2.0)]
                .iter()
                .map(|&(span, x)| {
                    let r = stiffness_at(&spans, &nodes, span, x).unwrap();
                    let values = [r.shear, r.moment, r.slope, r.deflection].map(f64::from);
                    format!(
                        "{{\"span\":{span},\"x\":{},\"values\":{}}}",
                        hex(&values),
                        f64::from(x)
                    )
                })
                .collect();
            format!("{{\"solve\":{},\"at\":[{}]}}", hex(&solve), at.join(","))
        }
    };
}
precision!(double, f64);
precision!(single, f32);

fn main() -> std::io::Result<()> {
    writeln!(
        std::io::stdout(),
        "{{\"f64\":{},\"f32\":{}}}",
        double(),
        single()
    );
}
